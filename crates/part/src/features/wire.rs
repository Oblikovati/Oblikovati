// SPDX-License-Identifier: GPL-2.0-only
//! Thin canonical wire router for the Part Bounded Context delegating all feature and datum
//! logic to the owning vertical `crates/part/src/features/<name>/` slices.

use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    feature::{FeatureId, part::PartFeatureDefinition},
    features::{
        PartFeatureKind, chamfer, circular_pattern, combine, delete_body, delete_face, direct_edit,
        draft, extrude, fillet, hole, loft, mirror, move_body, rectangular_pattern, replace_face,
        revolve, sculpt, shell, spec_for, split, sweep, thicken_offset,
        wire_helpers::{require_non_empty_edit, wire_err},
        work_axis, work_plane, work_point,
    },
};
use oblikovati_api::wire::{
    AddFeatureArgs, BodyIndexArgs, CreateWorkAxisArgs, CreateWorkPointArgs, EditFeatureArgs,
    FeatureDetail, FeatureDetailResult, FeatureInfo, FeatureRefArgs, METHOD_BODY_DELETE,
    METHOD_FEATURES_ADD, METHOD_FEATURES_EDIT, METHOD_FEATURES_GET, METHOD_FEATURES_RENAME,
    METHOD_WORK_AXES_CREATE, METHOD_WORK_AXES_LIST, METHOD_WORK_PLANES_CREATE,
    METHOD_WORK_PLANES_FLIP_NORMAL, METHOD_WORK_PLANES_LIST, METHOD_WORK_PLANES_REDEFINE,
    METHOD_WORK_POINTS_CREATE, METHOD_WORK_POINTS_LIST, RenameFeatureArgs, featureargs,
};
use oblikovati_foundation::DomainError;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;

/// Dispatch one canonical Part wire method against a live [`PartDocument`] and [`PartEvaluationService`].
pub(crate) fn dispatch_wire(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    request_json: &str,
) -> Result<String, DomainError> {
    match method {
        METHOD_FEATURES_ADD => handle_add(doc, eval, request_json),
        METHOD_FEATURES_GET => handle_get(doc, eval, request_json),
        METHOD_FEATURES_EDIT => handle_edit(doc, eval, request_json),
        METHOD_FEATURES_RENAME => handle_rename(doc, eval, request_json),
        METHOD_BODY_DELETE => handle_body_delete(doc, eval, request_json),
        _ => dispatch_datum_wire(doc, eval, method, request_json),
    }
}

