// SPDX-License-Identifier: GPL-2.0-only
//! Geometric edge selector resolution (`edgesGeom`) for Fillet and Chamfer (#4217).
use oblikovati_api::{Error, wire::featureargs::GeomEdgeSel};
use oblikovati_model::quantity::Dimension;
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use std::collections::BTreeSet;

const EDGE_MIDPOINT_TOL_CM: f64 = 1e-2; // tol:geom edge midpoint matching tolerance in cm
const TANGENT_NORM_EPS: f64 = 1e-9; // tol:numeric minimum non-zero tangent vector norm
const SEGMENT_LEN_EPS: f64 = 1e-12; // tol:numeric minimum non-degenerate polyline segment length
const EDGE_DIR_DOT_MIN: f64 = 0.99;
const EDGE_DISPLAY_DEFLECTION_CM: f64 = 0.02;

type PartEvalRef<'a> = &'a oblikovati_model::feature::part::PartFeatureEvaluation<
    oblikovati_martensite::NamedSolid,
    oblikovati_martensite::EvaluationFailure,
>;
type PartSessionTuple<'a, O> = (
    &'a oblikovati_session::DocumentSession<O>,
    oblikovati_model::identity::DocumentGuid,
    PartEvalRef<'a>,
);

fn load_part_session<'a, O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &'a FileWorkspace<O, W, F>,
    owner: &'a dyn crate::PartUpdateAccess<O, W, F>,
    document: u64,
) -> Result<PartSessionTuple<'a, O>, Error> {
    let workspace = files.workspace();
    let session = workspace
        .session(document)
        .map_err(|cause| Error(cause.to_string()))?;
    let guid = workspace
        .identity(document)
        .map_err(|cause| Error(cause.to_string()))?
        .internal_name;
    let current = owner.current_part(files, document).map_err(Error)?;
    Ok((session, guid, current))
}

/// Resolve geometric edge selectors (`edgesGeom`) against the current replayed part bodies
/// into persistent edge reference keys.
pub(crate) fn resolve_geom_edges<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    replay: &mut Option<&mut dyn crate::PartUpdateAccess<O, W, F>>,
    document: u64,
    selectors: &[GeomEdgeSel],
    feature_label: &str,
) -> Result<Vec<Vec<u8>>, Error> {
    if selectors.is_empty() {
        return Ok(Vec::new());
    }
    let Some(owner) = replay.as_deref_mut() else {
        return Err(Error(format!(
            "{feature_label} edgesGeom: expected an active part replay owner"
        )));
    };
    owner.ensure_part(files, document).map_err(Error)?;
    let (session, guid, current) = load_part_session(files, owner, document)?;
    let units = session.snapshot().parameters.units();
    let unit_name = units.preferred_name(Dimension::Length);
    let history = session.history();

    let mut candidates: Vec<(Vec<u8>, [f64; 3], [f64; 3])> = Vec::new();
    for body in current.ordered_bodies() {
        for edge_key in body.edge_reference_keys(history, guid).map_err(Error)? {
            let Ok(segments) =
                body.edge_display_segments(history, guid, &edge_key, EDGE_DISPLAY_DEFLECTION_CM)
            else {
                continue;
            };
            if let Some((midpoint, tangent)) = polyline_midpoint_and_tangent(&segments) {
                candidates.push((edge_key, midpoint, tangent));
            }
        }
    }

    let mut resolved = Vec::with_capacity(selectors.len());
    let mut emitted = BTreeSet::new();
    for (index, sel) in selectors.iter().enumerate() {
        let label = format!("{feature_label} edgesGeom[{index}]");
        let midpoint_cm = parse_midpoint_cm(sel.midpoint.as_deref(), units, &label)?;
        let unit_dir = parse_unit_direction(sel.direction.as_deref(), &label)?;

        let mut matches: Vec<Vec<u8>> = Vec::new();
        let mut seen = BTreeSet::new();
        for (edge_key, edge_mid, edge_dir) in &candidates {
            if dist3(*edge_mid, midpoint_cm) <= EDGE_MIDPOINT_TOL_CM
                && dot3(*edge_dir, unit_dir).abs() >= EDGE_DIR_DOT_MIN
                && seen.insert(edge_key.clone())
            {
                matches.push(edge_key.clone());
            }
        }

        match matches.as_slice() {
            [edge_key] => {
                if emitted.insert(edge_key.clone()) {
                    resolved.push(edge_key.clone());
                }
            }
            [] => {
                return Err(Error(format!(
                    "{label} (midpoint {:?} {unit_name}, direction {:?}): matched no edge on current solid bodies",
                    sel.midpoint, sel.direction
                )));
            }
            _ => {
                return Err(Error(format!(
                    "{label} (midpoint {:?} {unit_name}, direction {:?}): matched {} edges; expected exactly one edge",
                    sel.midpoint,
                    sel.direction,
                    matches.len()
                )));
            }
        }
    }
    Ok(resolved)
}

