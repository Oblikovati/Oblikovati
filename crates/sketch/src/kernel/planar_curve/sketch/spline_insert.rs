// SPDX-License-Identifier: GPL-2.0-only
//! Where a new defining point of a spline goes when the user picks a position on the curve (#4430).
use super::{ResolvedSketchCurve, SketchCurveFailure, nearest_sketch_entity_candidate, spline};
use crate::kernel::planar_curve::{PlanarGeometry, PlanarPickOptionsV1, PlanarSplineDefinition};
use crate::kernel::planar_spline::evaluate_planar_spline;
use crate::sketch::{
    Sketch2D, SketchEntityId, SketchSpline2D, SketchSplineInsertion, SketchSplineKind,
};

/// A control-vertex spline has at most this degree; a smaller one has too few vertices for it.
const CONTROL_DEGREE: usize = 3;
/// The share of a span that a new point keeps from the points at its two ends. A pick at the end of
/// a curve would put the new point on the old one, and no fit goes twice through one position.
const SPAN_MARGIN: f64 = 0.1;

/// Plan the point that a pick at `pick` adds to the spline `entity`.
/// Example: `plan_spline_insertion(&sketch, spline, [1.0, 0.5])?;`.
pub fn plan_spline_insertion(
    sketch: &Sketch2D,
    entity: SketchEntityId,
    pick: [f64; 2],
) -> Result<SketchSplineInsertion, SketchCurveFailure> {
    let authored = sketch
        .spline(entity)
        .map_err(|cause| SketchCurveFailure::model(entity, cause))?;
    let resolved = spline::resolve(&sketch.read_index(), authored, f64::MAX)?;
    let curve = spline_geometry(&resolved)?;
    let at = parameter_at(sketch, entity, pick)?;
    match authored.kind() {
        SketchSplineKind::Fit { .. } => fit_insertion(&resolved, curve, at),
        SketchSplineKind::Control => control_insertion(sketch, authored, curve, at),
    }
}

fn parameter_at(
    sketch: &Sketch2D,
    entity: SketchEntityId,
    pick: [f64; 2],
) -> Result<f64, SketchCurveFailure> {
    let options = PlanarPickOptionsV1::default();
    let found = nearest_sketch_entity_candidate(sketch, entity, pick, options)?;
    let expected = "spline pick: expected a curve parameter";
    let curve = found.curve.map(|curve| curve.parameter);
    curve.ok_or_else(|| SketchCurveFailure::input(entity, expected.into()))
}

fn spline_geometry(
    resolved: &ResolvedSketchCurve,
) -> Result<&PlanarSplineDefinition, SketchCurveFailure> {
    match &resolved.definition.geometry {
        PlanarGeometry::Spline(curve) => Ok(curve),
        other => Err(SketchCurveFailure::input(
            resolved.entity,
            format!("spline geometry {other:?}: expected a B-spline"),
        )),
    }
}

/// A new fit point is on the curve, thus the curve keeps its shape as well as the fit allows.
fn fit_insertion(
    resolved: &ResolvedSketchCurve,
    curve: &PlanarSplineDefinition,
    at: f64,
) -> Result<SketchSplineInsertion, SketchCurveFailure> {
    let refused = |reason: String| SketchCurveFailure::input(resolved.entity, reason);
    let stations = span_ends(resolved, curve);
    let index = span_of(&stations, at)
        .ok_or_else(|| refused(format!("fit stations {stations:?}: expected two or more")))?;
    let at = inside_span([stations[index - 1], stations[index]], at);
    let sample = evaluate_planar_spline(curve, at, 0.0).map_err(refused)?;
    Ok(SketchSplineInsertion {
        index,
        position: sample.position,
        moved: Vec::new(),
    })
}

/// The parameters of the fit points, and the end of the curve.
fn span_ends(resolved: &ResolvedSketchCurve, curve: &PlanarSplineDefinition) -> Vec<f64> {
    let report = resolved.spline_construction.as_ref();
    let mut stations = report.map_or_else(Vec::new, |report| report.stations.clone());
    let end = flat_knots(curve)[curve.poles.len()];
    // The last span of a closed curve goes back to the first point.
    if stations.last().is_some_and(|last| *last < end) {
        stations.push(end);
    }
    stations
}

/// The number of the station that ends the span with `at`.
fn span_of(stations: &[f64], at: f64) -> Option<usize> {
    let last = stations.len().checked_sub(1).filter(|last| *last > 0)?;
    Some(
        stations
            .partition_point(|start| *start <= at)
            .clamp(1, last),
    )
}

