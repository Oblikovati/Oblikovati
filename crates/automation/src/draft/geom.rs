// SPDX-License-Identifier: GPL-2.0-only
//! Geometric face and pull-direction resolution for `features.add` `"draft"` (#4218).
use oblikovati_api::Error;
use oblikovati_model::{identity::DocumentGuid, quantity::Dimension};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use std::collections::BTreeSet;

const RAY_OFFSET_CM: f64 = 0.005;
const HIT_TOL_CM: f64 = 1e-3; // tol:geom ray-hit proximity threshold in cm
const CENTER_TOL_CM: f64 = 1e-2; // tol:geom face-center proximity threshold in cm
const VECTOR_NORM_EPS: f64 = 1e-9; // tol:numeric minimum non-zero vector norm
const NORMAL_DOT_MIN: f64 = 0.99;

/// Geometric face selector accepting `point` (or `centroid`) in document preferred length units
/// and an optional outward `normal` vector.
#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct GeomFaceSelector {
    #[serde(default, alias = "centroid")]
    pub(crate) point: Option<Vec<f64>>,
    #[serde(default)]
    pub(crate) normal: Option<Vec<f64>>,
}

/// Resolve a geometric face selector against the current evaluated solid bodies.
/// Returns `(body_key, face_key)` when exactly one face matches.
pub(crate) fn resolve_geom_face<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    owner: &dyn crate::PartUpdateAccess<O, W, F>,
    files: &FileWorkspace<O, W, F>,
    document: u64,
    guid: DocumentGuid,
    selector: &GeomFaceSelector,
    label: &str,
) -> Result<(Vec<u8>, Vec<u8>), Error> {
    let session = files
        .workspace()
        .session(document)
        .map_err(|cause| Error(cause.to_string()))?;
    let units = session.snapshot().parameters.units();
    let unit_name = units.preferred_name(Dimension::Length);
    let point_cm = selector
        .point
        .as_deref()
        .map(|raw| convert_point_to_cm(raw, units, label))
        .transpose()?;
    let normal = selector
        .normal
        .as_deref()
        .map(|raw| normalize_vector(raw, label))
        .transpose()?;
    if point_cm.is_none() && normal.is_none() {
        return Err(Error(format!(
            "{label}: expected point and/or normal for geometric face selection"
        )));
    }
    let evaluation = owner.current_part(files, document).map_err(Error)?;
    let history = session.history();
    let mut matches: Vec<(Vec<u8>, Vec<u8>)> = Vec::new();
    let mut seen: BTreeSet<(Vec<u8>, Vec<u8>)> = BTreeSet::new();

    for body in evaluation.ordered_bodies() {
        let body_key = body
            .body_reference_key(history, guid)
            .map_err(Error)?
            .to_vec();
        let face_keys = match (point_cm, normal) {
            (Some(pt), Some(norm)) => match_point_and_normal(body, history, guid, pt, norm)?,
            (Some(pt), None) => match_point_only(body, history, guid, pt)?,
            (None, Some(norm)) => match_normal_only(body, history, guid, norm)?,
            (None, None) => Vec::new(),
        };
        for face_key in face_keys {
            let pair = (body_key.clone(), face_key);
            if seen.insert(pair.clone()) {
                matches.push(pair);
            }
        }
    }

    match matches.as_slice() {
        [(body, face)] => Ok((body.clone(), face.clone())),
        [] => Err(Error(format!(
            "{label} (point {:?} {unit_name}, normal {:?}): matched no face on current solid bodies",
            selector.point, selector.normal
        ))),
        _ => Err(Error(format!(
            "{label} (point {:?} {unit_name}, normal {:?}): matched {} faces; expected exactly one face",
            selector.point,
            selector.normal,
            matches.len()
        ))),
    }
}