fn dispatch_datum_wire(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Result<String, DomainError> {
    match method {
        METHOD_WORK_PLANES_CREATE
        | METHOD_WORK_PLANES_REDEFINE
        | METHOD_WORK_PLANES_FLIP_NORMAL
        | METHOD_WORK_PLANES_LIST => dispatch_plane_wire(doc, eval, method, json),
        METHOD_WORK_AXES_CREATE | METHOD_WORK_AXES_LIST => {
            dispatch_axis_wire(doc, eval, method, json)
        }
        METHOD_WORK_POINTS_CREATE | METHOD_WORK_POINTS_LIST => {
            dispatch_point_wire(doc, eval, method, json)
        }
        _ => crate::features::wire_ext::dispatch_extended(doc, eval, method, json),
    }
}

fn dispatch_plane_wire(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Result<String, DomainError> {
    use work_plane::wire as wp;
    match method {
        METHOD_WORK_PLANES_CREATE => call_typed_wire(doc, eval, method, json, wp::create),
        METHOD_WORK_PLANES_REDEFINE => call_typed_wire(doc, eval, method, json, wp::redefine),
        METHOD_WORK_PLANES_FLIP_NORMAL => call_typed_wire(doc, eval, method, json, wp::flip_normal),
        _ => list_work_planes(doc, eval),
    }
}

fn list_work_planes(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
) -> Result<String, DomainError> {
    let evaluated = eval.evaluate(doc)?;
    encode_json(&work_plane::wire::list(doc, &evaluated)?)
}

fn call_typed_wire<Req: DeserializeOwned, Res: Serialize>(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
    handler: fn(&mut PartDocument, &mut PartEvaluationService, &Req) -> Result<Res, DomainError>,
) -> Result<String, DomainError> {
    let req: Req = decode_json(method, json)?;
    encode_json(&handler(doc, eval, &req)?)
}

fn dispatch_axis_wire(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Result<String, DomainError> {
    if method == METHOD_WORK_AXES_CREATE {
        let req: CreateWorkAxisArgs = decode_json(method, json)?;
        return encode_json(&work_axis::wire::create(doc, eval, &req)?);
    }
    let evaluated = eval.evaluate(doc)?;
    encode_json(&work_axis::wire::list(doc, &evaluated))
}

fn dispatch_point_wire(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Result<String, DomainError> {
    if method == METHOD_WORK_POINTS_CREATE {
        let req: CreateWorkPointArgs = decode_json(method, json)?;
        return encode_json(&work_point::wire::create(doc, eval, &req)?);
    }
    let evaluated = eval.evaluate(doc)?;
    encode_json(&work_point::wire::list(doc, &evaluated))
}

fn handle_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    request_json: &str,
) -> Result<String, DomainError> {
    let args: AddFeatureArgs = decode_json(METHOD_FEATURES_ADD, request_json)?;
    let (name, def) = route_add_kind(doc, eval, &args)?;
    let is_wrapped = is_wrapped_cylinder_prism(doc, &def);
    let kind = def.kind().to_owned();
    let id = doc.append_feature(&name, def)?;
    let health = eval.evaluate(doc)?.feature_health_summary(id);
    if is_wrapped && !health.is_empty() {
        let _ = doc.delete_feature(id);
        return Err(wire_err("wrapped cylinder extrude", health));
    }
    encode_json(&active_feature_info(id, name, kind, health))
}

fn active_feature_info(id: FeatureId, name: String, kind: String, health: String) -> FeatureInfo {
    FeatureInfo {
        id: id.0,
        name,
        kind,
        suppressed: false,
        health,
    }
}

fn is_wrapped_cylinder_prism(doc: &PartDocument, def: &PartFeatureDefinition) -> bool {
    let PartFeatureDefinition::SketchPrism(prism) = def else {
        return false;
    };
    doc.sketches()
        .get(prism.sketch())
        .is_ok_and(|placed| placed.is_wrapped_cylinder())
}

fn route_add_kind(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &AddFeatureArgs,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let p = args.args.0.as_ref().unwrap_or(&Value::Null);
    match args.kind.as_str() {
        featureargs::KIND_EXTRUDE => extrude::wire_add(doc, eval, p),
        featureargs::KIND_REVOLVE => revolve::wire_add(doc, p),
        featureargs::KIND_SWEEP => sweep::wire_add(doc, p),
        featureargs::KIND_LOFT => loft::wire_add(p),
        featureargs::KIND_PATTERN_RECTANGULAR => rectangular_pattern::wire_add(doc, p),
        featureargs::KIND_PATTERN_CIRCULAR => circular_pattern::wire_add(doc, p),
        _ => route_add_modify_kind(doc, eval, &args.kind, p),
    }
}

fn route_add_modify_kind(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    kind: &str,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    if let Some(res) = route_dressup_kind(doc, eval, kind, p) {
        return res;
    }
    match kind {
        featureargs::KIND_DIRECT_EDIT => direct_edit::wire_add(doc, eval, p),
        featureargs::KIND_DELETE_FACE => delete_face::wire_add(doc, eval, p),
        featureargs::KIND_REPLACE_FACE => replace_face::wire_add(doc, eval, p),
        featureargs::KIND_SCULPT => sculpt::wire_add(doc, eval, p),
        featureargs::KIND_MOVE_BODY => move_body::wire_add(doc, eval, p),
        featureargs::KIND_MIRROR => mirror::wire_add(doc, eval, p),
        _ => route_add_ext_or_surfacing_kind(doc, eval, kind, p),
    }
}

fn route_add_ext_or_surfacing_kind(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    kind: &str,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    match kind {
        featureargs::KIND_NON_PARAMETRIC_BASE_FEATURE => {
            crate::features::wire_ext::wire_add_non_parametric(doc, eval, p)
        }
        featureargs::KIND_STITCH => crate::features::wire_ext::wire_add_stitch(doc, eval, p),
        _ => route_add_surfacing_kind(doc, eval, kind, p),
    }
}

fn route_dressup_kind(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    kind: &str,
    p: &Value,
) -> Option<Result<(String, PartFeatureDefinition), DomainError>> {
    Some(match kind {
        featureargs::KIND_FILLET => fillet::wire_add(doc, eval, p),
        featureargs::KIND_CHAMFER => chamfer::wire_add(doc, eval, p),
        featureargs::KIND_DRAFT => draft::wire_add(doc, eval, p),
        featureargs::KIND_HOLE => hole::wire_add(doc, eval, p),
        featureargs::KIND_SHELL => shell::wire_add(doc, eval, p),
        featureargs::KIND_THICKEN => thicken_offset::wire_add(doc, eval, p),
        featureargs::KIND_COMBINE => combine::wire_add(doc, eval, p),
        featureargs::KIND_SPLIT => split::wire_add(doc, eval, p, false),
        featureargs::KIND_SPLIT_SOLID => split::wire_add(doc, eval, p, true),
        _ => return None,
    })
}

type SurfacingAddFn = fn(
    &mut PartDocument,
    &mut PartEvaluationService,
    &Value,
) -> Result<(String, PartFeatureDefinition), DomainError>;

/// Declarative dispatch table for all 23 contracted surfacing `featureargs::KIND_*` operations.
const SURFACING_ADD_TABLE: &[(&str, SurfacingAddFn)] = &[
    (
        featureargs::KIND_BOUNDARY_PATCH,
        crate::features::wire_surfacing_primary::wire_add_boundary_patch,
    ),
    (
        featureargs::KIND_RULED_SURFACE,
        crate::features::wire_surfacing_primary::wire_add_ruled_surface,
    ),
    (
        featureargs::KIND_NETWORK_SURFACE,
        crate::features::wire_surfacing_primary::wire_add_network_surface,
    ),
    (
        featureargs::KIND_FILL_SURFACE,
        crate::features::wire_surfacing_fill::wire_add_fill_surface,
    ),
    (
        featureargs::KIND_FIT_SURFACE,
        crate::features::wire_surfacing_fill::wire_add_fit_surface,
    ),
    (
        featureargs::KIND_BRIDGE_SURFACE,
        crate::features::wire_surfacing_fill::wire_add_bridge_surface,
    ),
    (
        featureargs::KIND_SURFACE_OFFSET,
        crate::features::wire_surfacing_fill::wire_add_surface_offset,
    ),
    (
        featureargs::KIND_SURFACE_FILLET,
        crate::features::wire_surfacing_fillets::wire_add_surface_fillet,
    ),
    (
        featureargs::KIND_TRIM,
        crate::features::wire_surfacing_trim::wire_add_trim,
    ),
    (
        featureargs::KIND_EXTEND,
        crate::features::wire_surfacing_trim::wire_add_extend,
    ),
    (
        featureargs::KIND_ALIGN_SURFACE,
        crate::features::wire_surfacing_align::wire_add_align_surface,
    ),
    (
        featureargs::KIND_REBUILD_SURFACE,
        crate::features::wire_surfacing_align::wire_add_rebuild_surface,
    ),
    (
        featureargs::KIND_FAIR_SURFACE,
        crate::features::wire_surfacing_align::wire_add_fair_surface,
    ),
    (
        featureargs::KIND_CV_CURVE,
        crate::features::wire_surfacing_curves::wire_add_cv_curve,
    ),
    (
        featureargs::KIND_EDIT_POINT_CURVE,
        crate::features::wire_surfacing_curves::wire_add_edit_point_curve,
    ),
    (
        featureargs::KIND_BLEND_CURVE,
        crate::features::wire_surfacing_curves::wire_add_blend_curve,
    ),
    (
        featureargs::KIND_CV_SCULPT,
        crate::features::wire_surfacing::wire_add_cv_sculpt,
    ),
    (
        featureargs::KIND_DEFORM,
        crate::features::wire_surfacing_deform::wire_add_deform,
    ),
    (
        featureargs::KIND_FREEFORM_BOX,
        crate::features::wire_surfacing_subd::wire_add_freeform_box,
    ),
    (
        featureargs::KIND_FREEFORM_PLANE,
        crate::features::wire_surfacing_subd::wire_add_freeform_plane,
    ),
    (
        featureargs::KIND_FREEFORM_QUAD_BALL,
        crate::features::wire_surfacing_subd::wire_add_freeform_quad_ball,
    ),
    (
        featureargs::KIND_CONVERT_TO_BASE_FEATURE,
        crate::features::wire_surfacing_subd::wire_add_convert_to_base_feature,
    ),
    (
        featureargs::KIND_MESH,
        crate::features::wire_surfacing_mesh::wire_add_mesh,
    ),
];

fn route_add_surfacing_kind(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    kind: &str,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    if let Some((_, handler)) = SURFACING_ADD_TABLE.iter().find(|(k, _)| *k == kind) {
        return handler(doc, eval, p);
    }
    Err(wire_err(
        "add feature kind",
        format!("supported kind, got {kind:?}"),
    ))
}

fn handle_body_delete(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    request_json: &str,
) -> Result<String, DomainError> {
    let args: BodyIndexArgs = decode_json(METHOD_BODY_DELETE, request_json)?;
    let def = delete_body::wire_delete(doc, eval, args.body_index)?;
    let name = format!("DeleteBody{}", doc.features().features().len() + 1);
    let kind = def.kind().to_owned();
    let id = doc.append_feature(&name, def)?;
    let evaluated = eval.evaluate(doc)?;
    encode_json(&FeatureInfo {
        id: id.0,
        name,
        kind,
        suppressed: false,
        health: evaluated.feature_health_summary(id),
    })
}

fn handle_get(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    request_json: &str,
) -> Result<String, DomainError> {
    let args: FeatureRefArgs = decode_json(METHOD_FEATURES_GET, request_json)?;
    let evaluated = eval.evaluate(doc)?;
    encode_json(&feature_detail_result(doc, &evaluated, FeatureId(args.id))?)
}

fn handle_rename(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    request_json: &str,
) -> Result<String, DomainError> {
    let args: RenameFeatureArgs = decode_json(METHOD_FEATURES_RENAME, request_json)?;
    doc.rename_feature(FeatureId(args.id), &args.name)?;
    let evaluated = eval.evaluate(doc)?;
    encode_json(&feature_detail_result(doc, &evaluated, FeatureId(args.id))?)
}

fn handle_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    request_json: &str,
) -> Result<String, DomainError> {
    let req: EditFeatureArgs = decode_json(METHOD_FEATURES_EDIT, request_json)?;
    require_non_empty_edit(&req)?;
    let id = FeatureId(req.id);
    let current = feature_def_clone(doc, id)?;
    let kind = PartFeatureKind::from_definition(&current)
        .ok_or_else(|| wire_err(METHOD_FEATURES_EDIT, "supported PartFeatureKind"))?;
    let updated = (spec_for(kind).apply_edit)(doc, eval, &current, &req)?;
    doc.replace_feature(id, updated)?;
    let evaluated = eval.evaluate(doc)?;
    encode_json(&feature_detail_result(doc, &evaluated, id)?)
}

fn feature_def_clone(
    doc: &PartDocument,
    id: FeatureId,
) -> Result<PartFeatureDefinition, DomainError> {
    doc.features()
        .get(id)
        .map(|f| f.definition().clone())
        .map_err(|e| wire_err(METHOD_FEATURES_EDIT, e))
}

fn feature_detail_result(
    doc: &PartDocument,
    evaluated: &EvaluatedPart,
    id: FeatureId,
) -> Result<FeatureDetailResult, DomainError> {
    let pos = feature_index(doc, id)?;
    let feat = doc
        .features()
        .get(id)
        .map_err(|e| wire_err(METHOD_FEATURES_GET, e))?;
    let scalars = feature_scalars(doc, feat.definition());
    let feature_info = build_feature_info(doc, evaluated, id, feat.name(), feat.definition())?;
    let feature = FeatureDetail {
        feature_info,
        index: pos as i64,
        scalars: (!scalars.is_empty()).then_some(scalars),
        ..FeatureDetail::default()
    };
    Ok(FeatureDetailResult { feature })
}

fn feature_scalars(
    doc: &PartDocument,
    def: &PartFeatureDefinition,
) -> Vec<oblikovati_api::wire::FeatureScalar> {
    PartFeatureKind::from_definition(def)
        .map(|k| (spec_for(k).scalars)(def, doc.parameters()))
        .unwrap_or_default()
}

pub(super) fn build_feature_info(
    doc: &PartDocument,
    evaluated: &EvaluatedPart,
    id: FeatureId,
    name: &str,
    def: &PartFeatureDefinition,
) -> Result<FeatureInfo, DomainError> {
    Ok(FeatureInfo {
        id: id.0,
        name: name.into(),
        kind: def.kind().into(),
        suppressed: doc.feature_suppressed(id)?,
        health: evaluated.feature_health_summary(id),
    })
}

fn feature_index(doc: &PartDocument, id: FeatureId) -> Result<usize, DomainError> {
    doc.features()
        .features()
        .iter()
        .position(|f| f.id() == id)
        .ok_or_else(|| wire_err(METHOD_FEATURES_GET, "existing feature id"))
}

fn decode_json<T: DeserializeOwned>(subject: &str, raw: &str) -> Result<T, DomainError> {
    serde_json::from_str(raw).map_err(|e| wire_err(subject, e))
}

fn encode_json<T: Serialize>(value: &T) -> Result<String, DomainError> {
    serde_json::to_string(value).map_err(|e| wire_err("wire encode", e))
}
