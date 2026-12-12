// SPDX-License-Identifier: GPL-2.0-only
//! Surfacing (`skin`, `cvSculpt`), work-surface (`get`, `rename`, `setVisible`),
//! and Work-Plane-bound Symmetric Modeling (`symmetry.get`, `symmetry.set`, `symmetry.realize`)
//! wire handlers for `#4248` (`F01`), `#4249` (`F02`), and `#4261`.

use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        stitch::{StitchDefinition, StitchRecipe},
        surfacing_feature::{SurfacingFeatureDefinition, SurfacingInputRefs, SurfacingOperation},
    },
    features::{
        wire_ext::{
            body_key_and_topo, decode_hex_key, decode_json, encode_json, parse_tolerance_mm,
            work_surfaces_snapshot,
        },
        wire_helpers::wire_err,
        wire_surfacing_cv::parse_cv_sculpt_args,
        wire_surfacing_refs::{finalize_with_refs, opt_name, resolve_curve_value},
    },
    kernel::body_queries::hex_key,
    surfacing::primary_surfaces::SkinOptions,
};
use oblikovati_api::wire::{
    FeatureDetail, FeatureInfo, FeatureOutputs, METHOD_SYMMETRY_GET, METHOD_SYMMETRY_REALIZE,
    METHOD_SYMMETRY_SET, METHOD_WORK_SURFACES_GET, METHOD_WORK_SURFACES_RENAME,
    METHOD_WORK_SURFACES_SET_VISIBLE, RenameWorkSurfaceArgs, SetWorkSurfaceVisibleArgs,
    SymmetryRealizeArgs, SymmetryRealizeResult, SymmetrySetArgs, SymmetryState,
    WorkSurfaceDetailResult, WorkSurfaceRefArgs,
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

/// Parse `features.add` for P0 surfacing kinds (`skin`, `cvSculpt`).
pub(crate) fn wire_add_surfacing(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    kind: &str,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let (requested, op, refs) = match kind {
        "skin" => parse_skin_args(doc, eval, p)?,
        KIND_CV_SCULPT => parse_cv_sculpt_args(doc, eval, p)?,
        other => {
            return Err(wire_err(
                "surfacing feature kind",
                format!("skin|cvSculpt, got {other:?}"),
            ));
        }
    };
    finalize_with_refs(doc, kind, requested, op, refs)
}

/// Validate a [`SurfacingOperation`], wrap it into a [`PartFeatureDefinition`], and choose a name.
pub(super) fn finalize_surfacing_feature(
    doc: &PartDocument,
    kind: &str,
    requested: Option<String>,
    op: SurfacingOperation,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let prefix = op.default_feature_prefix();
    let def = SurfacingFeatureDefinition::new(op).map_err(|e| wire_err(kind, e))?;
    let name = requested
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| format!("{prefix}{}", doc.features().features().len() + 1));
    Ok((name, PartFeatureDefinition::Surfacing(Box::new(def))))
}

