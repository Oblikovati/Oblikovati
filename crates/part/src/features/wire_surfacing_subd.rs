// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for canonical F10 Freeform primitives (`freeformBox`, `freeformPlane`,
//! `freeformQuadBall`) and explicit `convertToBaseFeature` deserializing
//! `oblikovati_api::wire::featureargs::{FreeformBox, FreeformPlane, FreeformQuadBall, ConvertToBaseFeature}`
//! (#4257, #4261).

use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    eval_source::PartEvalSnapshot,
    feature::{
        FeatureId,
        freeform::{
            DEFAULT_BOX_FACES, DEFAULT_BOX_HEIGHT_CM, DEFAULT_BOX_LENGTH_CM, DEFAULT_BOX_WIDTH_CM,
            DEFAULT_PLANE_FACES, DEFAULT_PLANE_LENGTH_CM, DEFAULT_PLANE_WIDTH_CM,
            DEFAULT_QUADBALL_FACES, DEFAULT_QUADBALL_RADIUS_CM, FreeformBoxSpec,
            FreeformDefinition, FreeformPlaneSpec, FreeformQuadballSpec,
        },
        non_parametric_base::{
            BrepBodyModel, NonParametricBaseDefinition, NonParametricBaseOutputType,
        },
        part::PartFeatureDefinition,
        surfacing_feature::{SurfacingOperation, freeform_to_subd_cage},
        work_plane::{WorkPlaneOrigin, WorkPlaneReference},
    },
    features::{
        datum_refs::plane_link,
        wire_helpers::{json_name, wire_err},
        wire_surfacing_refs::{eval_length_expr_or, live_sources, resolve_canonical_surface},
    },
    kernel::{NamedSolid, body_queries::hex_key},
};
use oblikovati_api::wire::featureargs::{
    ConvertToBaseFeature, FreeformBox, FreeformPlane, FreeformQuadBall,
    KIND_CONVERT_TO_BASE_FEATURE, KIND_FREEFORM_BOX, KIND_FREEFORM_PLANE, KIND_FREEFORM_QUAD_BALL,
};
use oblikovati_foundation::DomainError;
use serde_json::Value;

fn optional_plane(p: &Value) -> Result<WorkPlaneReference, DomainError> {
    match p.get("plane").and_then(Value::as_str) {
        Some(link) => plane_link(link),
        None => Ok(WorkPlaneReference::Origin(WorkPlaneOrigin::XY)),
    }
}

fn optional_flag(p: &Value, key: &str) -> bool {
    p.get(key).and_then(Value::as_bool).unwrap_or(false)
}

/// Parse `features.add` for canonical `freeformBox`.
pub(crate) fn wire_add_freeform_box(
    doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: FreeformBox =
        serde_json::from_value(p.clone()).map_err(|e| wire_err(KIND_FREEFORM_BOX, e))?;
    let spec = build_freeform_box_spec(doc, &args, p)?;
    let def =
        FreeformDefinition::from_box(spec, true).map_err(|e| wire_err(KIND_FREEFORM_BOX, e))?;
    Ok((
        json_name(p, "Form"),
        PartFeatureDefinition::Freeform(Box::new(def)),
    ))
}

fn apply_box_symmetry(spec: &mut FreeformBoxSpec, p: &Value) {
    spec.symmetry_length = optional_flag(p, "symLength");
    spec.symmetry_width = optional_flag(p, "symWidth");
    spec.symmetry_height = optional_flag(p, "symHeight");
}

fn eval_box_dims(doc: &PartDocument, a: &FreeformBox) -> Result<[f64; 3], DomainError> {
    let x = eval_length_expr_or(doc, &a.size_x, DEFAULT_BOX_LENGTH_CM, "freeformBox.sizeX")?;
    let y = eval_length_expr_or(doc, &a.size_y, DEFAULT_BOX_WIDTH_CM, "freeformBox.sizeY")?;
    let z = eval_length_expr_or(doc, &a.size_z, DEFAULT_BOX_HEIGHT_CM, "freeformBox.sizeZ")?;
    Ok([x, y, z])
}

fn build_freeform_box_spec(
    doc: &PartDocument,
    a: &FreeformBox,
    p: &Value,
) -> Result<FreeformBoxSpec, DomainError> {
    let f = parse_freeform_level(a.level, DEFAULT_BOX_FACES, "freeformBox.level")?;
    let [length_cm, width_cm, height_cm] = eval_box_dims(doc, a)?;
    let mut spec = FreeformBoxSpec {
        plane: optional_plane(p)?,
        length_cm,
        width_cm,
        height_cm,
        length_faces: f,
        width_faces: f,
        height_faces: f,
        ..FreeformBoxSpec::default()
    };
    apply_box_symmetry(&mut spec, p);
    Ok(spec)
}