/// Extracted `faceRefs` / `facesGeom` selectors stripped before decoding canonical API structs.
pub(crate) struct FaceEdgeSelectors {
    pub face_refs: Option<Vec<String>>,
    pub faces_geom: Option<Vec<crate::draft::geom::GeomFaceSelector>>,
}

/// Extract optional `faceRefs` and `facesGeom` from raw JSON arguments so `Fillet`/`Chamfer`
/// can expand selected faces into all of their non-degenerate, non-seam boundary edges (#4235).
pub(crate) fn extract_face_selectors(
    raw: &mut serde_json::Value,
    feature_label: &str,
) -> Result<FaceEdgeSelectors, Error> {
    let Some(map) = raw.as_object_mut() else {
        return Ok(FaceEdgeSelectors {
            face_refs: None,
            faces_geom: None,
        });
    };
    let face_refs = match map.remove("faceRefs") {
        None | Some(serde_json::Value::Null) => None,
        Some(value) => Some(serde_json::from_value::<Vec<String>>(value).map_err(|cause| {
            Error(format!(
                "{feature_label} faceRefs: expected an array of hex face reference strings: {cause}"
            ))
        })?),
    };
    let faces_geom = match map.remove("facesGeom") {
        None | Some(serde_json::Value::Null) => None,
        Some(value) => Some(
            serde_json::from_value::<Vec<crate::draft::geom::GeomFaceSelector>>(value).map_err(
                |cause| {
                    Error(format!(
                        "{feature_label} facesGeom: expected an array of face selectors with point/centroid and/or normal: {cause}"
                    ))
                },
            )?,
        ),
    };
    Ok(FaceEdgeSelectors {
        face_refs,
        faces_geom,
    })
}

