// SPDX-License-Identifier: GPL-2.0-only
//! Surfacing (`cvSculpt`), work-surface (`get`, `rename`, `setVisible`), and Work-Plane-bound
//! Symmetric Modeling (`symmetry.{get,set,realize}`) wire handlers (#4248, #4249, #4261).

use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    feature::{
        FeatureId,
        hole::HoleOriginPlane,
        part::PartFeatureDefinition,
        stitch::{StitchDefinition, StitchRecipe},
    },
    features::{
        wire_ext::{
            body_key_and_topo, decode_json, encode_json, parse_tolerance_mm, work_surfaces_snapshot,
        },
        wire_helpers::{decode_hex_bytes, wire_err},
        wire_plane_ref::{ResolvedPlaneRef, resolve_origin_or_work_plane},
        wire_surfacing_cv::parse_cv_sculpt_args,
        wire_surfacing_refs::finalize_with_refs,
    },
    kernel::body_queries::{hex_key, hex_keys},
};
use oblikovati_api::wire::{
    FeatureDetail, FeatureInfo, FeatureOutputs, METHOD_SYMMETRY_GET, METHOD_SYMMETRY_REALIZE,
    METHOD_SYMMETRY_SET, METHOD_WORK_SURFACES_GET, METHOD_WORK_SURFACES_RENAME,
    METHOD_WORK_SURFACES_SET_VISIBLE, RenameWorkSurfaceArgs, SetWorkSurfaceVisibleArgs,
    SymmetryRealizeArgs, SymmetryRealizeResult, SymmetrySetArgs, SymmetryState,
    WorkSurfaceDetailResult, WorkSurfaceInfo, WorkSurfaceRefArgs,
    featureargs::{KIND_CV_SCULPT, KIND_MIRROR, KIND_STITCH},
};
use oblikovati_foundation::DomainError;
use serde_json::Value;

/// Dispatch `workSurfaces.{get,rename,setVisible}` and `symmetry.{get,set,realize}`.
pub(super) fn try_dispatch_surfacing(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_WORK_SURFACES_GET => handle_work_surface_get(doc, eval, json),
        METHOD_WORK_SURFACES_RENAME => handle_work_surface_rename(doc, eval, json),
        METHOD_WORK_SURFACES_SET_VISIBLE => handle_work_surface_visible(doc, eval, json),
        METHOD_SYMMETRY_GET => encode_json(&doc.symmetry_state()),
        METHOD_SYMMETRY_SET => handle_symmetry_set(doc, eval, json),
        METHOD_SYMMETRY_REALIZE => handle_symmetry_realize(doc, eval, json),
        _ => return None,
    })
}

/// Parse `features.add` for canonical `cvSculpt`.
pub(crate) fn wire_add_cv_sculpt(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let (op, refs) = parse_cv_sculpt_args(doc, eval, p)?;
    finalize_with_refs(doc, KIND_CV_SCULPT, op, refs)
}

fn handle_work_surface_get(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: WorkSurfaceRefArgs = decode_json(METHOD_WORK_SURFACES_GET, json)?;
    let surfaces = work_surfaces_snapshot(doc, eval)?;
    let surface = find_surface_by_index(&surfaces, args.index)?;
    encode_json(&WorkSurfaceDetailResult { surface })
}

fn handle_work_surface_rename(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: RenameWorkSurfaceArgs = decode_json(METHOD_WORK_SURFACES_RENAME, json)?;
    let trimmed = args.name.trim();
    if trimmed.is_empty() {
        return Err(wire_err(
            METHOD_WORK_SURFACES_RENAME,
            "non-empty surface name",
        ));
    }
    let current = find_surface_by_index(&work_surfaces_snapshot(doc, eval)?, args.index)?;
    doc.set_body_name(current.ref_, trimmed);
    let surface = find_surface_by_index(&work_surfaces_snapshot(doc, eval)?, args.index)?;
    encode_json(&WorkSurfaceDetailResult { surface })
}

