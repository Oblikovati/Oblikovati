// SPDX-License-Identifier: GPL-2.0-only
//! Typed wire feature-add and delete-body builders for all 13 solid, modify, body, and pattern
//! features (including `KIND_LOFT`).

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        FeatureId,
        circular_pattern::{
            CircularPatternDefinition, CircularPatternRecipe, CircularPatternSpacing,
        },
        hole::{HoleDefinition, HoleExtent, HoleOptions, HolePosition, HoleRecipe},
        move_body::{MoveBodyDefinition, MoveBodyOperation},
        part::{DeleteBodyDefinition, PartFeatureDefinition},
        sketch_loft::{
            SketchLoftDefinition, SketchLoftOutput, SketchLoftRecipe, SketchLoftSection,
        },
        sketch_prism::{SketchDirectedCurve, SketchPrismSelection},
        sketch_revolve::SketchRevolveDefinition,
        sketch_sweep::{SketchSweepDefinition, SketchSweepOrientation, SketchSweepRecipe},
        work_geometry::{DatumAngle, DatumLength},
    },
    kernel::{PrismResolution, PrismResolutionPolicy},
    sketch::SketchEntityId,
};
use base64::{Engine, engine::general_purpose::STANDARD};
use oblikovati_api::wire::{AddFeatureArgs, featureargs};
use oblikovati_foundation::DomainError;
use oblikovati_sketch::DocumentSketchId;
use serde_json::Value;
use std::collections::BTreeSet;

/// Build a [`PartFeatureDefinition`] from a typed [`AddFeatureArgs`] wire request.
pub(crate) fn build_add_definition(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &AddFeatureArgs,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let payload = args.args.0.as_ref().unwrap_or(&Value::Null);
    match args.kind.as_str() {
        featureargs::KIND_EXTRUDE => build_extrude(doc, payload),
        featureargs::KIND_REVOLVE => build_revolve(doc, payload),
        featureargs::KIND_SWEEP => build_sweep(doc, payload),
        featureargs::KIND_LOFT => build_loft(payload),
        featureargs::KIND_FILLET => build_fillet(doc, eval, payload),
        featureargs::KIND_CHAMFER => build_chamfer(doc, eval, payload),
        featureargs::KIND_HOLE => build_hole(doc, eval, payload),
        featureargs::KIND_SHELL => build_shell(doc, eval, payload),
        featureargs::KIND_MOVE_BODY => build_move_body(doc, eval, payload),
        featureargs::KIND_PATTERN_RECTANGULAR => build_rect_pattern(doc, payload),
        featureargs::KIND_PATTERN_CIRCULAR => build_circ_pattern(doc, payload),
        featureargs::KIND_MIRROR => build_mirror(doc, eval, payload),
        other => Err(wire_err(
            "add feature kind",
            format!("supported kind, got {other:?}"),
        )),
    }
}

/// Build a [`DeleteBodyDefinition`] for `METHOD_BODY_DELETE`.
pub(crate) fn build_delete_body(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    body_index: i64,
) -> Result<PartFeatureDefinition, DomainError> {
    let evaluated = eval.evaluate(doc)?;
    let slots = evaluated.live_body_slots();
    let idx = usize::try_from(body_index)
        .map_err(|_| wire_err("delete body index", "non-negative body index"))?;
    let slot = slots
        .get(idx)
        .ok_or_else(|| wire_err("delete body index", "live body index"))?;
    let key = evaluated.body_reference_key(slot.0)?;
    let def = DeleteBodyDefinition::new(key).map_err(|e| wire_err("delete body", e))?;
    Ok(PartFeatureDefinition::DeleteBody(def))
}

fn build_extrude(
    doc: &PartDocument,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let (sk, sel) = resolve_profile(doc, v)?;
    let dist = json_f64(v, "distance").unwrap_or(1.0);
    let taper = json_f64(v, "taperDeg").unwrap_or(0.0).to_radians();
    let def = PartFeatureDefinition::extrude_new_body(sk, sel, dist, taper)?;
    Ok((json_name(v, "Extrusion"), def))
}

