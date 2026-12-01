// SPDX-License-Identifier: GPL-2.0-only
//! Geometric planar face selector resolution for Extrude extents (#4219).
use super::*;
use oblikovati_api::wire::featureargs::GeomFaceSel;
use oblikovati_model::feature::work_plane::{WorkPlaneFaceReference, WorkPlaneReference};
use serde_json::Value;

const SURFACE_DIST_TOL_CM: f64 = 1e-2;

#[derive(Default)]
pub(super) struct ResolvedGeomFaces {
    pub(super) to: Option<WorkPlaneReference>,
    pub(super) from: Option<WorkPlaneReference>,
}

/// Normalize `"point"` aliases inside `toFaceGeom` / `fromFaceGeom` into the wire `GeomFaceSel`
/// `"centroid"` field and reject unknown or conflicting keys before deserialization.
pub(super) fn normalize_wire_selectors(value: &mut Value) -> Result<(), Error> {
    let Some(map) = value.as_object_mut() else {
        return Ok(());
    };
    for field in ["toFaceGeom", "fromFaceGeom"] {
        let Some(entry) = map.get_mut(field) else {
            continue;
        };
        if entry.is_null() {
            continue;
        }
        let Some(obj) = entry.as_object_mut() else {
            return Err(Error(format!(
                "extrude {field}: expected an object with point and normal"
            )));
        };
        for key in obj.keys() {
            if !matches!(key.as_str(), "point" | "centroid" | "normal") {
                return Err(Error(format!(
                    "extrude {field}: unknown key {key:?}; expected point (or centroid) and normal"
                )));
            }
        }
        if obj.contains_key("point") && obj.contains_key("centroid") {
            return Err(Error(format!(
                "extrude {field}: specify either point or centroid, not both"
            )));
        }
        if let Some(point) = obj.remove("point") {
            obj.insert("centroid".into(), point);
        }
    }
    Ok(())
}

pub(super) fn resolve_geom_faces<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    document: u64,
    replay: &mut Option<&mut dyn crate::PartUpdateAccess<O, W, F>>,
    input: &Extrude,
) -> Result<ResolvedGeomFaces, Error> {
    let extent = input.extent.trim().to_ascii_lowercase();
    let has_from = !input.from_face.trim().is_empty() || input.from_face_geom.is_some();
    let has_to = !input.to_face.trim().is_empty() || input.to_face_geom.is_some();
    let (want_to, want_from) = match extent.as_str() {
        "to-face" | "to" if !has_from => (true, false),
        "from-to" => (true, true),
        "distance-from-face" if !(has_from && has_to) => (!has_from, has_from),
        _ => (false, false),
    };
    let to = if want_to {
        match input.to_face_geom.as_deref() {
            Some(sel) => Some(resolve_face(files, document, replay, "toFaceGeom", sel)?),
            None => None,
        }
    } else {
        None
    };
    let from = if want_from {
        match input.from_face_geom.as_deref() {
            Some(sel) => Some(resolve_face(files, document, replay, "fromFaceGeom", sel)?),
            None => None,
        }
    } else {
        None
    };
    Ok(ResolvedGeomFaces { to, from })
}

struct ParsedFaceSelector {
    point: [f64; 3],
    raw_normal: [f64; 3],
    unit_normal: [f64; 3],
}

fn resolve_face<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    document: u64,
    replay: &mut Option<&mut dyn crate::PartUpdateAccess<O, W, F>>,
    field: &str,
    sel: &GeomFaceSel,
) -> Result<WorkPlaneReference, Error> {
    let ParsedFaceSelector {
        point,
        raw_normal,
        unit_normal,
    } = parse_selector(field, sel)?;
    let Some(owner) = replay.as_mut() else {
        return Err(Error(format!(
            "extrude {field}: expected an active part replay owner"
        )));
    };
    owner.ensure_part(files, document).map_err(Error)?;
    let session = files.workspace().session(document).map_err(api_error)?;
    let units = session.snapshot().parameters.units();
    let scale = units.working_scale();
    let pref_point = point.map(|v| {
        units
            .from_preferred(v, oblikovati_model::quantity::Dimension::Length)
            .value
    });
    let raw_cm_point = [point[0] / scale, point[1] / scale, point[2] / scale];
    let dist_tol = (SURFACE_DIST_TOL_CM / scale).max(1e-3);
    let history = session.history();
    let guid = files
        .workspace()
        .identity(document)
        .map_err(api_error)?
        .internal_name;
    let current = owner.current_part(files, document).map_err(Error)?;

    type FaceMatch = (bool, f64, f64, Vec<u8>);
    let find_best = |query_point: [f64; 3]| -> Result<Option<FaceMatch>, Error> {
        let mut best: Option<FaceMatch> = None;
        for body in current.ordered_bodies() {
            let Some(candidate) = body
                .match_face_by_point_and_normal(history, guid, query_point, unit_normal, dist_tol)
                .map_err(Error)?
            else {
                continue;
            };
            let replace = match &best {
                None => true,
                Some((bf, bc, bd, _)) => (candidate.0, candidate.1, candidate.2) < (*bf, *bc, *bd),
            };
            if replace {
                best = Some(candidate);
            }
        }
        Ok(best)
    };

    let best = match find_best(pref_point)? {
        Some(hit) => Some(hit),
        None if pref_point != raw_cm_point => find_best(raw_cm_point)?,
        None => None,
    };

    let (_, _, _, matched_key) = best.ok_or_else(|| {
        Error(format!(
            "extrude {field}: no face matched point {point:?} and normal {raw_normal:?}"
        ))
    })?;
    WorkPlaneFaceReference::new(matched_key)
        .map(WorkPlaneReference::Face)
        .map_err(Error)
}

fn parse_selector(field: &str, sel: &GeomFaceSel) -> Result<ParsedFaceSelector, Error> {
    let point = vec3(sel.centroid.as_deref(), field, "point")?;
    let raw_normal = vec3(sel.normal.as_deref(), field, "normal")?;
    let len = dot3(raw_normal, raw_normal).sqrt();
    if !len.is_finite() || len <= 1e-12 {
        return Err(Error(format!(
            "extrude {field}: expected non-zero normal [nx, ny, nz], got {raw_normal:?}"
        )));
    }
    let unit_normal = [
        raw_normal[0] / len,
        raw_normal[1] / len,
        raw_normal[2] / len,
    ];
    Ok(ParsedFaceSelector {
        point,
        raw_normal,
        unit_normal,
    })
}

fn vec3(values: Option<&[f64]>, field: &str, label: &str) -> Result<[f64; 3], Error> {
    let Some(slice) = values else {
        return Err(Error(format!(
            "extrude {field}: expected {label} [x, y, z] with 3 finite numbers"
        )));
    };
    if slice.len() != 3 || !slice.iter().all(|v| v.is_finite()) {
        return Err(Error(format!(
            "extrude {field}: expected {label} [x, y, z] with 3 finite numbers, got {slice:?}"
        )));
    }
    Ok([slice[0], slice[1], slice[2]])
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