fn inside_span([start, end]: [f64; 2], at: f64) -> f64 {
    let margin = (end - start) * SPAN_MARGIN;
    at.clamp(start + margin, end - margin)
}

fn flat_knots(curve: &PlanarSplineDefinition) -> Vec<f64> {
    let runs = curve.knots.iter().zip(&curve.multiplicities);
    runs.flat_map(|(knot, count)| std::iter::repeat_n(*knot, usize::try_from(*count).unwrap_or(0)))
        .collect()
}

/// The place of the new vertex in the polygon, its position, and the vertices beside it that move.
struct RefinedPolygon {
    index: usize,
    position: [f64; 2],
    moved: Vec<(usize, [f64; 2])>,
}

fn polygon_of(
    sketch: &Sketch2D,
    authored: &SketchSpline2D,
) -> Result<Vec<[f64; 2]>, SketchCurveFailure> {
    let points = authored.points().iter();
    let positions = points.map(|id| sketch.point(*id).map(|point| point.position));
    let polygon: Result<_, _> = positions.collect();
    polygon.map_err(|cause| SketchCurveFailure::model(authored.id(), cause))
}

/// A neighbor that a relation or other geometry holds stays where it is.
fn control_insertion(
    sketch: &Sketch2D,
    authored: &SketchSpline2D,
    curve: &PlanarSplineDefinition,
    at: f64,
) -> Result<SketchSplineInsertion, SketchCurveFailure> {
    let polygon = polygon_of(sketch, authored)?;
    let refined = refine(&polygon, authored.closed(), curve, at);
    let free = refined.moved.into_iter().filter_map(|(vertex, to)| {
        let id = authored.points()[vertex];
        sketch
            .spline_vertex_is_free(authored.id(), id)
            .then_some((id, to))
    });
    Ok(SketchSplineInsertion {
        index: refined.index,
        position: refined.position,
        moved: free.collect(),
    })
}

/// The new vertex and its neighbors get the polygon of the same curve. The sketch keeps uniform
/// knots, thus the curve of many vertices changes a little near the pick.
fn refine(
    polygon: &[[f64; 2]],
    closed: bool,
    curve: &PlanarSplineDefinition,
    at: f64,
) -> RefinedPolygon {
    if polygon.len() <= CONTROL_DEGREE && !closed {
        return raise_degree(polygon, at);
    }
    insert_knot(polygon, curve, at)
}

fn blend([ax, ay]: [f64; 2], [bx, by]: [f64; 2], share: f64) -> [f64; 2] {
    [ax + (bx - ax) * share, ay + (by - ay) * share]
}

/// With few vertices the curve is one Bezier arc, and one more vertex raises its degree. The curve
/// has the parameters 0 to 1, and `at` tells which of the new vertices is the added one.
fn raise_degree(polygon: &[[f64; 2]], at: f64) -> RefinedPolygon {
    let count = polygon.len();
    let raised = |i: usize| blend(polygon[i], polygon[i - 1], i as f64 / count as f64);
    let index = if at * (count as f64) < 1.5 {
        1
    } else {
        count - 1
    };
    let moved = (1..count - 1).map(|old| {
        let place = if old < index { old } else { old + 1 };
        (old, raised(place))
    });
    RefinedPolygon {
        index,
        position: raised(index),
        moved: moved.collect(),
    }
}

/// Boehm's knot insertion: three new vertices replace the two vertices in the middle of the span.
fn insert_knot(polygon: &[[f64; 2]], curve: &PlanarSplineDefinition, at: f64) -> RefinedPolygon {
    let knots = flat_knots(curve);
    let span = knots.partition_point(|knot| *knot <= at) - 1;
    let span = span.clamp(CONTROL_DEGREE, curve.poles.len() - 1);
    let at = inside_span([knots[span], knots[span + 1]], at);
    // The poles of a closed curve start again with its first vertices.
    let vertex = |pole: usize| pole % polygon.len();
    let cut = |pole: usize| {
        let share = (at - knots[pole]) / (knots[pole + CONTROL_DEGREE] - knots[pole]);
        blend(polygon[vertex(pole - 1)], polygon[vertex(pole)], share)
    };
    RefinedPolygon {
        index: vertex(span - 2) + 1,
        position: cut(span - 1),
        moved: vec![
            (vertex(span - 2), cut(span - 2)),
            (vertex(span - 1), cut(span)),
        ],
    }
}

#[cfg(test)]
#[path = "spline_insert_tests.rs"]
mod tests;
