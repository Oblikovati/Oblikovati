// SPDX-License-Identifier: GPL-2.0-only
//! What Measure reports about the curves of a finished 3D sketch (#4405).
//!
//! Curves in one plane are measured there with the report of a 2D sketch, thus both kinds of a
//! sketch give the same rows.

use super::{SpatialSketch, projected_2d::orthogonal_axis};
use crate::{
    kernel::SketchMeasurePick,
    sketch::{Sketch2D, SketchEntityId, SketchError, SketchPlane},
    tolerances::{DIRECTION_TOL, GEOMETRIC_COINCIDENCE_TOL},
    vec3::{cross, dot, norm, sub},
};
use oblikovati_foundation::UnitsOfMeasure;

type Space = [f64; 3];

enum Shape {
    Line,
    Circle { radius: f64 },
    Arc,
}

/// A curve that lies in a plane, with the points that define it.
struct FlatCurve {
    id: SketchEntityId,
    shape: Shape,
    points: Vec<Space>,
    normal: Option<Space>,
}

impl SpatialSketch {
    /// The rows of Measure for one or two lines, arcs, or circles of this sketch. Two curves must
    /// lie in one plane.
    ///
    /// # Example
    /// ```no_run
    /// # fn f(sketch: &oblikovati_sketch::Sketch3D, units: &oblikovati_foundation::UnitsOfMeasure) {
    /// let rows = sketch.measure_report(&[oblikovati_sketch::SketchEntityId(4)], units);
    /// # }
    /// ```
    pub fn measure_report(
        &self,
        ids: &[SketchEntityId],
        units: &UnitsOfMeasure,
    ) -> Result<Vec<String>, String> {
        let curves = ids.iter().map(|id| self.flat_curve(*id));
        let curves = curves.collect::<Result<Vec<_>, _>>()?;
        let plane = common_plane(&curves)?;
        let copy = copy_in_plane(&curves, plane).map_err(|cause| cause.to_string())?;
        let picks: Vec<_> = ids.iter().copied().map(SketchMeasurePick::Curve).collect();
        SketchMeasurePick::report(&picks, &copy, (plane, units))
    }

    fn flat_curve(&self, id: SketchEntityId) -> Result<FlatCurve, String> {
        let curve = self.flat_line(id).or_else(|| self.flat_arc(id));
        curve.or_else(|| self.flat_circle(id)).ok_or_else(|| {
            format!("3D sketch curve {id:?}: expected a line, an arc, or a circle to measure")
        })
    }

    fn flat_line(&self, id: SketchEntityId) -> Option<FlatCurve> {
        let line = self.lines().iter().find(|line| line.id == id)?;
        Some(FlatCurve {
            id,
            shape: Shape::Line,
            points: self.places(&line.endpoints)?,
            normal: None,
        })
    }

    fn flat_arc(&self, id: SketchEntityId) -> Option<FlatCurve> {
        let arc = self.arcs().iter().find(|arc| arc.id == id)?;
        Some(FlatCurve {
            id,
            shape: Shape::Arc,
            points: self.places(&[arc.center, arc.start, arc.end])?,
            normal: Some(arc.normal),
        })
    }

    fn flat_circle(&self, id: SketchEntityId) -> Option<FlatCurve> {
        let circle = self.circles().iter().find(|circle| circle.id == id)?;
        Some(FlatCurve {
            id,
            shape: Shape::Circle {
                radius: circle.radius,
            },
            points: vec![circle.center],
            normal: Some(circle.normal),
        })
    }

    fn places(&self, ids: &[SketchEntityId]) -> Option<Vec<Space>> {
        let place = |id: &SketchEntityId| {
            let point = self.points().iter().find(|point| point.id == *id)?;
            Some(point.position)
        };
        ids.iter().map(place).collect()
    }
}