/// Resolve `faceRefs` and `facesGeom` selectors into all non-degenerate, non-seam boundary
/// edge reference keys of each matched face (both outer and inner loops).
pub(crate) fn resolve_face_boundary_edges<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    files: &mut FileWorkspace<O, W, F>,
    replay: &mut Option<&mut dyn crate::PartUpdateAccess<O, W, F>>,
    document: u64,
    face_refs: &[String],
    faces_geom: &[crate::draft::geom::GeomFaceSelector],
    feature_label: &str,
) -> Result<Vec<Vec<u8>>, Error> {
    if face_refs.is_empty() && faces_geom.is_empty() {
        return Ok(Vec::new());
    }
    let Some(owner) = replay.as_deref_mut() else {
        return Err(Error(format!(
            "{feature_label} face selection: expected an active part replay owner"
        )));
    };
    owner.ensure_part(files, document).map_err(Error)?;
    let (session, guid, current) = load_part_session(files, owner, document)?;
    let history = session.history();

    let mut resolved = Vec::new();
    let mut emitted = BTreeSet::new();

    for (index, key_hex) in face_refs.iter().enumerate() {
        let label = format!("{feature_label} faceRefs[{index}]");
        let face_key = crate::reference_bytes::hex_bytes(key_hex)?;
        let mut matched_body = None;
        for body in current.ordered_bodies() {
            if body
                .face_reference_keys(history, guid)
                .map_err(Error)?
                .contains(&face_key)
            {
                matched_body = Some(body);
                break;
            }
        }
        let Some(body) = matched_body else {
            return Err(Error(format!(
                "{label} ({key_hex:?}): matched no face on current solid bodies"
            )));
        };
        collect_face_edges(
            body,
            history,
            guid,
            &face_key,
            &label,
            &mut emitted,
            &mut resolved,
        )?;
    }

    for (index, selector) in faces_geom.iter().enumerate() {
        let label = format!("{feature_label} facesGeom[{index}]");
        let (body_key, face_key) =
            crate::draft::geom::resolve_geom_face(owner, files, document, guid, selector, &label)?;
        let mut matched_body = None;
        for body in current.ordered_bodies() {
            if body.body_reference_key(history, guid).map_err(Error)? == body_key.as_slice() {
                matched_body = Some(body);
                break;
            }
        }
        let Some(body) = matched_body else {
            return Err(Error(format!(
                "{label}: resolved body is not present in current part evaluation"
            )));
        };
        collect_face_edges(
            body,
            history,
            guid,
            &face_key,
            &label,
            &mut emitted,
            &mut resolved,
        )?;
    }

    Ok(resolved)
}

fn collect_face_edges(
    body: &oblikovati_martensite::NamedSolid,
    history: &oblikovati_model::history::DocumentEditHistory,
    guid: oblikovati_model::identity::DocumentGuid,
    face_key: &[u8],
    label: &str,
    emitted: &mut BTreeSet<Vec<u8>>,
    out: &mut Vec<Vec<u8>>,
) -> Result<(), Error> {
    let edges = body
        .face_boundary_edges(history, guid, face_key)
        .map_err(Error)?;
    if edges.is_empty() {
        return Err(Error(format!(
            "{label}: resolved face has no selectable boundary edges"
        )));
    }
    for edge_key in edges {
        if emitted.insert(edge_key.clone()) {
            out.push(edge_key);
        }
    }
    Ok(())
}

/// Merge explicit hex `edgeRefs` and resolved geometric edge keys without duplicates.
pub(crate) fn merge_unique_keys(explicit: Vec<Vec<u8>>, geom: Vec<Vec<u8>>) -> Vec<Vec<u8>> {
    let mut out = Vec::with_capacity(explicit.len() + geom.len());
    let mut seen = BTreeSet::new();
    for key in explicit.into_iter().chain(geom) {
        if seen.insert(key.clone()) {
            out.push(key);
        }
    }
    out
}

/// Expand selected edges along their G1 tangent chains on the current replayed body (#4234).
pub(crate) fn expand_tangent_edges<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    files: &mut FileWorkspace<O, W, F>,
    replay: &mut Option<&mut dyn crate::PartUpdateAccess<O, W, F>>,
    document: u64,
    body_key: &[u8],
    edges: Vec<Vec<u8>>,
) -> Result<Vec<Vec<u8>>, Error> {
    let Some(owner) = replay.as_deref_mut() else {
        return Ok(edges);
    };
    owner.ensure_part(files, document).map_err(Error)?;
    let (session, guid, current) = load_part_session(files, owner, document)?;
    let history = session.history();
    let target = current.ordered_bodies().find(|solid| {
        solid
            .body_reference_key(history, guid)
            .is_ok_and(|key| key == body_key)
    });
    let Some(solid) = target else {
        return Ok(edges);
    };
    let mut expanded = Vec::with_capacity(edges.len());
    let mut seen = BTreeSet::new();
    for seed in edges {
        let chain = solid
            .tangent_edge_chain(history, guid, &seed)
            .unwrap_or_else(|_| vec![seed]);
        for key in chain {
            if seen.insert(key.clone()) {
                expanded.push(key);
            }
        }
    }
    Ok(expanded)
}