fn parse_skin_args(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<(Option<String>, SurfacingOperation, SurfacingInputRefs), DomainError> {
    let items = p
        .get("sectionRefs")
        .or_else(|| p.get("sections"))
        .and_then(Value::as_array)
        .ok_or_else(|| wire_err("skin", "at least 2 section curves"))?;
    if items.len() < 2 {
        return Err(wire_err("skin", "at least 2 section curves"));
    }
    let (sections, curve_refs) = resolve_skin_sections(doc, eval, items)?;
    let options = parse_skin_options(p)?;
    let refs = SurfacingInputRefs {
        sketch_curve_refs: curve_refs,
        ..Default::default()
    };
    Ok((
        opt_name(p),
        SurfacingOperation::Skin { sections, options },
        refs,
    ))
}

fn resolve_skin_sections(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    items: &[Value],
) -> Result<
    (
        Vec<crate::surfacing::NurbsCurve3D>,
        Vec<crate::feature::surfacing_feature::SurfacingGeometryRef>,
    ),
    DomainError,
> {
    let mut sections = Vec::with_capacity(items.len());
    let mut curve_refs = Vec::new();
    for item in items {
        let resolved = resolve_curve_value(doc, eval, item, "skin.sections")?;
        sections.push(resolved.curve);
        if let Some(r) = resolved.geom_ref {
            curve_refs.push(r);
        }
    }
    Ok((sections, curve_refs))
}

fn parse_skin_options(p: &Value) -> Result<Option<SkinOptions>, DomainError> {
    p.get("options")
        .filter(|v| !v.is_null())
        .map(|v| serde_json::from_value(v.clone()).map_err(|e| wire_err("skin.options", e)))
        .transpose()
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
    let surfaces = work_surfaces_snapshot(doc, eval)?;
    let current = find_surface_by_index(&surfaces, args.index)?;
    doc.set_body_name(current.ref_, trimmed);
    let refreshed = work_surfaces_snapshot(doc, eval)?;
    let surface = find_surface_by_index(&refreshed, args.index)?;
    encode_json(&WorkSurfaceDetailResult { surface })
}

fn handle_work_surface_visible(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: SetWorkSurfaceVisibleArgs = decode_json(METHOD_WORK_SURFACES_SET_VISIBLE, json)?;
    let surfaces = work_surfaces_snapshot(doc, eval)?;
    let current = find_surface_by_index(&surfaces, args.index)?;
    doc.set_work_surface_visible(current.ref_, args.visible);
    let refreshed = work_surfaces_snapshot(doc, eval)?;
    let surface = find_surface_by_index(&refreshed, args.index)?;
    encode_json(&WorkSurfaceDetailResult { surface })
}

fn find_surface_by_index(
    surfaces: &[oblikovati_api::wire::WorkSurfaceInfo],
    index: i64,
) -> Result<oblikovati_api::wire::WorkSurfaceInfo, DomainError> {
    surfaces
        .iter()
        .find(|s| s.index == index)
        .cloned()
        .ok_or_else(|| wire_err("workSurface", format!("existing surface index {index}")))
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
    let keys = collect_non_empty_keys(args.target_body_keys);
    let state = SymmetryState {
        enabled: args.enabled,
        work_plane_ref: plane_ref,
        target_body_keys: (!keys.is_empty()).then_some(keys),
        collection_id: args.collection_id.trim().to_owned(),
        centerline_continuity: continuity.into(),
        show_zebra: args.show_zebra,
    };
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
    let plane_ref = resolve_realize_plane_ref(&args, &active);
    let (origin, normal) = resolve_plane_frame(doc, eval, &plane_ref)?;
    let body_key = resolve_mirror_source_key(doc, eval, &args, &active)?;
    let (mirror_detail, mirror_outputs) =
        append_symmetry_mirror(doc, eval, &args, body_key.clone(), origin, normal)?;
    if !args.stitch {
        return encode_json(&SymmetryRealizeResult {
            mirror_feature: mirror_detail,
            stitch_feature: None,
            outputs: mirror_outputs,
        });
    }
    let (stitch_detail, stitch_outputs) =
        append_symmetry_stitch(doc, eval, &args, body_key, &mirror_outputs.body_key)?;
    encode_json(&SymmetryRealizeResult {
        mirror_feature: mirror_detail,
        stitch_feature: Some(Box::new(stitch_detail)),
        outputs: stitch_outputs,
    })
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
    let name = if args.name.trim().is_empty() {
        format!("SymmetryMirror{}", doc.features().features().len() + 1)
    } else {
        args.name.trim().to_owned()
    };
    let mirror_def = PartFeatureDefinition::mirror_new_solid(body_key, origin, normal)?;
    let mirror_id = doc.append_feature(&name, mirror_def)?;
    let evaluated = eval.evaluate(doc)?;
    Ok((
        build_feature_detail(mirror_id, &name, KIND_MIRROR, &evaluated),
        build_feature_outputs(mirror_id, &evaluated),
    ))
}

fn append_symmetry_stitch(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &SymmetryRealizeArgs,
    body_key: Vec<u8>,
    mirrored_hex: &str,
) -> Result<(FeatureDetail, FeatureOutputs), DomainError> {
    let mirrored_key = decode_hex_key(mirrored_hex)?;
    let tol_opt =
        (!args.stitch_tolerance.trim().is_empty()).then_some(args.stitch_tolerance.as_str());
    let tol_mm = parse_tolerance_mm(tol_opt)?;
    let stitch_def = StitchDefinition::from_recipe(StitchRecipe {
        version: 1,
        surfaces: vec![body_key, mirrored_key],
        maintain_as_surface: true,
        maximum_tolerance_mm: tol_mm,
        show_edge_conditions: false,
        show_near_tangent: false,
    })
    .map_err(|e| wire_err(METHOD_SYMMETRY_REALIZE, e))?;
    let name = format!("SymmetryStitch{}", doc.features().features().len() + 1);
    let id = doc.append_feature(&name, PartFeatureDefinition::Stitch(Box::new(stitch_def)))?;
    let evaluated = eval.evaluate(doc)?;
    Ok((
        build_feature_detail(id, &name, KIND_STITCH, &evaluated),
        build_feature_outputs(id, &evaluated),
    ))
}

fn resolve_mirror_source_key(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &SymmetryRealizeArgs,
    active: &SymmetryState,
) -> Result<Vec<u8>, DomainError> {
    let explicit = args
        .target_body_keys
        .as_deref()
        .filter(|list| !list.is_empty())
        .or_else(|| active.target_body_keys.as_deref().filter(|l| !l.is_empty()));
    if let Some(keys) = explicit {
        return decode_hex_key(&keys[0]);
    }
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
        "origin/plane/xz".into()
    } else {
        trimmed.to_ascii_lowercase()
    }
}

