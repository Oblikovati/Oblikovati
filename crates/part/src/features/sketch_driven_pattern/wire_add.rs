// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of a Sketch Driven Pattern.
use super::points::pattern_points;
use crate::{
    feature::sketch_driven_pattern::{
        SketchDrivenPatternBasePoint, SketchDrivenPatternComputeMethod,
        SketchDrivenPatternDefinition, SketchDrivenPatternOrientation, SketchDrivenPatternRecipe,
    },
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, NO_ARGS},
        feature_args::{require_unused, source_features, vector_arg},
        spec::prelude::*,
    },
};

pub(crate) const ARGS: ArgTable = ArgTable {
    integer: &["sketchIndex"],
    text: &["baseVertexRef", "referenceFaceRef", "computeMethod"],
    list: &["sourceFeatures", "points", "pointEntities", "basePoint"],
    ..NO_ARGS
};

fn build_pattern_recipe(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<SketchDrivenPatternRecipe, DomainError> {
    let sources = source_features(doc, v)?;
    let part = eval.evaluate(doc)?;
    let (point_sketch, points) = pattern_points(doc, &part, v)?;
    let (orientation, reference_face) = orientation(v)?;
    Ok(SketchDrivenPatternRecipe {
        sources,
        point_sketch,
        points,
        orientation,
        reference_face,
        base_point: base_point(v)?,
        target_body: None,
        compute_method: compute_method(v)?,
    })
}

/// Copy an emboss or extrusions to each sketch point. The copies keep the direction of the source.
pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> AddedFeature {
    let recipe = build_pattern_recipe(doc, eval, v)?;
    let pattern = SketchDrivenPatternDefinition::new(recipe)
        .map_err(|cause| wire_err("patternSketchDriven", cause))?;
    let def = PartFeatureDefinition::SketchDrivenPattern(Box::new(pattern));
    Ok((json_name(v, "Sketch Driven Pattern"), def))
}

fn compute_method(v: &Value) -> Result<SketchDrivenPatternComputeMethod, DomainError> {
    match v["computeMethod"].as_str().unwrap_or("").trim() {
        "" | "identical" | "Identical" => Ok(SketchDrivenPatternComputeMethod::Identical),
        "optimized" | "Optimized" => Ok(SketchDrivenPatternComputeMethod::Optimized),
        "adjust" | "Adjust" => Ok(SketchDrivenPatternComputeMethod::Adjust),
        other => Err(wire_err(
            format!("computeMethod {other:?}"),
            "optimized, identical, or adjust",
        )),
    }
}

type Orientation = (SketchDrivenPatternOrientation, Option<Vec<u8>>);

/// The copies follow the reference face, or they all have the direction of the source.
fn orientation(v: &Value) -> Result<Orientation, DomainError> {
    let Some(key) = v["referenceFaceRef"].as_str() else {
        return Ok((SketchDrivenPatternOrientation::Identical, None));
    };
    let face = decode_wire_ref(key, "referenceFaceRef")?;
    Ok((SketchDrivenPatternOrientation::ReferenceFace, Some(face)))
}

/// The point of the source that goes to each sketch point. Without it, the kernel uses the center.
fn base_point(v: &Value) -> Result<Option<SketchDrivenPatternBasePoint>, DomainError> {
    if let Some(key) = v["baseVertexRef"].as_str() {
        require_unused(v, &["basePoint"], "patternSketchDriven with baseVertexRef:")?;
        let key = decode_wire_ref(key, "baseVertexRef")?;
        return Ok(Some(SketchDrivenPatternBasePoint::Vertex(key)));
    }
    let at = serde_json::from_value(v["basePoint"].clone())
        .map_err(|_| wire_err(format!("basePoint {}", v["basePoint"]), "three numbers"))?;
    let at = vector_arg(at, "basePoint")?;
    Ok(at.map(SketchDrivenPatternBasePoint::Coordinates))
}