/// Parse `features.add` for canonical `freeformPlane`.
pub(crate) fn wire_add_freeform_plane(
    doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: FreeformPlane =
        serde_json::from_value(p.clone()).map_err(|e| wire_err(KIND_FREEFORM_PLANE, e))?;
    let spec = build_freeform_plane_spec(doc, &args, p)?;
    let def =
        FreeformDefinition::from_plane(spec, true).map_err(|e| wire_err(KIND_FREEFORM_PLANE, e))?;
    Ok((
        json_name(p, "Form"),
        PartFeatureDefinition::Freeform(Box::new(def)),
    ))
}

fn build_freeform_plane_spec(
    doc: &PartDocument,
    a: &FreeformPlane,
    p: &Value,
) -> Result<FreeformPlaneSpec, DomainError> {
    let f = parse_freeform_level(a.level, DEFAULT_PLANE_FACES, "freeformPlane.level")?;
    let (dx, dy) = (DEFAULT_PLANE_LENGTH_CM, DEFAULT_PLANE_WIDTH_CM);
    let length_cm = eval_length_expr_or(doc, &a.size_x, dx, "freeformPlane.sizeX")?;
    let width_cm = eval_length_expr_or(doc, &a.size_y, dy, "freeformPlane.sizeY")?;
    Ok(FreeformPlaneSpec {
        plane: optional_plane(p)?,
        length_cm,
        width_cm,
        length_faces: f,
        width_faces: f,
        symmetry_length: optional_flag(p, "symLength"),
        symmetry_width: optional_flag(p, "symWidth"),
        ..FreeformPlaneSpec::default()
    })
}

/// Parse `features.add` for canonical `freeformQuadBall`.
pub(crate) fn wire_add_freeform_quad_ball(
    doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: FreeformQuadBall =
        serde_json::from_value(p.clone()).map_err(|e| wire_err(KIND_FREEFORM_QUAD_BALL, e))?;
    let spec = build_freeform_quad_ball_spec(doc, &args, p)?;
    let def = FreeformDefinition::from_quadball(spec, true)
        .map_err(|e| wire_err(KIND_FREEFORM_QUAD_BALL, e))?;
    Ok((
        json_name(p, "FreeformQuadBall"),
        PartFeatureDefinition::Freeform(Box::new(def)),
    ))
}

fn eval_quadball_radius(doc: &PartDocument, raw: &str) -> Result<f64, DomainError> {
    eval_length_expr_or(
        doc,
        raw,
        DEFAULT_QUADBALL_RADIUS_CM,
        "freeformQuadBall.radius",
    )
}

fn build_freeform_quad_ball_spec(
    doc: &PartDocument,
    a: &FreeformQuadBall,
    p: &Value,
) -> Result<FreeformQuadballSpec, DomainError> {
    let faces = parse_freeform_level(a.level, DEFAULT_QUADBALL_FACES, "freeformQuadBall.level")?;
    Ok(FreeformQuadballSpec {
        plane: optional_plane(p)?,
        radius_cm: eval_quadball_radius(doc, &a.radius)?,
        faces,
        symmetry_x: optional_flag(p, "symX"),
        symmetry_y: optional_flag(p, "symY"),
        symmetry_z: optional_flag(p, "symZ"),
        ..FreeformQuadballSpec::default()
    })
}

fn parse_freeform_level(raw: i64, default_faces: u32, label: &str) -> Result<u32, DomainError> {
    if !(0..=4).contains(&raw) {
        return Err(wire_err(label, format!("0..=4, got {raw}")));
    }
    Ok(if raw == 0 { default_faces } else { raw as u32 })
}

/// Parse `features.add` for canonical `convertToBaseFeature`.
pub(crate) fn wire_add_convert_to_base_feature(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: ConvertToBaseFeature =
        serde_json::from_value(p.clone()).map_err(|e| wire_err(KIND_CONVERT_TO_BASE_FEATURE, e))?;
    let (fid, is_solid) = resolve_convert_target_feature(doc, eval, &args)?;
    let model = bake_feature_body_model(doc, eval, fid)?;
    let def = base_definition(model, is_solid)?;
    Ok((
        "Base".to_owned(),
        PartFeatureDefinition::NonParametricBase(Box::new(def)),
    ))
}

fn base_definition(
    model: BrepBodyModel,
    is_solid: bool,
) -> Result<NonParametricBaseDefinition, DomainError> {
    let output = NonParametricBaseOutputType::default_for_solid(is_solid && model.solid);
    NonParametricBaseDefinition::new(model, output)
        .map_err(|e| wire_err(KIND_CONVERT_TO_BASE_FEATURE, e))
}

/// The present body of the feature `id` as a definition without inputs. A curve has no faces, thus
/// its output is a wire.
///
/// # Example
/// `let base = baked_feature(doc, eval, FeatureId(7))?;`
pub(super) fn baked_feature(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    id: FeatureId,
) -> Result<NonParametricBaseDefinition, DomainError> {
    let model = bake_feature_body_model(doc, eval, id)?;
    if model.faces.is_empty() {
        return NonParametricBaseDefinition::new(model, NonParametricBaseOutputType::Composite)
            .map_err(|e| wire_err(KIND_CONVERT_TO_BASE_FEATURE, e));
    }
    base_definition(model, true)
}

