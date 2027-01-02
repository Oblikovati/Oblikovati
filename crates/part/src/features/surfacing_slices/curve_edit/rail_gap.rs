// SPDX-License-Identifier: GPL-2.0-only
//! How far the end of a transformed curve is from its second rail (#4405). A movement alone puts only
//! the start on a rail, and the user must know that.
use crate::{
    document::PartDocument,
    eval::EvaluatedPart,
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        surfacing_feature::{
            CurveEditRecipe, CurveReshape, SurfacingOperation, resolve_curve_ref_before,
        },
    },
    features::wire_surfacing_refs::live_snapshot,
    surfacing::{NurbsCurve3D, align_rebuild::closest_param_on_curve_norm},
    tolerances::CONFUSION_TOL,
    vec3,
};
use oblikovati_foundation::{Dimension, Quantity};

/// The message for a curve whose end is not on its second rail.
///
/// # Example
/// `let lines = rail_lines(doc, &evaluated, id); // "Gap at the second rail: 20 mm"`
pub(crate) fn rail_lines(
    doc: &PartDocument,
    evaluated: &EvaluatedPart,
    id: FeatureId,
) -> Vec<String> {
    let gap = rail_gap(doc, evaluated, id).filter(|gap| *gap > CONFUSION_TOL);
    let shown = gap.and_then(|gap| {
        let gap = Quantity::new(gap, Dimension::Length);
        doc.parameters().units().format_precise(gap).ok()
    });
    let line = shown.map(|gap| format!("Gap at the second rail: {gap}"));
    line.into_iter().collect()
}

/// The distance in cm. `None` for a feature without rails.
fn rail_gap(doc: &PartDocument, evaluated: &EvaluatedPart, id: FeatureId) -> Option<f64> {
    let feature = doc.features().get(id).ok()?;
    let PartFeatureDefinition::Surfacing(surface) = feature.definition() else {
        return None;
    };
    let CurveEditRecipe::Reshape {
        reshape: CurveReshape::ToRails { .. },
    } = surface.curve_edit_recipe()?
    else {
        return None;
    };
    let references = &surface.input_refs().sketch_curve_refs;
    let snapshot = live_snapshot(doc, evaluated, references);
    let rail = resolve_curve_ref_before(&snapshot, references.get(2)?, Some(id)).ok()?;
    match surface.resolve_with_snapshot(&snapshot, Some(id)).ok()? {
        SurfacingOperation::Curve3D { curve, .. } => Some(distance_from_end(&curve, &rail)),
        _ => None,
    }
}

fn distance_from_end(curve: &NurbsCurve3D, rail: &NurbsCurve3D) -> f64 {
    let end = curve.eval(curve.domain().1);
    let (first, last) = rail.domain();
    let nearest = first + closest_param_on_curve_norm(rail, end) * (last - first);
    vec3::dist(end, rail.eval(nearest))
}

#[cfg(test)]
#[path = "rail_gap_tests.rs"]
mod tests;