fn build_revolve(
    doc: &PartDocument,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let (sk, sel) = resolve_profile(doc, v)?;
    let deg = json_f64(v, "angleDeg").unwrap_or(360.0);
    let angle = DatumAngle::constant(deg.to_radians()).map_err(|e| wire_err("revolve angle", e))?;
    let mut def =
        SketchRevolveDefinition::new(sk, sel, angle).map_err(|e| wire_err("revolve", e))?;
    if let Some(axis) = json_u64(v, "axisEntity") {
        def = def
            .with_axis(SketchEntityId(axis))
            .map_err(|e| wire_err("revolve axis", e))?;
    }
    if json_bool(v, "surface") {
        def = def.with_surface_output(true);
    }
    Ok((
        json_name(v, "Revolution"),
        PartFeatureDefinition::SketchRevolve(Box::new(def)),
    ))
}

fn build_sweep(
    doc: &PartDocument,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let (profile_sketch, profile) = resolve_profile(doc, v)?;
    let path_sketch =
        DocumentSketchId(json_u64(v, "pathSketch").ok_or_else(|| wire_err("sweep", "pathSketch"))?);
    let path_entity =
        SketchEntityId(json_u64(v, "pathEntity").ok_or_else(|| wire_err("sweep", "pathEntity"))?);
    let twist = json_f64(v, "twistDeg")
        .map(|d| DatumAngle::constant(d.to_radians()))
        .transpose()
        .map_err(|e| wire_err("sweep twist", e))?;
    let recipe = SketchSweepRecipe {
        version: if twist.is_some() { 4 } else { 1 },
        profile_sketch,
        profile,
        path_sketch,
        path: vec![SketchDirectedCurve {
            curve: path_entity,
            reversed: false,
        }],
        taper: None,
        twist,
        orientation: SketchSweepOrientation::FollowPath,
        join_target: None,
        boolean_target: None,
        surface: json_bool(v, "surface"),
    };
    let def = SketchSweepDefinition::from_recipe(recipe).map_err(|e| wire_err("sweep", e))?;
    Ok((
        json_name(v, "Sweep"),
        PartFeatureDefinition::SketchSweep(Box::new(def)),
    ))
}

fn build_loft(v: &Value) -> Result<(String, PartFeatureDefinition), DomainError> {
    let s1 = SketchLoftSection {
        sketch: DocumentSketchId(
            json_u64(v, "sketch1").ok_or_else(|| wire_err("loft", "sketch1"))?,
        ),
        circle: SketchEntityId(json_u64(v, "circle1").ok_or_else(|| wire_err("loft", "circle1"))?),
    };
    let s2 = SketchLoftSection {
        sketch: DocumentSketchId(
            json_u64(v, "sketch2").ok_or_else(|| wire_err("loft", "sketch2"))?,
        ),
        circle: SketchEntityId(json_u64(v, "circle2").ok_or_else(|| wire_err("loft", "circle2"))?),
    };
    let output = if json_bool(v, "surface") {
        SketchLoftOutput::Surface
    } else {
        SketchLoftOutput::Solid
    };
    let recipe = SketchLoftRecipe {
        sections: [s1, s2],
        output,
        center_line: None,
        placed: None,
        takeoff: None,
    };
    let def = SketchLoftDefinition::from_recipe(recipe).map_err(|e| wire_err("loft", e))?;
    Ok((
        json_name(v, "Loft"),
        PartFeatureDefinition::SketchLoft(Box::new(def)),
    ))
}

fn build_fillet(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let (body, edges) = resolve_body_and_edges(doc, eval, v)?;
    let radius = json_f64(v, "radius").unwrap_or(0.2);
    let def = PartFeatureDefinition::fillet_constant(body, edges, radius)?;
    Ok((json_name(v, "Fillet"), def))
}

