// SPDX-License-Identifier: GPL-2.0-only
//! The shape that an entity of one sketch has on the plane of a different one (#4430). The command
//! that projects and the refresh that follows the source both read it, thus they always agree.

use super::solid_projection_refresh::{
    PROJ_COLLINEAR_TOL_CM, PROJ_MIN_LEN_CM, distance, fit_places, is_closed,
};
use crate::sketch::{
    Sketch2D, SketchArc2D, SketchEntityId, SketchError, SketchPlane, SketchSplineKind,
};

type Place = [f64; 2];

// tol:unit_normal — cosine threshold for parallel sketch planes.
const PARALLEL_COS_TOL: f64 = 1.0 - 1.0e-7;
// tol:angular — full-circle arc sweep wrap threshold (rad).
const FULL_SWEEP_RAD_TOL: f64 = 1.0e-9;
/// A projected curve has at most this number of fit points.
const FIT_POINTS: usize = 16;
/// The number of equal steps along an arc on an oblique plane.
const ARC_STEPS: usize = 12;

/// One curve or point in the coordinates of the sketch that receives it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ProjectedShape {
    Point(Place),
    Line([Place; 2]),
    Circle {
        center: Place,
        radius: f64,
    },
    /// The center, the start, and the end; true for a counterclockwise arc.
    Arc([Place; 3], bool),
    /// The center, the major direction, and the major and minor radii.
    Ellipse(Place, Place, Place),
    Spline(ProjectedSpline),
}

/// The defining places of a spline and its rule.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ProjectedSpline {
    pub places: Vec<Place>,
    pub closed: bool,
    pub kind: SketchSplineKind,
    pub tension: u8,
}

/// The source sketch with its plane, and the plane that receives the projection.
#[derive(Clone, Copy)]
pub(crate) struct SketchToPlane<'a> {
    sketch: &'a Sketch2D,
    plane: SketchPlane,
    target: SketchPlane,
}

impl<'a> SketchToPlane<'a> {
    pub(crate) fn new(sketch: &'a Sketch2D, plane: SketchPlane, target: SketchPlane) -> Self {
        Self {
            sketch,
            plane,
            target,
        }
    }

    /// The shape of `entity` on the target plane; `None` for a kind that has no projection.
    pub(crate) fn shape(
        self,
        entity: SketchEntityId,
    ) -> Result<Option<ProjectedShape>, SketchError> {
        if let Ok(point) = self.sketch.point(entity) {
            let place = self.map(point.position)?;
            return Ok(Some(ProjectedShape::Point(place)));
        }
        if let Ok(line) = self.sketch.line(entity) {
            let [start, end] = line.endpoints;
            let ends = [self.place(start)?, self.place(end)?];
            return Ok(Some(line_or_point(ends)));
        }
        if let Ok(arc) = self.sketch.arc(entity) {
            return self.arc(*arc);
        }
        self.conic_or_spline(entity)
    }

    fn conic_or_spline(
        self,
        entity: SketchEntityId,
    ) -> Result<Option<ProjectedShape>, SketchError> {
        if let Ok(circle) = self.sketch.circle(entity) {
            let r = circle.radius;
            return self.conic(circle.center, [[r, 0.0], [0.0, r]]).map(Some);
        }
        if let Ok(ellipse) = self.sketch.ellipse(entity) {
            let ([x, y], [major, minor]) = (ellipse.major_axis(), ellipse.radii());
            let half_axes = [[x * major, y * major], [-y * minor, x * minor]];
            return self.conic(ellipse.center(), half_axes).map(Some);
        }
        if self.sketch.spline(entity).is_ok() {
            return self.spline(entity).map(Some);
        }
        Ok(None)
    }

    fn place(self, point: SketchEntityId) -> Result<Place, SketchError> {
        self.map(self.sketch.point(point)?.position)
    }

    fn map(self, place: Place) -> Result<Place, SketchError> {
        self.target.to_sketch(self.plane.to_model(place)?)
    }

    fn conic(
        self,
        center: SketchEntityId,
        half_axes: [Place; 2],
    ) -> Result<ProjectedShape, SketchError> {
        let source = self.sketch.point(center)?.position;
        let center = self.map(source)?;
        let along = |[x, y]: Place| -> Result<Place, SketchError> {
            let tip = self.map([source[0] + x, source[1] + y])?;
            Ok([tip[0] - center[0], tip[1] - center[1]])
        };
        Ok(conic_shape(
            center,
            along(half_axes[0])?,
            along(half_axes[1])?,
        ))
    }

    fn spline(self, entity: SketchEntityId) -> Result<ProjectedShape, SketchError> {
        let spline = self.sketch.spline(entity)?;
        let places = spline.points().iter().map(|point| self.place(*point));
        Ok(ProjectedShape::Spline(ProjectedSpline {
            places: places.collect::<Result<_, _>>()?,
            closed: spline.closed(),
            kind: spline.kind(),
            tension: spline.tension(),
        }))
    }

