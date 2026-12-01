// SPDX-License-Identifier: GPL-2.0-only
//! Geometric face, vertex, and body selector resolution for Extrude extents (#4219, #4224, #4228).
use super::*;
use oblikovati_api::wire::featureargs::GeomFaceSel;
use oblikovati_model::feature::work_plane::{WorkPlaneFaceReference, WorkPlaneReference};
use serde_json::Value;

pub(super) const SURFACE_DIST_TOL_CM: f64 = 1e-2;

#[derive(Default)]
pub(super) struct ResolvedGeomTargets {
    pub(super) to: Option<WorkPlaneReference>,
    pub(super) from: Option<WorkPlaneReference>,
    pub(super) to2: Option<WorkPlaneReference>,
    pub(super) vertex1: Option<[f64; 3]>,
    pub(super) vertex2: Option<[f64; 3]>,
    pub(super) body1: Option<Vec<u8>>,
    pub(super) body2: Option<Vec<u8>>,
}

/// Normalize `"point"` aliases inside `toFaceGeom` / `fromFaceGeom` / `toFaceGeom2` into
/// `"centroid"` and reject unknown or conflicting keys before deserialization.
pub(super) fn normalize_wire_selectors(value: &mut Value) -> Result<(), Error> {
    let Some(map) = value.as_object_mut() else {
        return Ok(());
    };
    for field in ["toFaceGeom", "fromFaceGeom", "toFaceGeom2"] {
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

pub(super) fn resolve_geom_targets<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    files: &mut FileWorkspace<O, W, F>,
    document: u64,
    replay: &mut Option<&mut dyn crate::PartUpdateAccess<O, W, F>>,
    input: &ExtrudeArgs,
) -> Result<ResolvedGeomTargets, Error> {
    let extent1 = input.extent.trim().to_ascii_lowercase();
    let extent2 = input.extent2.trim().to_ascii_lowercase();
    let has_from = !input.from_face.trim().is_empty() || input.from_face_geom.is_some();
    let has_to = !input.to_face.trim().is_empty() || input.to_face_geom.is_some();
    let (want_to, want_from) = match extent1.as_str() {
        "to-face" | "to" | "up-to-surface" | "to-surface" | "offset-from-surface" if !has_from => {
            (true, false)
        }
        "from-to" => (true, true),
        "distance-from-face" if !(has_from && has_to) => (!has_from, has_from),
        _ => (false, false),
    };
    let want_to2 = matches!(
        extent2.as_str(),
        "to-face" | "to" | "up-to-surface" | "to-surface" | "offset-from-surface"
    );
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
    let to2 = if want_to2 {
        match input.to_face_geom2.as_deref() {
            Some(sel) => Some(resolve_face(files, document, replay, "toFaceGeom2", sel)?),
            None => None,
        }
    } else {
        None
    };

    let units = files
        .workspace()
        .session(document)
        .map_err(api_error)?
        .snapshot()
        .parameters
        .units()
        .clone();
    let vertex1 = resolve_vertex_point(
        &units,
        "toVertex",
        &input.to_vertex,
        input.to_vertex_geom.as_ref(),
    )?;
    let vertex2 = resolve_vertex_point(
        &units,
        "toVertex2",
        &input.to_vertex2,
        input.to_vertex_geom2.as_ref(),
    )?;
    let body1 = resolve_body_target(
        files,
        document,
        replay,
        "toBody",
        &input.to_body,
        input.to_body_geom.as_ref(),
    )?;
    let body2 = resolve_body_target(
        files,
        document,
        replay,
        "toBody2",
        &input.to_body2,
        input.to_body_geom2.as_ref(),
    )?;

    Ok(ResolvedGeomTargets {
        to,
        from,
        to2,
        vertex1,
        vertex2,
        body1,
        body2,
    })
}

fn resolve_vertex_point(
    units: &oblikovati_model::units::UnitsOfMeasure,
    field: &str,
    text: &str,
    geom: Option<&Value>,
) -> Result<Option<[f64; 3]>, Error> {
    if let Some(val) = geom {
        let raw = parse_point_value(&format!("{field}Geom"), val)?;
        return Ok(Some(to_working_point(units, raw)));
    }
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    let parts: Vec<f64> = trimmed
        .trim_matches(|c| c == '[' || c == ']')
        .split(',')
        .map(|s| {
            s.trim().parse::<f64>().map_err(|_| {
                Error(format!(
                    "extrude {field} {text:?}: expected three coordinates \"x, y, z\" or {field}Geom"
                ))
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    if parts.len() != 3 || !parts.iter().all(|v| v.is_finite()) {
        return Err(Error(format!(
            "extrude {field} {text:?}: expected three finite coordinates"
        )));
    }
    Ok(Some(to_working_point(
        units,
        [parts[0], parts[1], parts[2]],
    )))
}

fn resolve_body_target<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    document: u64,
    replay: &mut Option<&mut dyn crate::PartUpdateAccess<O, W, F>>,
    field: &str,
    key_hex: &str,
    geom: Option<&Value>,
) -> Result<Option<Vec<u8>>, Error> {
    if let Some(val) = geom {
        let raw = parse_point_value(&format!("{field}Geom"), val)?;
        let Some(owner) = replay.as_mut() else {
            return Err(Error(format!(
                "extrude {field}Geom: expected an active part replay owner"
            )));
        };
        owner.ensure_part(files, document).map_err(Error)?;
        let session = files.workspace().session(document).map_err(api_error)?;
        let units = session.snapshot().parameters.units();
        let query = to_working_point(units, raw);
        let history = session.history();
        let guid = files
            .workspace()
            .identity(document)
            .map_err(api_error)?
            .internal_name;
        let current = owner.current_part(files, document).map_err(Error)?;
        let mut best: Option<(f64, Vec<u8>)> = None;
        for body in current.ordered_bodies().filter(|b| !b.is_surface()) {
            let props = body
                .physical_properties(
                    history,
                    guid,
                    body.body_reference_key(history, guid).map_err(Error)?,
                )
                .map_err(Error)?;
            let c = props.geometry.centroid;
            let dist =
                ((c[0] - query[0]).powi(2) + (c[1] - query[1]).powi(2) + (c[2] - query[2]).powi(2))
                    .sqrt();
            let key = body
                .body_reference_key(history, guid)
                .map_err(Error)?
                .to_vec();
            if best.as_ref().is_none_or(|(d, _)| dist < *d) {
                best = Some((dist, key));
            }
        }
        return best.map(|(_, k)| Some(k)).ok_or_else(|| {
            Error(format!(
                "extrude {field}Geom: no solid body found near {raw:?}"
            ))
        });
    }
    let trimmed = key_hex.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    let bytes = crate::reference_bytes::hex_bytes(trimmed)?;
    Ok(Some(bytes))
}

pub(super) fn parse_point_value(field: &str, value: &Value) -> Result<[f64; 3], Error> {
    let arr = match value {
        Value::Array(arr) => arr.as_slice(),
        Value::Object(map) => {
            let pt = map
                .get("point")
                .or_else(|| map.get("centroid"))
                .ok_or_else(|| {
                    Error(format!(
                        "extrude {field}: expected {{ \"point\": [x, y, z] }} or [x, y, z]"
                    ))
                })?;
            pt.as_array()
                .map(Vec::as_slice)
                .ok_or_else(|| Error(format!("extrude {field}: expected [x, y, z] array")))?
        }
        _ => {
            return Err(Error(format!(
                "extrude {field}: expected {{ \"point\": [x, y, z] }} or [x, y, z]"
            )));
        }
    };
    if arr.len() != 3 {
        return Err(Error(format!(
            "extrude {field}: expected 3 finite coordinates, got {value}"
        )));
    }
    let mut out = [0.0; 3];
    for (i, v) in arr.iter().enumerate() {
        let Some(f) = v.as_f64().filter(|x| x.is_finite()) else {
            return Err(Error(format!(
                "extrude {field}: expected 3 finite numbers, got {value}"
            )));
        };
        out[i] = f;
    }
    Ok(out)
}

pub(super) fn to_working_point(
    units: &oblikovati_model::units::UnitsOfMeasure,
    raw: [f64; 3],
) -> [f64; 3] {
    raw.map(|v| {
        units
            .from_preferred(v, oblikovati_model::quantity::Dimension::Length)
            .value
    })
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
    let pref_point = to_working_point(units, point);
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

pub(super) fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
