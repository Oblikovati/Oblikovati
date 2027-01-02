// SPDX-License-Identifier: GPL-2.0-only
//! Exact planar curves, such as the section of a body, as curves of a sketch (#4405).

use super::{
    projected_shape::{ProjectedShape, ProjectedSpline},
    projection_moves::ReserveEntity,
    solid_projection_refresh::{PROJ_COLLINEAR_TOL_CM, distance},
};
use crate::{
    sketch::{Sketch2D, SketchEllipse2D, SketchEntityId, SketchError, SketchSpline2D},
    tolerances::GEOMETRIC_COINCIDENCE_TOL,
};
use oblikovati_foundation::PlanarCurve;

type Place = [f64; 2];
/// The new curve, and the points that define it.
type AddedCurve = (SketchEntityId, Vec<SketchEntityId>);

impl Sketch2D {
    /// Add `curve` with its own type: a line stays a line, and a curve without a closed form is one
    /// spline. Its ends use a point of `joints` at the same place, thus the curves of one contour
    /// make a profile; the new ends go into `joints`. The result is the curve and its points.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::PlanarCurve;
    /// use oblikovati_sketch::{Sketch2D, SketchEntityId};
    /// let mut sketch = Sketch2D::default();
    /// let mut next = 0;
    /// let mut reserve = || { next += 1; Ok(SketchEntityId(next)) };
    /// let line = PlanarCurve::Segment { start: [0.0; 2], end: [1.0, 0.0] };
    /// let (made, points) = sketch.add_planar_curve(&line, &mut Vec::new(), &mut reserve).unwrap();
    /// assert!(sketch.has_planar_curve(made, &line));
    /// assert_eq!(points.len(), 2);
    /// ```
    pub fn add_planar_curve(
        &mut self,
        curve: &PlanarCurve,
        joints: &mut Vec<SketchEntityId>,
        reserve: ReserveEntity<'_>,
    ) -> Result<AddedCurve, SketchError> {
        let shape = ProjectedShape::of_outline(curve);
        CurveInsertion {
            sketch: self,
            joints,
            reserve,
        }
        .add(&shape)
    }

    /// True when `entity` has the type and the place of `curve`, in one of the two directions.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::PlanarCurve;
    /// use oblikovati_sketch::{Sketch2D, SketchEntityId};
    /// let line = PlanarCurve::Segment { start: [0.0; 2], end: [1.0, 0.0] };
    /// assert!(!Sketch2D::default().has_planar_curve(SketchEntityId(1), &line));
    /// ```
    pub fn has_planar_curve(&self, entity: SketchEntityId, curve: &PlanarCurve) -> bool {
        let same = match ProjectedShape::of_outline(curve) {
            ProjectedShape::Circle { center, radius } => self.has_circle(entity, center, radius),
            ProjectedShape::Ellipse(center, axis, radii) => {
                self.has_ellipse(entity, center, [axis, radii])
            }
            ProjectedShape::Spline(spline) => self.has_spline(entity, &spline),
            ProjectedShape::Arc([center, start, end], turn) => {
                self.has_arc(entity, [center, start, end], turn)
            }
            ProjectedShape::Line(ends) => self.has_line(entity, ends),
            ProjectedShape::Point(place) => self.has_places(&[entity], &[place]),
        };
        same.unwrap_or(false)
    }

    fn has_circle(&self, entity: SketchEntityId, center: Place, radius: f64) -> Option<bool> {
        let circle = self.circle(entity).ok()?;
        let has_radius = (circle.radius - radius).abs() < PROJ_COLLINEAR_TOL_CM;
        Some(has_radius && self.has_places(&[circle.center], &[center])?)
    }

    fn has_ellipse(
        &self,
        entity: SketchEntityId,
        center: Place,
        [axis, radii]: [Place; 2],
    ) -> Option<bool> {
        let ellipse = self.ellipse(entity).ok()?;
        let old = ellipse.radii();
        let has_radii = distance(old, radii) < PROJ_COLLINEAR_TOL_CM;
        let [x, y] = ellipse.major_axis();
        // The two ends of an axis are the same axis.
        let off_axis = (x * axis[1] - y * axis[0]).abs() * (radii[0] - radii[1]);
        let is_turned = off_axis >= PROJ_COLLINEAR_TOL_CM;
        Some(has_radii && !is_turned && self.has_places(&[ellipse.center()], &[center])?)
    }

    fn has_spline(&self, entity: SketchEntityId, shape: &ProjectedSpline) -> Option<bool> {
        let spline = self.spline(entity).ok()?;
        let is_closed = spline.closed() == shape.closed;
        Some(is_closed && self.has_places_either_way(spline.points(), &shape.places)?)
    }

    fn has_arc(&self, entity: SketchEntityId, places: [Place; 3], turn: bool) -> Option<bool> {
        let arc = self.arc(entity).ok()?;
        let [center, start, end] = places;
        let ends = match arc.counter_clockwise == turn {
            true => [start, end],
            false => [end, start],
        };
        let points = [arc.center, arc.start, arc.end];
        self.has_places(&points, &[center, ends[0], ends[1]])
    }