    fn arc(self, arc: SketchArc2D) -> Result<Option<ProjectedShape>, SketchError> {
        let cosine = crate::vec3::dot(self.plane.normal(), self.target.normal());
        if cosine.abs() < PARALLEL_COS_TOL {
            return Ok(shape_of_places(&self.arc_samples(arc)?));
        }
        let places = [
            self.place(arc.center)?,
            self.place(arc.start)?,
            self.place(arc.end)?,
        ];
        // From the other side of the plane, the same arc turns the other way.
        let counter_clockwise = arc.counter_clockwise == (cosine >= 0.0);
        Ok(Some(ProjectedShape::Arc(places, counter_clockwise)))
    }

    fn arc_samples(self, arc: SketchArc2D) -> Result<Vec<Place>, SketchError> {
        let place = |id| self.sketch.point(id).map(|point| point.position);
        let (center, start) = (place(arc.center)?, place(arc.start)?);
        let first = (start[1] - center[1]).atan2(start[0] - center[0]);
        let sweep = arc_sweep(center, start, place(arc.end)?, arc.counter_clockwise);
        let radius = distance(center, start);
        (0..=ARC_STEPS)
            .map(|step| {
                let angle = first + sweep * (step as f64 / ARC_STEPS as f64);
                self.map([
                    center[0] + radius * angle.cos(),
                    center[1] + radius * angle.sin(),
                ])
            })
            .collect()
    }
}

/// The turn from the start to the end; equal ends make a full turn.
fn arc_sweep(center: Place, start: Place, end: Place, counter_clockwise: bool) -> f64 {
    let angle = |place: Place| (place[1] - center[1]).atan2(place[0] - center[0]);
    let turn = angle(end) - angle(start);
    let tau = std::f64::consts::TAU;
    let sweep = match counter_clockwise {
        true => turn.rem_euclid(tau),
        false => -(-turn).rem_euclid(tau),
    };
    if sweep.abs() < FULL_SWEEP_RAD_TOL {
        return tau;
    }
    sweep
}

pub(super) fn line_or_point(ends: [Place; 2]) -> ProjectedShape {
    if distance(ends[0], ends[1]) < PROJ_MIN_LEN_CM {
        return ProjectedShape::Point(ends[0]);
    }
    ProjectedShape::Line(ends)
}

/// The conic with the conjugate half diameters `u` and `v`.
fn conic_shape(center: Place, u: Place, v: Place) -> ProjectedShape {
    let (major, minor, axis) = principal_conic_axes(u, v);
    if major < PROJ_MIN_LEN_CM {
        return ProjectedShape::Point(center);
    }
    if minor < PROJ_MIN_LEN_CM {
        let [dx, dy] = [axis[0] * major, axis[1] * major];
        return ProjectedShape::Line([
            [center[0] - dx, center[1] - dy],
            [center[0] + dx, center[1] + dy],
        ]);
    }
    if (major - minor).abs() <= PROJ_COLLINEAR_TOL_CM {
        let radius = 0.5 * (major + minor);
        return ProjectedShape::Circle { center, radius };
    }
    ProjectedShape::Ellipse(center, axis, [major, minor])
}

fn principal_conic_axes(u: Place, v: Place) -> (f64, f64, Place) {
    let m00 = u[0] * u[0] + v[0] * v[0];
    let m11 = u[1] * u[1] + v[1] * v[1];
    let m01 = u[0] * u[1] + v[0] * v[1];
    let avg = 0.5 * (m00 + m11);
    let rad = (0.5 * (m00 - m11)).hypot(m01);
    let theta = 0.5 * (2.0 * m01).atan2(m00 - m11);
    (
        (avg + rad).max(0.0).sqrt(),
        (avg - rad).max(0.0).sqrt(),
        [theta.cos(), theta.sin()],
    )
}

/// The shape through the places of a sampled curve; `None` without a place.
pub(crate) fn shape_of_places(places: &[Place]) -> Option<ProjectedShape> {
    let (first, last) = (*places.first()?, *places.last()?);
    if places.len() == 1 {
        return Some(ProjectedShape::Point(first));
    }
    if places.len() == 2 || is_straight(places) {
        return Some(line_or_point([first, last]));
    }
    Some(ProjectedShape::Spline(ProjectedSpline {
        places: fit_places(places, FIT_POINTS),
        closed: is_closed(places),
        kind: SketchSplineKind::Fit {
            method: oblikovati_api::types::SPLINE_FIT_SMOOTH,
        },
        tension: 0,
    }))
}

fn is_straight(places: &[Place]) -> bool {
    let (Some(&a), Some(&b)) = (places.first(), places.last()) else {
        return true;
    };
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let len = dx.hypot(dy);
    let offset = |p: &Place| ((p[0] - a[0]) * dy - (p[1] - a[1]) * dx).abs() / len;
    len >= PROJ_MIN_LEN_CM && places.iter().all(|p| offset(p) <= PROJ_COLLINEAR_TOL_CM)
}

#[cfg(test)]
#[path = "projected_shape_tests.rs"]
mod tests;