/// Resolve a planar face on `target_body` whose outward normal aligns with `direction`.
/// Returns `(face_key, should_flip)` where `should_flip` is true if the matched face's normal
/// opposes `direction`.
#[allow(clippy::too_many_arguments)]
pub(super) fn resolve_pull_face_by_direction<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    owner: &dyn crate::PartUpdateAccess<O, W, F>,
    files: &FileWorkspace<O, W, F>,
    document: u64,
    guid: DocumentGuid,
    target_body: &[u8],
    direction: [f64; 3],
    plane_origin: Option<[f64; 3]>,
    excluded_faces: &[Vec<u8>],
    label: &str,
) -> Result<(Vec<u8>, bool), Error> {
    let session = files
        .workspace()
        .session(document)
        .map_err(|cause| Error(cause.to_string()))?;
    let evaluation = owner.current_part(files, document).map_err(Error)?;
    let history = session.history();

    let mut target = None;
    for body in evaluation.ordered_bodies() {
        let key = body.body_reference_key(history, guid).map_err(Error)?;
        if key == target_body {
            target = Some(body);
            break;
        }
    }
    let body = target.ok_or_else(|| {
        Error(format!(
            "{label}: target solid body is not present in current part evaluation"
        ))
    })?;

    let mut aligned_pos: Vec<(Vec<u8>, f64)> = Vec::new();
    let mut aligned_neg: Vec<(Vec<u8>, f64)> = Vec::new();
    for face_key in body.face_reference_keys(history, guid).map_err(Error)? {
        if excluded_faces.contains(&face_key) {
            continue;
        }
        let Ok(plane) = body.face_plane(history, guid, &face_key) else {
            continue;
        };
        let face_normal = plane.normal();
        let alignment = dot(face_normal, direction);
        if alignment.abs() < NORMAL_DOT_MIN {
            continue;
        }
        let plane_dist = plane_origin.map_or(f64::INFINITY, |orig| {
            let p = plane.recipe().origin;
            dot(
                [p[0] - orig[0], p[1] - orig[1], p[2] - orig[2]],
                face_normal,
            )
            .abs()
        });
        if alignment >= NORMAL_DOT_MIN {
            aligned_pos.push((face_key, plane_dist));
        } else {
            aligned_neg.push((face_key, plane_dist));
        }
    }

    if plane_origin.is_some() {
        let mut coplanar: Vec<(Vec<u8>, bool)> = Vec::new();
        for (key, dist) in &aligned_pos {
            if *dist <= HIT_TOL_CM {
                coplanar.push((key.clone(), false));
            }
        }
        for (key, dist) in &aligned_neg {
            if *dist <= HIT_TOL_CM {
                coplanar.push((key.clone(), true));
            }
        }
        if let [(key, flip)] = coplanar.as_slice() {
            return Ok((key.clone(), *flip));
        }
    }

    if let [(key, _)] = aligned_pos.as_slice() {
        return Ok((key.clone(), false));
    }
    if aligned_pos.is_empty()
        && let [(key, _)] = aligned_neg.as_slice()
    {
        return Ok((key.clone(), true));
    }

    Err(Error(format!(
        "{label} (direction {direction:?}): matched {} +dir and {} -dir planar faces on target body; specify pullDirectionGeom, pullFaceGeom, or a planar face reference key",
        aligned_pos.len(),
        aligned_neg.len()
    )))
}

pub(super) fn normalize_vector(raw: &[f64], label: &str) -> Result<[f64; 3], Error> {
    let vec = <[f64; 3]>::try_from(raw).map_err(|_| {
        Error(format!(
            "{label} {raw:?}: expected a 3-component finite vector"
        ))
    })?;
    if vec.iter().any(|v| !v.is_finite()) {
        return Err(Error(format!(
            "{label} {raw:?}: expected finite vector components"
        )));
    }
    let norm = (vec[0] * vec[0] + vec[1] * vec[1] + vec[2] * vec[2]).sqrt();
    if !norm.is_finite() || norm <= VECTOR_NORM_EPS {
        return Err(Error(format!(
            "{label} {raw:?}: expected a non-zero vector"
        )));
    }
    Ok([vec[0] / norm, vec[1] / norm, vec[2] / norm])
}

fn convert_point_to_cm(
    raw: &[f64],
    units: &oblikovati_model::units::UnitsOfMeasure,
    label: &str,
) -> Result<[f64; 3], Error> {
    let unit = units.preferred_name(Dimension::Length);
    let pt = <[f64; 3]>::try_from(raw).map_err(|_| {
        Error(format!(
            "{label} point {raw:?}: expected three finite {unit} components"
        ))
    })?;
    let converted = pt.map(|value| units.from_preferred(value, Dimension::Length).value);
    if pt
        .iter()
        .chain(converted.iter())
        .any(|value| !value.is_finite())
    {
        return Err(Error(format!(
            "{label} point {pt:?} ({unit}): expected finite document length coordinates"
        )));
    }
    Ok(converted)
}

