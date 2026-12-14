// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_martensite::NamedSolid;
use oblikovati_model::{
    feature::sketch_prism::{
        NamedSolidBodyRef, collect_named_solid_body_refs, parse_target_body_selectors,
        resolve_named_solid_ref_index,
    },
    history::DocumentEditHistory,
};
use serde_json::Value;

pub(super) fn operation(input: &ExtrudeArgs) -> Option<PrismBoolean> {
    match input.operation.trim().to_ascii_lowercase().as_str() {
        "cut" => Some(PrismBoolean::Cut),
        "join" => Some(PrismBoolean::Join),
        "intersect" => Some(PrismBoolean::Intersect),
        _ => None,
    }
}

pub(super) enum BooleanTargetScope {
    Single(Vec<u8>),
    Multiple(Vec<Vec<u8>>),
    AutoIntersected,
}

impl BooleanTargetScope {
    pub(super) fn apply(
        self,
        definition: SketchPrismDefinition,
        operation: PrismBoolean,
    ) -> Result<SketchPrismDefinition, Error> {
        match self {
            Self::Single(key) => definition.with_boolean_target(operation, key),
            Self::Multiple(keys) => definition.with_boolean_targets(operation, keys),
            Self::AutoIntersected => definition.with_auto_boolean(operation),
        }
        .map_err(api_error)
    }
}

struct SolidCandidate<'a> {
    body: &'a NamedSolid,
    body_ref: NamedSolidBodyRef,
}

pub(super) fn target<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    document: u64,
    replay: Option<&mut dyn crate::PartUpdateAccess<O, W, F>>,
    operation: PrismBoolean,
    input: &ExtrudeArgs,
) -> Result<BooleanTargetScope, Error> {
    super::wire_args::ensure_single_target_selector(input)?;
    let owner = replay.ok_or_else(|| {
        Error(format!(
            "extrude {operation}: expected an active part replay owner"
        ))
    })?;
    owner.ensure_part(files, document).map_err(Error)?;
    let current = owner.current_part(files, document).map_err(Error)?;
    resolve_session_scope(files, document, current, operation, input)
}

fn resolve_session_scope<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    document: u64,
    current: &oblikovati_model::feature::part::PartFeatureEvaluation<
        NamedSolid,
        oblikovati_martensite::EvaluationFailure,
    >,
    operation: PrismBoolean,
    input: &ExtrudeArgs,
) -> Result<BooleanTargetScope, Error> {
    let guid = files
        .workspace()
        .identity(document)
        .map_err(api_error)?
        .internal_name;
    let session = files.workspace().session(document).map_err(api_error)?;
    let (snapshot, history) = (session.snapshot(), session.history());
    let candidates = pair_solid_candidates(current, snapshot, history, guid)?;
    resolve_scope_from_candidates(
        operation,
        input,
        &candidates,
        snapshot.parameters.units(),
        history,
        guid,
    )
}

fn pair_solid_candidates<'a>(
    current: &'a oblikovati_model::feature::part::PartFeatureEvaluation<
        NamedSolid,
        oblikovati_martensite::EvaluationFailure,
    >,
    snapshot: &DocumentSnapshot,
    history: &DocumentEditHistory,
    guid: DocumentGuid,
) -> Result<Vec<SolidCandidate<'a>>, Error> {
    let refs = collect_named_solid_body_refs(current, Some(&snapshot.body_names), history, guid)
        .map_err(Error)?;
    Ok(current
        .ordered_bodies()
        .filter(|body| !body.is_surface())
        .zip(refs)
        .map(|(body, body_ref)| SolidCandidate { body, body_ref })
        .collect())
}