fn resolve_plane_frame(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    plane_ref: &str,
) -> Result<([f64; 3], [f64; 3]), DomainError> {
    match plane_ref {
        "origin/plane/xy" | "xy" => return Ok(([0.0; 3], [0.0, 0.0, 1.0])),
        "origin/plane/xz" | "xz" => return Ok(([0.0; 3], [0.0, 1.0, 0.0])),
        "origin/plane/yz" | "yz" => return Ok(([0.0; 3], [1.0, 0.0, 0.0])),
        _ => {}
    }
    let id_str = plane_ref.strip_prefix("plane/").ok_or_else(|| {
        wire_err(
            "workPlaneRef",
            format!("origin/plane/{{xy,xz,yz}} or plane/<id>, got {plane_ref:?}"),
        )
    })?;
    let id = id_str.parse::<u64>().map(FeatureId).map_err(|_| {
        wire_err(
            "workPlaneRef",
            format!("numeric plane id, got {plane_ref:?}"),
        )
    })?;
    let evaluated = eval.evaluate(doc)?;
    let datum = evaluated
        .datum_plane(id)
        .map_err(|e| wire_err("workPlaneRef", e))?;
    Ok((datum.recipe().origin, datum.normal()))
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

fn build_feature_outputs(id: FeatureId, evaluated: &EvaluatedPart) -> FeatureOutputs {
    let scope = evaluated.scope();
    let guid = evaluated.document_guid();
    let Some((index, (_, solid))) = evaluated
        .evaluation()
        .ordered_body_slots()
        .enumerate()
        .find(|(_, ((fid, _), _))| *fid == id)
    else {
        return FeatureOutputs::default();
    };
    FeatureOutputs {
        body_index: Some(Box::new(index as i64)),
        body_key: solid
            .body_reference_key(scope, guid)
            .map(hex_key)
            .unwrap_or_default(),
        face_keys: solid
            .face_reference_keys(scope, guid)
            .ok()
            .map(|list| list.into_iter().map(|k| hex_key(&k)).collect()),
        edge_keys: solid
            .edge_reference_keys(scope, guid)
            .ok()
            .map(|list| list.into_iter().map(|k| hex_key(&k)).collect()),
        ..FeatureOutputs::default()
    }
}