fn build_chamfer(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let (body, edges) = resolve_body_and_edges(doc, eval, v)?;
    let distance = json_f64(v, "distance").unwrap_or(0.2);
    let def = PartFeatureDefinition::chamfer_constant(body, edges, distance)?;
    Ok((json_name(v, "Chamfer"), def))
}

fn build_hole(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let (body, face) = resolve_body_and_face(doc, eval, v)?;
    let diameter = DatumLength::Constant(json_f64(v, "diameter").unwrap_or(0.6));
    let extent = match json_f64(v, "depth") {
        Some(d) => HoleExtent::Distance(DatumLength::Constant(d)),
        None => HoleExtent::ThroughAll,
    };
    let recipe = HoleRecipe {
        version: 1,
        body,
        face,
        position: HolePosition::FaceCentroid,
        diameter,
        extent,
        options: HoleOptions::default(),
    };
    let def = HoleDefinition::from_recipe(recipe).map_err(|e| wire_err("hole", e))?;
    Ok((
        json_name(v, "Hole"),
        PartFeatureDefinition::Hole(Box::new(def)),
    ))
}

fn build_shell(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let (body, face) = resolve_body_and_face(doc, eval, v)?;
    let thickness = json_f64(v, "thickness").unwrap_or(0.2);
    let def = PartFeatureDefinition::shell_open_faces(body, vec![face], thickness)?;
    Ok((json_name(v, "Shell"), def))
}

fn build_move_body(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let body = resolve_body_key(doc, eval, v)?;
    let dx = DatumLength::Constant(json_f64(v, "dx").unwrap_or(1.0));
    let dy = DatumLength::Constant(json_f64(v, "dy").unwrap_or(0.0));
    let dz = DatumLength::Constant(json_f64(v, "dz").unwrap_or(0.0));
    let def = MoveBodyDefinition::new(body, vec![MoveBodyOperation::Translation([dx, dy, dz])])
        .map_err(|e| wire_err("moveBody", e))?;
    Ok((
        json_name(v, "MoveBodies"),
        PartFeatureDefinition::MoveBody(Box::new(def)),
    ))
}

fn build_rect_pattern(
    doc: &PartDocument,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let source = FeatureId(resolve_source_feature_id(doc, v)?);
    let count = json_u64(v, "count").unwrap_or(2) as u32;
    let step = json_f64(v, "spacing").unwrap_or(1.5);
    let def = PartFeatureDefinition::rectangular_pattern_solid(source, count, [step, 0.0, 0.0])?;
    Ok((json_name(v, "RectangularPattern"), def))
}

fn build_circ_pattern(
    doc: &PartDocument,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let source = FeatureId(resolve_source_feature_id(doc, v)?);
    let count = json_u64(v, "count").unwrap_or(4) as u32;
    let deg = json_f64(v, "angleDeg").unwrap_or(360.0);
    let angle =
        DatumAngle::constant(deg.to_radians()).map_err(|e| wire_err("circular angle", e))?;
    let recipe = CircularPatternRecipe::v1(
        vec![source],
        count,
        angle,
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        false,
        CircularPatternSpacing::Sweep,
        BTreeSet::new(),
    );
    let def = CircularPatternDefinition::new(recipe).map_err(|e| wire_err("circularPattern", e))?;
    Ok((
        json_name(v, "CircularPattern"),
        PartFeatureDefinition::CircularPattern(Box::new(def)),
    ))
}

fn build_mirror(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let body = resolve_body_key(doc, eval, v)?;
    let offset = json_f64(v, "planeX").unwrap_or(6.0);
    let def = PartFeatureDefinition::mirror_new_solid(body, [offset, 0.0, 0.0], [1.0, 0.0, 0.0])?;
    Ok((json_name(v, "Mirror"), def))
}