fn handle_work_surface_visible(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: SetWorkSurfaceVisibleArgs = decode_json(METHOD_WORK_SURFACES_SET_VISIBLE, json)?;
    let current = find_surface_by_index(&work_surfaces_snapshot(doc, eval)?, args.index)?;
    doc.set_work_surface_visible(current.ref_, args.visible);
    let surface = find_surface_by_index(&work_surfaces_snapshot(doc, eval)?, args.index)?;
    encode_json(&WorkSurfaceDetailResult { surface })
}

fn find_surface_by_index(
    surfaces: &[WorkSurfaceInfo],
    index: i64,
) -> Result<WorkSurfaceInfo, DomainError> {
    surfaces
        .iter()
        .find(|s| s.index == index)
        .cloned()
        .ok_or_else(|| wire_err("workSurface", format!("existing surface index {index}")))
}

fn build_symmetry_state(
    args: SymmetrySetArgs,
    work_plane_ref: String,
    continuity: &str,
) -> SymmetryState {
    let keys = collect_non_empty_keys(args.target_body_keys);
    SymmetryState {
        enabled: args.enabled,
        work_plane_ref,
        target_body_keys: (!keys.is_empty()).then_some(keys),
        collection_id: args.collection_id.trim().to_owned(),
        centerline_continuity: continuity.into(),
        show_zebra: args.show_zebra,
    }
}

fn handle_symmetry_set(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: SymmetrySetArgs = decode_json(METHOD_SYMMETRY_SET, json)?;
    let plane_ref = normalize_plane_ref(&args.work_plane_ref);
    let _ = resolve_plane_frame(doc, eval, &plane_ref)?;
    let continuity = parse_continuity(&args.centerline_continuity)?;
    let state = build_symmetry_state(args, plane_ref, continuity);
    doc.set_symmetry_state(state.clone());
    encode_json(&state)
}

fn collect_non_empty_keys(raw: Option<Vec<String>>) -> Vec<String> {
    raw.unwrap_or_default()
        .into_iter()
        .map(|k| k.trim().to_owned())
        .filter(|k| !k.is_empty())
        .collect()
}

fn handle_symmetry_realize(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args = decode_symmetry_realize_args(json)?;
    let active = doc.symmetry_state();
    let result = realize_symmetry(doc, eval, &args, &active)?;
    end_symmetry_display(doc, active);
    encode_json(&result)
}

fn realize_symmetry(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &SymmetryRealizeArgs,
    active: &SymmetryState,
) -> Result<SymmetryRealizeResult, DomainError> {
    let plane = resolve_realize_plane_ref(args, active);
    let (origin, normal) = resolve_plane_frame(doc, eval, &plane)?;
    let source = resolve_mirror_source_key(doc, eval, args, active)?;
    let (mirror_feature, mirrored) =
        append_symmetry_mirror(doc, eval, args, source.clone(), origin, normal)?;
    let (stitch_feature, outputs) = maybe_stitch_symmetry(doc, eval, args, source, mirrored)?;
    Ok(SymmetryRealizeResult {
        mirror_feature,
        stitch_feature,
        outputs,
    })
}

/// The real mirrored body takes the place of the drawn half. The plane stays for the next time.
fn end_symmetry_display(doc: &mut PartDocument, active: SymmetryState) {
    if active.enabled {
        doc.set_symmetry_state(SymmetryState {
            enabled: false,
            ..active
        });
    }
}

fn maybe_stitch_symmetry(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &SymmetryRealizeArgs,
    body_key: Vec<u8>,
    mirror_outputs: FeatureOutputs,
) -> Result<(Option<Box<FeatureDetail>>, FeatureOutputs), DomainError> {
    if !args.stitch {
        return Ok((None, mirror_outputs));
    }
    let (detail, out) =
        append_symmetry_stitch(doc, eval, args, body_key, &mirror_outputs.body_key)?;
    Ok((Some(Box::new(detail)), out))
}

