// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of a Sketch Driven Pattern.
use super::points::pattern_points;
use crate::{
    feature::sketch_driven_pattern::{
        SketchDrivenPatternComputeMethod, SketchDrivenPatternDefinition,
        SketchDrivenPatternOrientation, SketchDrivenPatternRecipe,
    },
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, NO_ARGS},
        feature_args::source_features,
        spec::prelude::*,
    },
};

pub(crate) const ARGS: ArgTable = ArgTable {
    integer: &["sketchIndex"],
    list: &["sourceFeatures", "points", "pointEntities"],
    ..NO_ARGS
};

/// Copy an emboss or extrusions to each sketch point. The copies keep the direction of the source.
pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> AddedFeature {
    let sources = source_features(doc, v)?;
    let part = eval.evaluate(doc)?;
    let (point_sketch, points) = pattern_points(doc, &part, v)?;
    let recipe = SketchDrivenPatternRecipe {
        sources,
        point_sketch,
        points,
        orientation: SketchDrivenPatternOrientation::Identical,
        reference_face: None,
        base_point: None,
        target_body: None,
        compute_method: SketchDrivenPatternComputeMethod::default(),
    };
    let pattern = SketchDrivenPatternDefinition::new(recipe);
    let pattern = pattern.map_err(|cause| wire_err("patternSketchDriven", cause))?;
    let definition = PartFeatureDefinition::SketchDrivenPattern(Box::new(pattern));
    Ok((json_name(v, "SketchDrivenPattern"), definition))
}