impl FlatCurve {
    fn is_in(&self, (origin, normal): (Space, Space)) -> bool {
        let is_flat = |own: Space| norm(cross(own, normal)) <= DIRECTION_TOL;
        let gaps = self.points.iter().map(|at| dot(sub(*at, origin), normal));
        gaps.fold(0.0, |most: f64, gap| most.max(gap.abs())) <= GEOMETRIC_COINCIDENCE_TOL
            && self.normal.is_none_or(is_flat)
    }
}

/// The plane that has all the curves. The origin is the first point of the first curve.
fn common_plane(curves: &[FlatCurve]) -> Result<SketchPlane, String> {
    let mut points = curves.iter().flat_map(|curve| &curve.points);
    let origin = *points
        .next()
        .ok_or("3D sketch: expected a curve to measure")?;
    let round = curves.iter().find_map(|curve| curve.normal);
    let normal = round.unwrap_or_else(|| normal_of_lines(origin, curves));
    let normal = SketchPlane::normalize_direction(normal).map_err(|cause| cause.to_string())?;
    if let Some(outside) = curves.iter().find(|curve| !curve.is_in((origin, normal))) {
        return Err(format!(
            "3D sketch curve {:?}: expected it in one plane with the first curve",
            outside.id
        ));
    }
    let along = orthogonal_axis(normal);
    let plane =
        SketchPlane::from_directions(origin, along, cross(normal, along), Default::default());
    plane.map_err(|cause| cause.to_string())
}

/// The widest turn from the first line to another point gives the most exact normal. Points on one
/// straight line are in many planes, and each of them is correct.
fn normal_of_lines(origin: Space, curves: &[FlatCurve]) -> Space {
    let points = || curves.iter().flat_map(|curve| &curve.points);
    let ways = || points().map(|at| sub(*at, origin));
    let along = ways().nth(1).unwrap_or([1.0, 0.0, 0.0]);
    let turns = ways().map(|way| cross(along, way));
    let widest = turns.max_by(|a, b| norm(*a).total_cmp(&norm(*b)));
    let flat = |turn: &Space| norm(*turn) > GEOMETRIC_COINCIDENCE_TOL * norm(along);
    widest
        .filter(flat)
        .unwrap_or_else(|| orthogonal_axis(along))
}

/// The curves keep their numbers, and each of them has its own points.
fn copy_in_plane(curves: &[FlatCurve], plane: SketchPlane) -> Result<Sketch2D, SketchError> {
    let mut copy = Sketch2D::default();
    let mut free = curves.iter().map(|curve| curve.id.0).max().unwrap_or(0);
    for curve in curves {
        let mut ids = Vec::with_capacity(curve.points.len());
        for point in &curve.points {
            free += 1;
            copy.add_defining_point(SketchEntityId(free), plane.to_sketch(*point)?)?;
            ids.push(SketchEntityId(free));
        }
        add_shape(&mut copy, curve, &ids, plane)?;
    }
    Ok(copy)
}

fn add_shape(
    copy: &mut Sketch2D,
    curve: &FlatCurve,
    points: &[SketchEntityId],
    plane: SketchPlane,
) -> Result<(), SketchError> {
    match (&curve.shape, points) {
        (Shape::Line, [from, to]) => copy.add_line(curve.id, [*from, *to]),
        (Shape::Circle { radius }, [center]) => copy.add_circle(curve.id, *center, *radius),
        (Shape::Arc, [center, start, end]) => {
            let turns_left = curve.normal.is_none_or(|it| dot(it, plane.normal()) > 0.0);
            copy.add_arc(curve.id, *center, [*start, *end], turns_left)
        }
        _ => Err(SketchError::Definition(format!(
            "3D sketch curve {:?}: got {} points, expected 2 for a line, 1 for a circle, 3 for an arc",
            curve.id,
            points.len()
        ))),
    }
}

#[cfg(test)]
#[path = "spatial_sketch_measure_tests.rs"]
mod tests;