    fn has_line(&self, entity: SketchEntityId, ends: [Place; 2]) -> Option<bool> {
        self.has_places_either_way(&self.line(entity).ok()?.endpoints, &ends)
    }

    fn has_places_either_way(&self, points: &[SketchEntityId], places: &[Place]) -> Option<bool> {
        let back: Vec<Place> = places.iter().rev().copied().collect();
        Some(self.has_places(points, places)? || self.has_places(points, &back)?)
    }

    fn has_places(&self, points: &[SketchEntityId], places: &[Place]) -> Option<bool> {
        if points.len() != places.len() {
            return Some(false);
        }
        for (point, place) in points.iter().zip(places) {
            if distance(self.point(*point).ok()?.position, *place) >= PROJ_COLLINEAR_TOL_CM {
                return Some(false);
            }
        }
        Some(true)
    }
}

/// The sketch that gets a curve, and the points that the curve can share.
struct CurveInsertion<'a, 'b> {
    sketch: &'a mut Sketch2D,
    joints: &'a mut Vec<SketchEntityId>,
    reserve: ReserveEntity<'b>,
}

impl CurveInsertion<'_, '_> {
    fn add(&mut self, shape: &ProjectedShape) -> Result<AddedCurve, SketchError> {
        match shape {
            ProjectedShape::Point(place) => self.joint(*place).map(|point| (point, vec![point])),
            ProjectedShape::Line(ends) => self.line(*ends),
            ProjectedShape::Circle { center, radius } => self.circle(*center, *radius),
            ProjectedShape::Arc(places, turn) => self.arc(*places, *turn),
            ProjectedShape::Ellipse(center, axis, radii) => self.ellipse(*center, *axis, *radii),
            ProjectedShape::Spline(spline) => self.spline(spline),
        }
    }

    fn identity(&mut self) -> Result<SketchEntityId, SketchError> {
        let made = (self.reserve)();
        made.map_err(|cause| SketchError::Definition(format!("identity of a curve: {cause:?}")))
    }

    fn point(&mut self, place: Place) -> Result<SketchEntityId, SketchError> {
        let id = self.identity()?;
        self.sketch.add_point(id, place)?;
        Ok(id)
    }

    /// The point at `place`, which is a new one when no other curve ends there.
    fn joint(&mut self, place: Place) -> Result<SketchEntityId, SketchError> {
        let is_here = |id: &&SketchEntityId| {
            let point = self.sketch.point(**id);
            point.is_ok_and(|it| distance(it.position, place) < GEOMETRIC_COINCIDENCE_TOL)
        };
        if let Some(id) = self.joints.iter().find(is_here) {
            return Ok(*id);
        }
        let id = self.point(place)?;
        self.joints.push(id);
        Ok(id)
    }

    fn line(&mut self, [start, end]: [Place; 2]) -> Result<AddedCurve, SketchError> {
        let ends = [self.joint(start)?, self.joint(end)?];
        let id = self.identity()?;
        self.sketch.add_line(id, ends)?;
        Ok((id, ends.to_vec()))
    }

    fn circle(&mut self, center: Place, radius: f64) -> Result<AddedCurve, SketchError> {
        let center = self.point(center)?;
        let id = self.identity()?;
        self.sketch.add_circle(id, center, radius)?;
        Ok((id, vec![center]))
    }

    fn arc(
        &mut self,
        [center, start, end]: [Place; 3],
        counter_clockwise: bool,
    ) -> Result<AddedCurve, SketchError> {
        let center = self.point(center)?;
        let ends = [self.joint(start)?, self.joint(end)?];
        let id = self.identity()?;
        self.sketch.add_arc(id, center, ends, counter_clockwise)?;
        Ok((id, vec![center, ends[0], ends[1]]))
    }

    fn ellipse(
        &mut self,
        center: Place,
        axis: Place,
        radii: Place,
    ) -> Result<AddedCurve, SketchError> {
        let center = self.point(center)?;
        let id = self.identity()?;
        let ellipse = SketchEllipse2D::new(id, center, axis, radii)?;
        self.sketch.add_ellipse(ellipse)?;
        Ok((id, vec![center]))
    }

    /// Only the two ends of an open spline can be on a different curve.
    fn spline(&mut self, shape: &ProjectedSpline) -> Result<AddedCurve, SketchError> {
        let last = shape.places.len().saturating_sub(1);
        let mut points = Vec::with_capacity(shape.places.len());
        for (at, place) in shape.places.iter().enumerate() {
            let is_end = !shape.closed && (at == 0 || at == last);
            points.push(match is_end {
                true => self.joint(*place)?,
                false => self.defining_point(*place)?,
            });
        }
        let id = self.identity()?;
        let spline = SketchSpline2D::new(id, points.clone(), shape.closed, shape.kind)?;
        self.sketch.add_spline(spline)?;
        Ok((id, points))
    }

    fn defining_point(&mut self, place: Place) -> Result<SketchEntityId, SketchError> {
        let id = self.identity()?;
        self.sketch.add_defining_point(id, place)?;
        Ok(id)
    }
}

#[cfg(test)]
#[path = "planar_curves_tests.rs"]
mod tests;
