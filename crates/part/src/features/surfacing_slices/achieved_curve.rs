// SPDX-License-Identifier: GPL-2.0-only
//! How far a rebuild or a smoothing moved its curve, for the edit panel (#4405).
use super::achieved::current_operation;
use crate::{
    document::PartDocument,
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        surfacing_feature::{
            CurveEditRecipe, SurfacingCurveKind, SurfacingOperation, resolve_curve_ref_before,
        },
    },
    surfacing::{NurbsCurve3D, align_rebuild::closest_point_distance},
    vec3,
};
use oblikovati_foundation::{Dimension, Quantity};

/// Places in each span of the curve that has more spans.
const PLACES: usize = 8;
/// Each round after the first divides the step by four.
const ROUNDS: usize = 6;

/// Largest distance in cm from the source curve to the result. `None` for each other feature.
pub(super) fn moved_curve_distance(doc: &PartDocument, id: FeatureId) -> Option<f64> {
    let operation = current_operation(doc, None, (id, keeps_shape))?;
    let SurfacingOperation::Curve3D { curve, .. } = &operation else {
        return None;
    };
    let feature = doc.features().get(id).ok()?;
    let PartFeatureDefinition::Surfacing(surface) = feature.definition() else {
        return None;
    };
    let source = surface.input_refs().sketch_curve_refs.first()?;
    let source = resolve_curve_ref_before(&doc.to_eval_snapshot(), source, Some(id)).ok()?;
    Some(largest_curve_distance(&source, curve))
}

/// The text for a rebuilt curve that is farther from its source than its tolerance. The limit of the
/// spans can stop a rebuild before that, and the curve is built anyway (#4405).
///
/// # Example
/// `let fault = missed_tolerance(doc, id); // "Deviation 4.2 mm, more than the tolerance 0.01 mm"`
pub(crate) fn missed_tolerance(doc: &PartDocument, id: FeatureId) -> Option<String> {
    let tolerance = tolerance_of(doc, id)?;
    let distance = moved_curve_distance(doc, id).filter(|distance| *distance > tolerance)?;
    let units = doc.parameters().units();
    let shown = |length| units.format_precise(Quantity::new(length, Dimension::Length));
    let (distance, tolerance) = (shown(distance).ok()?, shown(tolerance).ok()?);
    Some(format!(
        "Deviation {distance}, more than the tolerance {tolerance}"
    ))
}

/// The tolerance in cm of a rebuilt curve. `None` for each other feature.
fn tolerance_of(doc: &PartDocument, id: FeatureId) -> Option<f64> {
    let feature = doc.features().get(id).ok()?;
    let PartFeatureDefinition::Surfacing(surface) = feature.definition() else {
        return None;
    };
    let CurveEditRecipe::Refit { refit } = surface.curve_edit_recipe()? else {
        return None;
    };
    refit.method.has_tolerance().then_some(refit.tolerance)
}

/// Only these edits must keep the shape of their source.
fn keeps_shape(operation: &SurfacingOperation) -> bool {
    use SurfacingCurveKind::{FairCurve, RebuildCurve};
    let SurfacingOperation::Curve3D { kind, .. } = operation else {
        return false;
    };
    matches!(kind, FairCurve | RebuildCurve)
}

/// Largest distance in cm from the source to the nearest places of the result. The largest one is
/// between two places, thus the search continues in smaller steps around the best place.
pub(super) fn largest_curve_distance(source: &NurbsCurve3D, result: &NurbsCurve3D) -> f64 {
    let points = source.control_points.len().max(result.control_points.len());
    let mut count = points * PLACES;
    let on_result = places(result, result.domain(), count);
    let (first, last) = source.domain();
    let (mut range, mut largest) = ((first, last), 0.0_f64);
    for _ in 0..ROUNDS {
        let step = (range.1 - range.0) / count as f64;
        let distances = places(source, range, count).into_iter();
        let distances = distances.map(|(at, place)| (at, distance_to(result, &on_result, place)));
        let Some((at, distance)) = distances.max_by(|a, b| a.1.total_cmp(&b.1)) else {
            break;
        };
        largest = largest.max(distance);
        range = ((at - step).max(first), (at + step).min(last));
        count = PLACES;
    }
    largest
}

/// The refinement finds only the nearest place around its start. A wave has more than one, thus
/// the start is the nearest of all places.
fn distance_to(curve: &NurbsCurve3D, places: &[(f64, [f64; 3])], from: [f64; 3]) -> f64 {
    let gap = |at: &[f64; 3]| vec3::dist(*at, from);
    let nearest = places.iter().min_by(|a, b| gap(&a.1).total_cmp(&gap(&b.1)));
    nearest.map_or(f64::INFINITY, |(start, _)| {
        closest_point_distance(curve, from, *start)
    })
}

/// Parameters in equal steps from `start` to `end`, and the places there.
fn places(curve: &NurbsCurve3D, (start, end): (f64, f64), count: usize) -> Vec<(f64, [f64; 3])> {
    let at = |step: usize| start + step as f64 / count as f64 * (end - start);
    let place = |step: usize| (at(step), curve.eval(at(step)));
    (0..=count).map(place).collect()
}