fn resolve_convert_target_feature(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &ConvertToBaseFeature,
) -> Result<(FeatureId, bool), DomainError> {
    let evaluated = eval.evaluate(doc)?;
    let key = args.body_key.trim();
    if !key.is_empty() {
        return find_slot_by_key(&evaluated, key);
    }
    let idx = args
        .body_index
        .as_deref()
        .copied()
        .ok_or_else(|| wire_err(KIND_CONVERT_TO_BASE_FEATURE, "bodyKey or bodyIndex"))?;
    find_slot_by_index(&evaluated, idx)
}

fn find_slot_by_key(
    evaluated: &EvaluatedPart,
    key: &str,
) -> Result<(FeatureId, bool), DomainError> {
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    for ((fid, _), solid) in evaluated.evaluation().ordered_body_slots() {
        if solid
            .body_reference_key(scope, guid)
            .is_ok_and(|raw| hex_key(raw).eq_ignore_ascii_case(key))
        {
            return Ok((fid, solid_is_closed(evaluated, solid)));
        }
    }
    Err(wire_err(
        "convertToBaseFeature.bodyKey",
        format!("existing bodyKey {key:?}"),
    ))
}

fn find_slot_by_index(
    evaluated: &EvaluatedPart,
    idx: i64,
) -> Result<(FeatureId, bool), DomainError> {
    let err = |msg: String| wire_err("convertToBaseFeature.bodyIndex", msg);
    let slot_idx =
        usize::try_from(idx).map_err(|_| err(format!("non-negative index, got {idx}")))?;
    let ((fid, _), solid) = evaluated
        .evaluation()
        .ordered_body_slots()
        .nth(slot_idx)
        .ok_or_else(|| err(format!("existing bodyIndex {idx}")))?;
    Ok((fid, solid_is_closed(evaluated, solid)))
}

fn solid_is_closed(evaluated: &EvaluatedPart, solid: &NamedSolid) -> bool {
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    solid
        .body_reference_key(scope, guid)
        .ok()
        .and_then(|raw| solid.topology_summary(scope, guid, raw).ok())
        .is_some_and(|t| t.solid)
}

fn bake_feature_body_model(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    fid: FeatureId,
) -> Result<BrepBodyModel, DomainError> {
    let def = doc
        .features()
        .get(fid)
        .map_err(|e| wire_err(KIND_CONVERT_TO_BASE_FEATURE, e))?
        .definition()
        .clone();
    match &def {
        PartFeatureDefinition::Surfacing(s) => {
            bake_surfacing_model(&live_sources(doc, eval, s.references())?, fid, s)
        }
        PartFeatureDefinition::Freeform(ff) => bake_freeform_model(doc, ff),
        PartFeatureDefinition::NonParametricBase(npb) => Ok(npb.body_definition().clone()),
        _ => bake_general_body_model(doc, eval, fid),
    }
}

fn bake_surfacing_model(
    sources: &PartEvalSnapshot,
    fid: FeatureId,
    s: &crate::feature::surfacing_feature::SurfacingFeatureDefinition,
) -> Result<BrepBodyModel, DomainError> {
    let resolved = s
        .resolve_full_with_snapshot(sources, Some(fid))
        .unwrap_or_else(|_| s.resolve());
    resolved
        .operation
        .build_body_model_with_options(&resolved.eval_options())
        .map_err(|e| wire_err(KIND_CONVERT_TO_BASE_FEATURE, e))
}

fn bake_freeform_model(
    doc: &PartDocument,
    ff: &FreeformDefinition,
) -> Result<BrepBodyModel, DomainError> {
    let cage = freeform_to_subd_cage(&doc.to_eval_snapshot(), ff)
        .map_err(|e| wire_err(KIND_CONVERT_TO_BASE_FEATURE, e))?;
    let op = SurfacingOperation::SubdSurface {
        vertices: cage.vertices,
        faces: cage.faces,
        subdiv_levels: 1,
        edge_creases: Vec::new(),
        vertex_creases: Default::default(),
    };
    op.build_body_model()
        .map_err(|e| wire_err(KIND_CONVERT_TO_BASE_FEATURE, e))
}

fn bake_general_body_model(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    fid: FeatureId,
) -> Result<BrepBodyModel, DomainError> {
    if let Some(model) = export_evaluated_body_model(doc, eval, fid)? {
        return Ok(model);
    }
    let resolved =
        resolve_canonical_surface(doc, eval, fid.0, "", "", KIND_CONVERT_TO_BASE_FEATURE)?;
    Ok(resolved
        .body
        .unwrap_or_else(|| resolved.patch.to_brep_body_model()))
}

fn export_evaluated_body_model(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    fid: FeatureId,
) -> Result<Option<BrepBodyModel>, DomainError> {
    let evaluated = eval.evaluate(doc)?;
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    let Some((_, solid)) = evaluated
        .evaluation()
        .ordered_body_slots()
        .find(|((slot_fid, _), _)| *slot_fid == fid)
    else {
        return Ok(None);
    };
    Ok(solid.body_to_definition(scope, guid, false).ok())
}