fn decode_symmetry_realize_args(json: &str) -> Result<SymmetryRealizeArgs, DomainError> {
    if json.trim().is_empty() || json.trim() == "{}" {
        return Ok(SymmetryRealizeArgs::default());
    }
    decode_json(METHOD_SYMMETRY_REALIZE, json)
}

fn resolve_realize_plane_ref(args: &SymmetryRealizeArgs, active: &SymmetryState) -> String {
    if args.work_plane_ref.trim().is_empty() {
        normalize_plane_ref(&active.work_plane_ref)
    } else {
        normalize_plane_ref(&args.work_plane_ref)
    }
}

fn append_symmetry_mirror(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &SymmetryRealizeArgs,
    body_key: Vec<u8>,
    origin: [f64; 3],
    normal: [f64; 3],
) -> Result<(FeatureDetail, FeatureOutputs), DomainError> {
    let name = symmetry_mirror_name(doc, &args.name);
    let mirror_def = PartFeatureDefinition::mirror_new_solid(body_key, origin, normal)?;
    let mirror_id = doc.append_feature(&name, mirror_def)?;
    let evaluated = eval.evaluate(doc)?;
    Ok((
        build_feature_detail(mirror_id, &name, KIND_MIRROR, &evaluated),
        build_feature_outputs(mirror_id, &evaluated),
    ))
}

fn symmetry_mirror_name(doc: &PartDocument, requested: &str) -> String {
    if requested.trim().is_empty() {
        format!("SymmetryMirror{}", doc.features().features().len() + 1)
    } else {
        requested.trim().to_owned()
    }
}

fn append_symmetry_stitch(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &SymmetryRealizeArgs,
    body_key: Vec<u8>,
    mirrored_hex: &str,
) -> Result<(FeatureDetail, FeatureOutputs), DomainError> {
    let stitch_def = build_symmetry_stitch_def(doc, args, body_key, mirrored_hex)?;
    let name = format!("SymmetryStitch{}", doc.features().features().len() + 1);
    let id = doc.append_feature(&name, PartFeatureDefinition::Stitch(Box::new(stitch_def)))?;
    let evaluated = eval.evaluate(doc)?;
    Ok((
        build_feature_detail(id, &name, KIND_STITCH, &evaluated),
        build_feature_outputs(id, &evaluated),
    ))
}

fn build_symmetry_stitch_def(
    doc: &PartDocument,
    args: &SymmetryRealizeArgs,
    body_key: Vec<u8>,
    mirrored_hex: &str,
) -> Result<StitchDefinition, DomainError> {
    let mirrored_key = decode_hex_bytes("reference key", mirrored_hex)?;
    let tol_opt =
        (!args.stitch_tolerance.trim().is_empty()).then_some(args.stitch_tolerance.as_str());
    let recipe = StitchRecipe {
        version: 1,
        surfaces: vec![body_key, mirrored_key],
        maintain_as_surface: true,
        maximum_tolerance_mm: parse_tolerance_mm(doc, tol_opt)?,
        show_edge_conditions: false,
        show_near_tangent: false,
        options: Default::default(),
    };
    StitchDefinition::from_recipe(recipe).map_err(|e| wire_err(METHOD_SYMMETRY_REALIZE, e))
}

fn resolve_mirror_source_key(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &SymmetryRealizeArgs,
    active: &SymmetryState,
) -> Result<Vec<u8>, DomainError> {
    if let Some(key) = explicit_mirror_key(args, active) {
        return decode_hex_bytes("reference key", key);
    }
    first_live_body_key(doc, eval)
}

fn explicit_mirror_key<'a>(
    args: &'a SymmetryRealizeArgs,
    active: &'a SymmetryState,
) -> Option<&'a str> {
    args.target_body_keys
        .as_deref()
        .filter(|list| !list.is_empty())
        .or_else(|| active.target_body_keys.as_deref().filter(|l| !l.is_empty()))
        .map(|list| list[0].as_str())
}