fn parse_midpoint_cm(
    raw: Option<&[f64]>,
    units: &oblikovati_model::units::UnitsOfMeasure,
    label: &str,
) -> Result<[f64; 3], Error> {
    let unit = units.preferred_name(Dimension::Length);
    let Some(slice) = raw else {
        return Err(Error(format!(
            "{label}: expected midpoint [x, y, z] in {unit}"
        )));
    };
    let pt = <[f64; 3]>::try_from(slice).map_err(|_| {
        Error(format!(
            "{label} midpoint {slice:?}: expected three finite {unit} components"
        ))
    })?;
    let converted = pt.map(|value| units.from_preferred(value, Dimension::Length).value);
    if pt
        .iter()
        .chain(converted.iter())
        .any(|value| !value.is_finite())
    {
        return Err(Error(format!(
            "{label} midpoint {pt:?} ({unit}): expected finite document length coordinates"
        )));
    }
    Ok(converted)
}

fn parse_unit_direction(raw: Option<&[f64]>, label: &str) -> Result<[f64; 3], Error> {
    let Some(slice) = raw else {
        return Err(Error(format!(
            "{label}: expected direction [dx, dy, dz] with 3 finite components"
        )));
    };
    let vec = <[f64; 3]>::try_from(slice).map_err(|_| {
        Error(format!(
            "{label} direction {slice:?}: expected three finite components"
        ))
    })?;
    if vec.iter().any(|value| !value.is_finite()) {
        return Err(Error(format!(
            "{label} direction {slice:?}: expected finite vector components"
        )));
    }
    let norm = dot3(vec, vec).sqrt();
    if !norm.is_finite() || norm <= TANGENT_NORM_EPS {
        return Err(Error(format!(
            "{label} direction {slice:?}: expected a non-zero tangent vector"
        )));
    }
    Ok([vec[0] / norm, vec[1] / norm, vec[2] / norm])
}

fn polyline_midpoint_and_tangent(segments: &[[[f64; 3]; 2]]) -> Option<([f64; 3], [f64; 3])> {
    let mut total = 0.0;
    for [a, b] in segments {
        total += dist3(*a, *b);
    }
    if !total.is_finite() || total <= SEGMENT_LEN_EPS {
        return None;
    }
    let half = total * 0.5;
    let mut walked = 0.0;
    for [a, b] in segments {
        let seg_len = dist3(*a, *b);
        if seg_len <= SEGMENT_LEN_EPS {
            continue;
        }
        if walked + seg_len >= half {
            let t = ((half - walked) / seg_len).clamp(0.0, 1.0);
            let mid = [
                a[0] + (b[0] - a[0]) * t,
                a[1] + (b[1] - a[1]) * t,
                a[2] + (b[2] - a[2]) * t,
            ];
            let tangent = [
                (b[0] - a[0]) / seg_len,
                (b[1] - a[1]) / seg_len,
                (b[2] - a[2]) / seg_len,
            ];
            return Some((mid, tangent));
        }
        walked += seg_len;
    }
    let [a, b] = segments.last()?;
    let seg_len = dist3(*a, *b);
    if seg_len <= SEGMENT_LEN_EPS {
        return None;
    }
    Some((
        [
            (a[0] + b[0]) * 0.5,
            (a[1] + b[1]) * 0.5,
            (a[2] + b[2]) * 0.5,
        ],
        [
            (b[0] - a[0]) / seg_len,
            (b[1] - a[1]) / seg_len,
            (b[2] - a[2]) / seg_len,
        ],
    ))
}

use oblikovati_model::vec3::dot as dot3;

fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    let d = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    dot3(d, d).sqrt()
}