fn resolve_profile(
    doc: &PartDocument,
    v: &Value,
) -> Result<(DocumentSketchId, SketchPrismSelection), DomainError> {
    let sk = DocumentSketchId(json_u64(v, "sketch").ok_or_else(|| wire_err("profile", "sketch"))?);
    let idx = json_u64(v, "profileIndex").unwrap_or(0) as usize;
    let regions = doc.discover_sketch_profiles(sk, default_policy())?;
    let region = regions
        .get(idx)
        .ok_or_else(|| wire_err("profile", "valid discovered sketch profile"))?;
    Ok((sk, region.selection()))
}

fn resolve_body_key(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<Vec<u8>, DomainError> {
    if let Some(raw) = v.get("bodyKey").and_then(Value::as_str) {
        return STANDARD.decode(raw).map_err(|e| wire_err("bodyKey", e));
    }
    let evaluated = eval.evaluate(doc)?;
    let fid = FeatureId(json_u64(v, "bodyFeature").unwrap_or_else(|| last_feature_id(doc)));
    evaluated.body_reference_key(fid)
}

fn resolve_body_and_edges(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<(Vec<u8>, Vec<Vec<u8>>), DomainError> {
    let body = resolve_body_key(doc, eval, v)?;
    let edges = decode_key_list(v, "edgeKeys")?;
    if !edges.is_empty() {
        return Ok((body, edges));
    }
    Err(wire_err(
        "edgeKeys",
        "at least one base64 edge reference key",
    ))
}

fn resolve_body_and_face(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<(Vec<u8>, Vec<u8>), DomainError> {
    let body = resolve_body_key(doc, eval, v)?;
    if let Some(raw) = v.get("faceKey").and_then(Value::as_str) {
        let face = STANDARD.decode(raw).map_err(|e| wire_err("faceKey", e))?;
        return Ok((body, face));
    }
    Err(wire_err("faceKey", "base64 face reference key"))
}

fn decode_key_list(v: &Value, field: &str) -> Result<Vec<Vec<u8>>, DomainError> {
    let Some(arr) = v.get(field).and_then(Value::as_array) else {
        return Ok(Vec::new());
    };
    arr.iter()
        .map(|item| {
            let s = item
                .as_str()
                .ok_or_else(|| wire_err(field, "base64 string"))?;
            STANDARD.decode(s).map_err(|e| wire_err(field, e))
        })
        .collect()
}

fn resolve_source_feature_id(doc: &PartDocument, v: &Value) -> Result<u64, DomainError> {
    if let Some(id) = json_u64(v, "sourceFeature") {
        return Ok(id);
    }
    let last = last_feature_id(doc);
    (last != 0)
        .then_some(last)
        .ok_or_else(|| wire_err("sourceFeature", "existing feature id"))
}

fn last_feature_id(doc: &PartDocument) -> u64 {
    doc.features().features().last().map_or(0, |f| f.id().0)
}

fn json_name(v: &Value, fallback: &str) -> String {
    v.get("name")
        .and_then(Value::as_str)
        .unwrap_or(fallback)
        .into()
}

fn json_f64(v: &Value, key: &str) -> Option<f64> {
    v.get(key).and_then(Value::as_f64).filter(|n| n.is_finite())
}

fn json_u64(v: &Value, key: &str) -> Option<u64> {
    v.get(key).and_then(Value::as_u64)
}

fn json_bool(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

fn default_policy() -> PrismResolutionPolicy {
    let reference = PrismResolution {
        version: 1,
        weld: crate::tolerances::COARSE_SOLVER_TOL,
        sew: crate::tolerances::COARSE_SOLVER_TOL,
        angular: crate::tolerances::GEOMETRIC_COINCIDENCE_TOL,
        display_chordal: 1.0e-2,
        display_angular: 0.25,
        maximum_tolerance: 1.0e-2,
    };
    PrismResolutionPolicy::ModelRelative {
        reference,
        reference_size: 10.0,
        minimum_size: 1.0e-2,
    }
}

pub(crate) fn wire_err(subject: impl Into<String>, detail: impl std::fmt::Display) -> DomainError {
    DomainError::Validation {
        subject: subject.into(),
        expected: detail.to_string(),
    }
}