fn first_live_body_key(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
) -> Result<Vec<u8>, DomainError> {
    let evaluated = eval.evaluate(doc)?;
    for (_, solid) in evaluated.evaluation().ordered_body_slots() {
        if let Ok((raw, _)) = body_key_and_topo(solid, &evaluated, METHOD_SYMMETRY_REALIZE) {
            return Ok(raw.to_vec());
        }
    }
    Err(wire_err(
        METHOD_SYMMETRY_REALIZE,
        "at least one body to mirror",
    ))
}

fn normalize_plane_ref(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return "origin/plane/xz".into();
    }
    let lower = trimmed.to_ascii_lowercase();
    if matches!(
        lower.as_str(),
        "xy" | "xz" | "yz" | "origin/plane/xy" | "origin/plane/xz" | "origin/plane/yz"
    ) {
        return lower;
    }
    trimmed.to_owned()
}

fn resolve_plane_frame(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    plane_ref: &str,
) -> Result<([f64; 3], [f64; 3]), DomainError> {
    match resolve_origin_or_work_plane(doc, plane_ref, "workPlaneRef")? {
        ResolvedPlaneRef::Origin(HoleOriginPlane::Xy) => Ok(([0.0; 3], [0.0, 0.0, 1.0])),
        ResolvedPlaneRef::Origin(HoleOriginPlane::Xz) => Ok(([0.0; 3], [0.0, 1.0, 0.0])),
        ResolvedPlaneRef::Origin(HoleOriginPlane::Yz) => Ok(([0.0; 3], [1.0, 0.0, 0.0])),
        ResolvedPlaneRef::WorkPlane(id) => {
            let evaluated = eval.evaluate(doc)?;
            let datum = evaluated
                .datum_plane(id)
                .map_err(|e| wire_err("workPlaneRef", e))?;
            Ok((datum.recipe().origin, datum.normal()))
        }
    }
}

fn parse_continuity(raw: &str) -> Result<&'static str, DomainError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "g1" => Ok("g1"),
        "none" | "g0" => Ok("none"),
        "g2" => Ok("g2"),
        other => Err(wire_err(
            "centerlineContinuity",
            format!("none|g1|g2, got {other:?}"),
        )),
    }
}

fn build_feature_detail(
    id: FeatureId,
    name: &str,
    kind: &str,
    evaluated: &EvaluatedPart,
) -> FeatureDetail {
    FeatureDetail {
        feature_info: FeatureInfo {
            id: id.0,
            name: name.into(),
            kind: kind.into(),
            suppressed: false,
            health: evaluated.feature_health_summary(id),
        },
        ..FeatureDetail::default()
    }
}

fn outputs_for_body(
    index: usize,
    solid: &crate::kernel::NamedSolid,
    evaluated: &EvaluatedPart,
) -> FeatureOutputs {
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    let body_key = solid
        .body_reference_key(scope, guid)
        .map(hex_key)
        .unwrap_or_default();
    FeatureOutputs {
        body_index: Some(Box::new(index as i64)),
        body_key,
        face_keys: encode_key_list(solid.face_reference_keys(scope, guid)),
        edge_keys: encode_key_list(solid.edge_reference_keys(scope, guid)),
        ..FeatureOutputs::default()
    }
}

pub(super) fn build_feature_outputs(id: FeatureId, evaluated: &EvaluatedPart) -> FeatureOutputs {
    let found = evaluated
        .evaluation()
        .ordered_body_slots()
        .enumerate()
        .find(|(_, ((fid, _), _))| *fid == id);
    match found {
        Some((index, (_, solid))) => outputs_for_body(index, solid, evaluated),
        None => FeatureOutputs::default(),
    }
}

fn encode_key_list(res: Result<Vec<Vec<u8>>, String>) -> Option<Vec<String>> {
    res.ok().map(|list| hex_keys(&list))
}