fn match_point_and_normal(
    body: &oblikovati_martensite::NamedSolid,
    history: &oblikovati_model::history::DocumentEditHistory,
    guid: DocumentGuid,
    point: [f64; 3],
    normal: [f64; 3],
) -> Result<Vec<Vec<u8>>, Error> {
    let ray_origin = [
        point[0] - normal[0] * RAY_OFFSET_CM,
        point[1] - normal[1] * RAY_OFFSET_CM,
        point[2] - normal[2] * RAY_OFFSET_CM,
    ];
    let hits = body
        .face_hits_on_line(history, guid, [ray_origin, normal])
        .map_err(Error)?;
    let mut matched = Vec::new();
    for (face_key, distance) in hits {
        if (distance - RAY_OFFSET_CM).abs() > HIT_TOL_CM {
            continue;
        }
        if let Ok(plane) = body.face_plane(history, guid, &face_key)
            && dot(plane.normal(), normal) < NORMAL_DOT_MIN
        {
            continue;
        }
        matched.push(face_key);
    }
    if !matched.is_empty() {
        return Ok(matched);
    }
    // Fallback for planar faces whose bounding-box centroid lies inside an inner bore/hole:
    // match a planar face whose bounds center is within CENTER_TOL_CM and normal aligns.
    for face_key in body.face_reference_keys(history, guid).map_err(Error)? {
        if let Ok(plane) = body.face_plane(history, guid, &face_key)
            && dot(plane.normal(), normal) >= NORMAL_DOT_MIN
            && face_center_within_tol(body, history, guid, &face_key, point)
        {
            matched.push(face_key);
        }
    }
    Ok(matched)
}

fn face_center_within_tol(
    body: &oblikovati_martensite::NamedSolid,
    history: &oblikovati_model::history::DocumentEditHistory,
    guid: DocumentGuid,
    face_key: &[u8],
    point: [f64; 3],
) -> bool {
    let Ok(center) = body.face_bounds_center(history, guid, face_key) else {
        return false;
    };
    let dist = ((center[0] - point[0]).powi(2)
        + (center[1] - point[1]).powi(2)
        + (center[2] - point[2]).powi(2))
    .sqrt();
    dist <= CENTER_TOL_CM
}

fn match_point_only(
    body: &oblikovati_martensite::NamedSolid,
    history: &oblikovati_model::history::DocumentEditHistory,
    guid: DocumentGuid,
    point: [f64; 3],
) -> Result<Vec<Vec<u8>>, Error> {
    let mut matched = Vec::new();
    let mut seen = BTreeSet::new();
    for axis in [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]] {
        let ray_origin = [
            point[0] - axis[0] * RAY_OFFSET_CM,
            point[1] - axis[1] * RAY_OFFSET_CM,
            point[2] - axis[2] * RAY_OFFSET_CM,
        ];
        let hits = body
            .face_hits_on_line(history, guid, [ray_origin, axis])
            .map_err(Error)?;
        for (face_key, distance) in hits {
            if (distance - RAY_OFFSET_CM).abs() <= HIT_TOL_CM && seen.insert(face_key.clone()) {
                matched.push(face_key);
            }
        }
    }
    if !matched.is_empty() {
        return Ok(matched);
    }
    for face_key in body.face_reference_keys(history, guid).map_err(Error)? {
        if face_center_within_tol(body, history, guid, &face_key, point) {
            matched.push(face_key);
        }
    }
    Ok(matched)
}

fn match_normal_only(
    body: &oblikovati_martensite::NamedSolid,
    history: &oblikovati_model::history::DocumentEditHistory,
    guid: DocumentGuid,
    normal: [f64; 3],
) -> Result<Vec<Vec<u8>>, Error> {
    let mut matched = Vec::new();
    for face_key in body.face_reference_keys(history, guid).map_err(Error)? {
        if let Ok(plane) = body.face_plane(history, guid, &face_key)
            && dot(plane.normal(), normal) >= NORMAL_DOT_MIN
        {
            matched.push(face_key);
        }
    }
    Ok(matched)
}

use oblikovati_model::vec3::dot;
