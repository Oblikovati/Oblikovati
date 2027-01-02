// SPDX-License-Identifier: GPL-2.0-only
//! The labels of the length, the angle, and the radius dimensions of a 3D sketch (#4430).
//!
//! The geometry gives the place of each label. The place in the document is the middle of the
//! geometry at the creation, and it does not follow a later change.

use super::part_of;
use crate::sketch::SketchEntityId;
use crate::spatial_sketch::{SpatialSketch, SpatialSketchDimension, SpatialSketchDimensionKind};
use crate::tolerances::{DIRECTION_TOL, GEOMETRIC_COINCIDENCE_TOL};
use crate::vec3::{Vec3, add, cross, dist, dot, lerp, norm, scale, sub};
use oblikovati_command_core::{SketchAnnotation, SketchDimensionLabel};
use std::f64::consts::PI;

type Point = [f64; 3];

/// Distance between a line and its dimension line, as a part of the length. The labels of a 2D
/// sketch have the same distance.
const SIDE_PART: f64 = 0.2;
/// The arc of an angle has this part of the length of the shorter side.
const ANGLE_PART: f64 = 0.5;
/// The angle between two points of the arc of an angle, as in a 2D sketch.
const BEND_STEP: f64 = PI / 36.0;

/// The label of each dimension whose geometry is in the sketch.
pub(super) fn dimension_labels(sketch: &SpatialSketch) -> Vec<SketchAnnotation> {
    if !sketch.dimensions_visible() {
        return Vec::new();
    }
    let rows = sketch.dimensions().iter();
    rows.filter_map(|dimension| label(sketch, dimension))
        .collect()
}

fn label(sketch: &SpatialSketch, dimension: &SpatialSketchDimension) -> Option<SketchAnnotation> {
    // A parameter of the document can have the same name, thus the label does not tell the name.
    let label = SketchDimensionLabel {
        sketch: sketch.id().0,
        constraint: dimension.id.0,
        text: dimension.display_label(),
        expression: dimension.editor_text(),
        driven: dimension.driven,
        ..shape(sketch, dimension.kind)?
    };
    Some(SketchAnnotation::Dimension(Box::new(label)))
}

/// The lines and the place of a label, without its text.
fn shape(sketch: &SpatialSketch, kind: SpatialSketchDimensionKind) -> Option<SketchDimensionLabel> {
    use SpatialSketchDimensionKind as Kind;
    match kind {
        Kind::Length { line } => length_shape(sketch, line),
        Kind::Radius { arc } => radius_shape(sketch, arc),
        Kind::Angle {
            first_line,
            second_line,
        } => angle_shape(ends(sketch, first_line)?, ends(sketch, second_line)?),
    }
}

fn ends(sketch: &SpatialSketch, line: SketchEntityId) -> Option<[Point; 2]> {
    let line = sketch.lines().iter().find(|row| row.id == line)?;
    let [start, end] = line.endpoints;
    Some([sketch.point(start)?.position, sketch.point(end)?.position])
}

fn length_shape(sketch: &SpatialSketch, line: SketchEntityId) -> Option<SketchDimensionLabel> {
    let [start, end] = ends(sketch, line)?;
    let away = scale(
        free_side(sketch, [start, end])?,
        SIDE_PART * dist(start, end),
    );
    let beside = [add(start, away), add(end, away)];
    Some(SketchDimensionLabel {
        at: lerp(beside[0], beside[1], 0.5),
        line: Some(beside),
        witnesses: Some([start, end]),
        ..Default::default()
    })
}

/// The direction across a line, away from the other points of the sketch. A line that has no point
/// beside it gets a horizontal direction.
fn free_side(sketch: &SpatialSketch, [start, end]: [Point; 2]) -> Option<Point> {
    let along = Vec3::normalize(sub(end, start), DIRECTION_TOL)?;
    let middle = lerp(start, end, 0.5);
    let points = sketch.points().iter();
    let away = points.fold([0.0; 3], |sum, point| add(sum, sub(middle, point.position)));
    let across = sub(away, scale(along, dot(away, along)));
    if norm(across) > GEOMETRIC_COINCIDENCE_TOL {
        return Vec3::normalize(across, DIRECTION_TOL);
    }
    let level = Vec3::normalize(cross(along, [0.0, 0.0, 1.0]), DIRECTION_TOL);
    level.or(Some([1.0, 0.0, 0.0]))
}

fn radius_shape(sketch: &SpatialSketch, curve: SketchEntityId) -> Option<SketchDimensionLabel> {
    let arc = sketch.arcs().iter().find(|arc| arc.id == curve);
    let circle = || sketch.circles().iter().find(|circle| circle.id == curve);
    let center = match arc {
        Some(arc) => sketch.arc_points(arc)?.0,
        None => circle()?.center,
    };
    let rim = part_of(&sketch.curve_paths().remove(&curve.0)?, 0.5)?;
    Some(SketchDimensionLabel {
        at: lerp(center, rim, 0.5),
        line: Some([center, rim]),
        ..Default::default()
    })
}

/// The arc between two lines with a common end.
fn angle_shape(first: [Point; 2], second: [Point; 2]) -> Option<SketchDimensionLabel> {
    let [corner, from, to] = common_corner(first, second)?;
    let along = Vec3::normalize(sub(from, corner), DIRECTION_TOL)?;
    let other = Vec3::normalize(sub(to, corner), DIRECTION_TOL)?;
    let across = sub(other, scale(along, dot(along, other)));
    let across = Vec3::normalize(across, DIRECTION_TOL)?;
    let sweep = dot(along, other).clamp(-1.0, 1.0).acos();
    let radius = ANGLE_PART * dist(corner, from).min(dist(corner, to));
    let on_arc = |part: f64| {
        let (sin, cos) = (part * sweep).sin_cos();
        let way = add(scale(along, cos), scale(across, sin));
        add(corner, scale(way, radius))
    };
    Some(arc_label(on_arc, sweep))
}

/// `on_arc` gives the position at a part of the arc.
fn arc_label(on_arc: impl Fn(f64) -> Point, sweep: f64) -> SketchDimensionLabel {
    let steps = (sweep / BEND_STEP).ceil().max(1.0);
    let bend = (1..steps as usize).map(|step| on_arc(step as f64 / steps));
    SketchDimensionLabel {
        at: on_arc(0.5),
        line: Some([on_arc(0.0), on_arc(1.0)]),
        bend: bend.collect(),
        ..Default::default()
    }
}

/// The common end of two lines, and the other end of each one.
fn common_corner(first: [Point; 2], second: [Point; 2]) -> Option<[Point; 3]> {
    let pairs = [(0, 0), (0, 1), (1, 0), (1, 1)];
    let mut pairs = pairs.into_iter();
    let (one, two) =
        pairs.find(|(one, two)| dist(first[*one], second[*two]) <= GEOMETRIC_COINCIDENCE_TOL)?;
    Some([first[one], first[1 - one], second[1 - two]])
}

#[cfg(test)]
mod tests;
