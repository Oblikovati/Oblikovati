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
    METHOD_FEATURES_ADD, METHOD_FEATURES_EDIT, METHOD_FEATURES_GET, METHOD_WORK_AXES_CREATE,
    METHOD_WORK_AXES_LIST, METHOD_WORK_PLANES_CREATE, METHOD_WORK_PLANES_FLIP_NORMAL,
    METHOD_WORK_PLANES_LIST, METHOD_WORK_PLANES_REDEFINE, METHOD_WORK_POINTS_CREATE,
    METHOD_WORK_POINTS_LIST, featureargs,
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
    if method == METHOD_WORK_PLANES_CREATE {
        let req = decode_json(method, json)?;
        return encode_json(&work_plane::wire::create(doc, eval, &req)?);
    }
    if method == METHOD_WORK_PLANES_REDEFINE {
        let req = decode_json(method, json)?;
        return encode_json(&work_plane::wire::redefine(doc, eval, &req)?);
    }
    if method == METHOD_WORK_PLANES_FLIP_NORMAL {
        let req = decode_json(method, json)?;
        return encode_json(&work_plane::wire::flip_normal(doc, eval, &req)?);
    }
    let evaluated = eval.evaluate(doc)?;
    encode_json(&work_plane::wire::list(doc, &evaluated)?)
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
    let is_wrapped_prism = is_wrapped_cylinder_prism(doc, &def);
    let kind = def.kind().to_owned();
    let id = doc.append_feature(&name, def)?;
    let evaluated = eval.evaluate(doc)?;
    let health = evaluated.feature_health_summary(id);
    if is_wrapped_prism && !health.is_empty() {
        let _ = doc.delete_feature(id);
        return Err(wire_err("wrapped cylinder extrude", health));
    }
    encode_json(&FeatureInfo {
        id: id.0,
        name,
        kind,
        suppressed: false,
        health,
    })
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
    match kind {
        featureargs::KIND_FILLET => fillet::wire_add(doc, eval, p),
        featureargs::KIND_CHAMFER => chamfer::wire_add(doc, eval, p),
        featureargs::KIND_DRAFT => draft::wire_add(doc, eval, p),
        featureargs::KIND_HOLE => hole::wire_add(doc, eval, p),
        featureargs::KIND_SHELL => shell::wire_add(doc, eval, p),
        featureargs::KIND_THICKEN => thicken_offset::wire_add(doc, eval, p),
        featureargs::KIND_COMBINE => combine::wire_add(doc, eval, p),
        featureargs::KIND_SPLIT => split::wire_add(doc, eval, p, false),
        featureargs::KIND_SPLIT_SOLID => split::wire_add(doc, eval, p, true),
        featureargs::KIND_DIRECT_EDIT => direct_edit::wire_add(doc, eval, p),
        featureargs::KIND_DELETE_FACE => delete_face::wire_add(doc, eval, p),
        featureargs::KIND_REPLACE_FACE => replace_face::wire_add(doc, eval, p),
        featureargs::KIND_SCULPT => sculpt::wire_add(doc, eval, p),
        featureargs::KIND_MOVE_BODY => move_body::wire_add(doc, eval, p),
        featureargs::KIND_MIRROR => mirror::wire_add(doc, eval, p),
        featureargs::KIND_NON_PARAMETRIC_BASE_FEATURE => {
            crate::features::wire_ext::wire_add_non_parametric(doc, eval, p)
        }
        featureargs::KIND_STITCH => crate::features::wire_ext::wire_add_stitch(doc, eval, p),
        _ => route_add_surfacing_kind(doc, eval, kind, p),
    }
}

const PRIMARY_SURFACING_KINDS: &[&str] = &[
    "rail",
    "square",
    "surfaceRevolve",
    "surfacePrimitive",
    "setPlanar",
    featureargs::KIND_SURFACE_OFFSET,
];
const ALIGN_SURFACING_KINDS: &[&str] = &[
    featureargs::KIND_ALIGN_SURFACE,
    featureargs::KIND_REBUILD_SURFACE,
    featureargs::KIND_FAIR_SURFACE,
    "reverseCurve",
    "rebuildCurve",
    "fairCurve",
    "planarizeCurve",
];
const CURVE_SURFACING_KINDS: &[&str] = &[
    "curve3d",
    featureargs::KIND_CV_CURVE,
    featureargs::KIND_EDIT_POINT_CURVE,
    "sectionCurve",
    "keypointCurve",
    featureargs::KIND_BLEND_CURVE,
];
const MESH_SURFACING_KINDS: &[&str] = &[
    "meshSurface",
    "nurbsToMesh",
    "meshSmooth",
    "meshReduce",
    "meshHoleFill",
    "meshOffset",
    "fitNurbsFromMesh",
];
const DEFORM_SURFACING_KINDS: &[&str] = &[
    featureargs::KIND_DEFORM,
    "deformSurface",
    "latticeFfd",
    "bendDeform",
    "twistDeform",
    "taperDeform",
    "stretchDeform",
];

fn route_add_surfacing_kind(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    kind: &str,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    if let Some(res) = try_route_surfacing_core(doc, eval, kind, p) {
        return res;
    }
    if ALIGN_SURFACING_KINDS.contains(&kind) {
        return crate::features::wire_surfacing_align::wire_add_surfacing_align(doc, eval, kind, p);
    }
    if CURVE_SURFACING_KINDS.contains(&kind) {
        return crate::features::wire_surfacing_curves::wire_add_surfacing_curve(
            doc, eval, kind, p,
        );
    }
    route_add_surfacing_advanced_kind(doc, eval, kind, p)
}

fn try_route_surfacing_core(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    kind: &str,
    p: &Value,
) -> Option<Result<(String, PartFeatureDefinition), DomainError>> {
    Some(match kind {
        "skin" | featureargs::KIND_CV_SCULPT => {
            crate::features::wire_surfacing::wire_add_surfacing(doc, eval, kind, p)
        }
        k if PRIMARY_SURFACING_KINDS.contains(&k) => {
            crate::features::wire_surfacing_primary::wire_add_surfacing_primary(doc, eval, kind, p)
        }
        featureargs::KIND_SURFACE_FILLET | "freeformBlend" | "flange" => {
            crate::features::wire_surfacing_fillets::wire_add_surfacing_fillet(doc, eval, kind, p)
        }
        "trimSurface" | "untrimSurface" | "extendSurface" => {
            crate::features::wire_surfacing_trim::wire_add_surfacing_trim(doc, eval, kind, p)
        }
        _ => return None,
    })
}

fn route_add_surfacing_advanced_kind(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    kind: &str,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    match kind {
        "subdSurface" | "surfaceFromSubdiv" | "convertFreeformToNurbs" => {
            crate::features::wire_surfacing_subd::wire_add_surfacing_subd(doc, eval, kind, p)
        }
        k if MESH_SURFACING_KINDS.contains(&k) => {
            crate::features::wire_surfacing_mesh::wire_add_surfacing_mesh(doc, eval, kind, p)
        }
        k if DEFORM_SURFACING_KINDS.contains(&k) => {
            crate::features::wire_surfacing_deform::wire_add_surfacing_deform(doc, eval, kind, p)
        }
        other => Err(wire_err(
            "add feature kind",
            format!("supported kind, got {other:?}"),
        )),
    }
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

fn build_feature_info(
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