fn resolve_scope_from_candidates(
    operation: PrismBoolean,
    input: &ExtrudeArgs,
    candidates: &[SolidCandidate<'_>],
    units: &oblikovati_model::units::UnitsOfMeasure,
    history: &DocumentEditHistory,
    guid: DocumentGuid,
) -> Result<BooleanTargetScope, Error> {
    if let Some(entries) = input.target_bodies.as_deref() {
        return resolve_target_bodies_list(operation, entries, candidates);
    }
    if let Some(geom) = input.target_body_geom.as_ref() {
        return resolve_target_body_geom(operation, geom, candidates, units, history, guid)
            .map(BooleanTargetScope::Single);
    }
    let trimmed = input.target_body.trim();
    if !trimmed.is_empty() {
        return resolve_target_body_name_or_key(operation, trimmed, candidates)
            .map(BooleanTargetScope::Single);
    }
    default_target_scope(operation, candidates)
}

fn default_target_scope(
    operation: PrismBoolean,
    candidates: &[SolidCandidate<'_>],
) -> Result<BooleanTargetScope, Error> {
    match candidates {
        [] => Err(Error(format!(
            "extrude {operation} target: expected at least one current solid body, found 0"
        ))),
        [only] => Ok(BooleanTargetScope::Single(only.body_ref.raw_key.clone())),
        _ => Ok(BooleanTargetScope::AutoIntersected),
    }
}

fn resolve_target_bodies_list(
    operation: PrismBoolean,
    entries: &[Value],
    candidates: &[SolidCandidate<'_>],
) -> Result<BooleanTargetScope, Error> {
    let selectors = parse_target_body_selectors(entries).map_err(Error)?;
    let mut keys = Vec::with_capacity(selectors.len());
    for selector in &selectors {
        let key = resolve_target_body_name_or_key(operation, selector, candidates)?;
        if keys.contains(&key) {
            return Err(Error(format!(
                "extrude {operation} targetBodies duplicate {selector:?}: expected distinct solid bodies"
            )));
        }
        keys.push(key);
    }
    if keys.len() == 1 {
        return Ok(BooleanTargetScope::Single(keys.remove(0)));
    }
    Ok(BooleanTargetScope::Multiple(keys))
}

fn resolve_target_body_name_or_key(
    operation: PrismBoolean,
    selector: &str,
    candidates: &[SolidCandidate<'_>],
) -> Result<Vec<u8>, Error> {
    let refs: Vec<NamedSolidBodyRef> = candidates.iter().map(|c| c.body_ref.clone()).collect();
    let idx = resolve_named_solid_ref_index(selector, &refs, &format!("{operation} targetBody"))
        .map_err(Error)?;
    Ok(candidates[idx].body_ref.raw_key.clone())
}

fn resolve_target_body_geom(
    operation: PrismBoolean,
    value: &Value,
    candidates: &[SolidCandidate<'_>],
    units: &oblikovati_model::units::UnitsOfMeasure,
    history: &DocumentEditHistory,
    guid: DocumentGuid,
) -> Result<Vec<u8>, Error> {
    if candidates.is_empty() {
        return Err(Error(format!(
            "extrude {operation} targetBodyGeom: no solid bodies exist in the part"
        )));
    }
    let has_normal = if let Value::Object(map) = value {
        for key in map.keys() {
            if !matches!(key.as_str(), "point" | "centroid" | "normal") {
                return Err(Error(format!(
                    "extrude targetBodyGeom: unknown key {key:?}; expected point (or centroid) and optional normal"
                )));
            }
        }
        if map.contains_key("point") && map.contains_key("centroid") {
            return Err(Error(
                "extrude targetBodyGeom: specify either point or centroid, not both".into(),
            ));
        }
        map.get("normal").is_some_and(|v| !v.is_null())
    } else {
        false
    };

    let raw_point = face_geom::parse_point_value("targetBodyGeom", value)?;
    let scale = units.working_scale();
    let pref_point = face_geom::to_working_point(units, raw_point);
    let raw_cm_point = [
        raw_point[0] / scale,
        raw_point[1] / scale,
        raw_point[2] / scale,
    ];
    let dist_tol = (face_geom::SURFACE_DIST_TOL_CM / scale).max(1e-3);

    if has_normal {
        let normal_val = value.as_object().and_then(|m| m.get("normal"));
        let raw_normal = parse_vec3_value("targetBodyGeom", "normal", normal_val)?;
        let len = face_geom::dot3(raw_normal, raw_normal).sqrt();
        if !len.is_finite() || len <= 1e-12 {
            return Err(Error(format!(
                "extrude targetBodyGeom: expected non-zero normal [nx, ny, nz], got {raw_normal:?}"
            )));
        }
        let unit_normal = [
            raw_normal[0] / len,
            raw_normal[1] / len,
            raw_normal[2] / len,
        ];
        type FaceBodyMatch = (bool, f64, f64, Vec<u8>);
        let find_best = |query: [f64; 3]| -> Result<Option<FaceBodyMatch>, Error> {
            let mut best: Option<FaceBodyMatch> = None;
            for candidate in candidates {
                let Some((bf, bc, bd, _)) = candidate
                    .body
                    .match_face_by_point_and_normal(history, guid, query, unit_normal, dist_tol)
                    .map_err(Error)?
                else {
                    continue;
                };
                let replace = best
                    .as_ref()
                    .is_none_or(|(pf, pc, pd, _)| (bf, bc, bd) < (*pf, *pc, *pd));
                if replace {
                    best = Some((bf, bc, bd, candidate.body_ref.raw_key.clone()));
                }
            }
            Ok(best)
        };
        let matched = match find_best(pref_point)? {
            Some(hit) => Some(hit),
            None if pref_point != raw_cm_point => find_best(raw_cm_point)?,
            None => None,
        };
        return matched.map(|(_, _, _, key)| key).ok_or_else(|| {
            Error(format!(
                "extrude {operation} targetBodyGeom: no solid body face matched point {raw_point:?} and normal {raw_normal:?}; available bodies: {}",
                format_available_bodies(candidates)
            ))
        });
    }

    let mut best_inside: Option<(f64, Vec<u8>)> = None;
    let mut best_any: Option<(f64, Vec<u8>)> = None;
    for candidate in candidates {
        let props = candidate
            .body
            .physical_properties(history, guid, &candidate.body_ref.raw_key)
            .map_err(Error)?;
        let c = props.geometry.centroid;
        let dist = ((c[0] - pref_point[0]).powi(2)
            + (c[1] - pref_point[1]).powi(2)
            + (c[2] - pref_point[2]).powi(2))
        .sqrt();
        if best_any.as_ref().is_none_or(|(d, _)| dist < *d) {
            best_any = Some((dist, candidate.body_ref.raw_key.clone()));
        }
        if let Ok([xmin, ymin, zmin, xmax, ymax, zmax]) = candidate.body.bounding_box(history, guid)
            && pref_point[0] >= xmin - dist_tol
            && pref_point[0] <= xmax + dist_tol
            && pref_point[1] >= ymin - dist_tol
            && pref_point[1] <= ymax + dist_tol
            && pref_point[2] >= zmin - dist_tol
            && pref_point[2] <= zmax + dist_tol
            && best_inside.as_ref().is_none_or(|(d, _)| dist < *d)
        {
            best_inside = Some((dist, candidate.body_ref.raw_key.clone()));
        }
    }

    best_inside
        .or(best_any)
        .map(|(_, key)| key)
        .ok_or_else(|| {
            Error(format!(
                "extrude {operation} targetBodyGeom: no solid body found near {raw_point:?}; available bodies: {}",
                format_available_bodies(candidates)
            ))
        })
}

fn parse_vec3_value(field: &str, label: &str, value: Option<&Value>) -> Result<[f64; 3], Error> {
    let Some(arr) = value.and_then(Value::as_array) else {
        return Err(Error(format!(
            "extrude {field}: expected {label} [x, y, z] with 3 finite numbers"
        )));
    };
    if arr.len() != 3 {
        return Err(Error(format!(
            "extrude {field}: expected {label} [x, y, z] with 3 finite numbers, got {arr:?}"
        )));
    }
    let mut out = [0.0; 3];
    for (i, item) in arr.iter().enumerate() {
        let Some(f) = item.as_f64().filter(|x| x.is_finite()) else {
            return Err(Error(format!(
                "extrude {field}: expected {label} [x, y, z] with 3 finite numbers"
            )));
        };
        out[i] = f;
    }
    Ok(out)
}

fn format_available_bodies(candidates: &[SolidCandidate<'_>]) -> String {
    if candidates.is_empty() {
        return "none".into();
    }
    candidates
        .iter()
        .map(|c| format!("{} (key={})", c.body_ref.display_name, c.body_ref.hex_key))
        .collect::<Vec<_>>()
        .join(", ")
}
