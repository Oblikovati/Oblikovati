// SPDX-License-Identifier: GPL-2.0-only
//! Fillets that are not at a line corner: a line that ends on another line (T junction), and an
//! arc that meets a line.
use super::{append_primitive, corner::line_points, definition, entity_id, relation_id};
use crate::{
    sketch::{
        PlanarConstraint, Sketch2D, SketchCornerConstruction, SketchCornerSize, SketchEntityId,
        SketchError, SketchLineEnd, SketchPointInput, SketchPrimitiveCreation,
    },
    tolerances::{DIRECTION_TOL, GEOMETRIC_COINCIDENCE_TOL},
};
use oblikovati_foundation::RecipeIdAllocator;
use std::f64::consts::{PI, TAU};

/// A stem line that ends on the inside of a through line; only the stem becomes shorter.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SketchTFillet {
    pub through: SketchEntityId,
    pub stem: SketchEntityId,
    pub stem_end: SketchLineEnd,
    /// The user selects the side of the stem that gets the fillet.
    pub side_point: [f64; 2],
    pub radius: f64,
    pub construction: bool,
}

/// An arc and a line that meet at one point; both become shorter.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SketchArcLineFillet {
    pub arc: SketchEntityId,
    pub arc_end: SketchLineEnd,
    pub line: SketchEntityId,
    pub line_end: SketchLineEnd,
    pub radius: f64,
    pub construction: bool,
}

impl SketchTFillet {
    /// Trim the stem and add the tangent arc between the stem and the through line.
    pub(crate) fn commit(
        &self,
        sketch: &mut Sketch2D,
        constructor: &dyn SketchCornerConstruction,
        residual_bound: f64,
        ids: &mut RecipeIdAllocator,
    ) -> Result<SketchEntityId, SketchError> {
        let mut candidate = sketch.clone();
        let seed = constructor
            .construct_corner(
                self.corner_points(&candidate)?,
                SketchCornerSize::Fillet(self.radius),
                residual_bound,
            )
            .map_err(definition)?;
        let (arc, contact, prev) = self.build_t_fillet_arc(&mut candidate, &seed, ids)?;
        self.add_t_fillet_constraints(&mut candidate, contact, prev, arc, ids)?;
        *sketch = candidate;
        Ok(arc)
    }

    fn build_t_fillet_arc(
        &self,
        candidate: &mut Sketch2D,
        seed: &crate::sketch::SketchCornerSeed,
        ids: &mut RecipeIdAllocator,
    ) -> Result<(SketchEntityId, SketchEntityId, SketchEntityId), SketchError> {
        let (center, ccw) = seed
            .arc
            .ok_or_else(|| definition("T fillet: expected an arc from the corner construction"))?;
        let stem = candidate
            .replace_line_endpoint(self.stem, self.stem_end, seed.endpoints[1], &mut || {
                entity_id(ids)
            })
            .map_err(definition)?;
        let contact = entity_id(ids).map_err(definition)?;
        candidate.add_defining_point(contact, seed.endpoints[0])?;
        let arc = append_fillet_arc(
            candidate,
            center,
            [contact, stem.created],
            ccw,
            self.construction,
            ids,
        )?;
        Ok((arc, contact, stem.previous))
    }

    fn add_t_fillet_constraints(
        &self,
        candidate: &mut Sketch2D,
        contact: SketchEntityId,
        stem_previous: SketchEntityId,
        arc: SketchEntityId,
        ids: &mut RecipeIdAllocator,
    ) -> Result<(), SketchError> {
        for (point, line) in [(contact, self.through), (stem_previous, self.stem)] {
            candidate.add_constraint(
                relation_id(ids)?,
                PlanarConstraint::PointOnLine { point, line },
            )?;
        }
        for line in [self.through, self.stem] {
            candidate.add_line_tangent(relation_id(ids)?, line, arc)?;
        }
        Ok(())
    }

    fn corner_points(&self, sketch: &Sketch2D) -> Result<[[f64; 2]; 3], SketchError> {
        let at = |id| sketch.point(id).map(|point| point.position);
        let [junction, far] = line_points(sketch, self.stem, self.stem_end)?;
        let (junction, far) = (at(junction)?, at(far)?);
        let [first, last] = sketch.line(self.through)?.endpoints;
        let (first, last) = (at(first)?, at(last)?);
        let toward_last = dot(minus(self.side_point, junction), minus(last, first)) >= 0.0;
        Ok([junction, if toward_last { last } else { first }, far])
    }
}

impl SketchArcLineFillet {
    /// Trim the arc and the line, and add the arc that is tangent to both.
    pub(crate) fn commit(
        &self,
        sketch: &mut Sketch2D,
        ids: &mut RecipeIdAllocator,
    ) -> Result<SketchEntityId, SketchError> {
        let mut candidate = sketch.clone();
        let seed = ArcLineFrame::read(&candidate, self)?.solve(self.radius)?;
        let blend = self.build_blend_arc(&mut candidate, &seed, ids)?;
        candidate.add_circular_tangent(relation_id(ids)?, [self.arc, blend])?;
        candidate.add_line_tangent(relation_id(ids)?, self.line, blend)?;
        *sketch = candidate;
        Ok(blend)
    }

    fn build_blend_arc(
        &self,
        candidate: &mut Sketch2D,
        seed: &FilletCircle,
        ids: &mut RecipeIdAllocator,
    ) -> Result<SketchEntityId, SketchError> {
        let on_arc = candidate
            .replace_arc_endpoint(self.arc, self.arc_end, seed.on_arc, &mut || entity_id(ids))
            .map_err(definition)?;
        let on_line = candidate
            .replace_line_endpoint(self.line, self.line_end, seed.on_line, &mut || {
                entity_id(ids)
            })
            .map_err(definition)?;
        let ccw = seed.counter_clockwise();
        append_fillet_arc(
            candidate,
            seed.center,
            [on_arc.created, on_line.created],
            ccw,
            self.construction,
            ids,
        )
    }
}

fn append_fillet_arc(
    candidate: &mut Sketch2D,
    center: [f64; 2],
    endpoints: [SketchEntityId; 2],
    counter_clockwise: bool,
    construction: bool,
    ids: &mut RecipeIdAllocator,
) -> Result<SketchEntityId, SketchError> {
    let arc = SketchPrimitiveCreation::Arc {
        center: SketchPointInput::New(center),
        endpoints: endpoints.map(SketchPointInput::Owned),
        counter_clockwise,
        construction,
    };
    append_primitive(candidate, &arc, ids)
}

/// The fillet circle and its two contact points.
struct FilletCircle {
    center: [f64; 2],
    on_arc: [f64; 2],
    on_line: [f64; 2],
}

impl FilletCircle {
    /// The fillet is always the short way between its contact points.
    fn counter_clockwise(&self) -> bool {
        let from = angle(minus(self.on_arc, self.center));
        let to = angle(minus(self.on_line, self.center));
        (to - from).rem_euclid(TAU) < PI
    }
}

/// The junction of an arc and a line, seen from the junction point.
struct ArcLineFrame {
    arc_center: [f64; 2],
    arc_radius: f64,
    arc_angles: [f64; 2],
    counter_clockwise: bool,
    junction: [f64; 2],
    along_line: [f64; 2],
    line_length: f64,
    /// The unit normal of the line, on the side of the arc.
    toward_arc: [f64; 2],
}

impl ArcLineFrame {
    fn read(sketch: &Sketch2D, input: &SketchArcLineFillet) -> Result<Self, SketchError> {
        let (arc, arc_junction, line_far) = resolve_arc_line_junction(sketch, input)?;
        let at = |id| sketch.point(id).map(|point| point.position);
        let (arc_center, junction) = (at(arc.center)?, at(arc_junction)?);
        let (along_line, line_length) = unit(minus(at(line_far)?, junction))?;
        let (radial, arc_radius) = unit(minus(junction, arc_center))?;
        let toward_arc =
            normal_toward_arc(along_line, radial, arc.counter_clockwise, input.arc_end);
        let arc_angles = [
            angle(minus(at(arc.start)?, arc_center)),
            angle(minus(at(arc.end)?, arc_center)),
        ];
        Ok(Self {
            arc_center,
            arc_radius,
            arc_angles,
            counter_clockwise: arc.counter_clockwise,
            junction,
            along_line,
            line_length,
            toward_arc,
        })
    }

    /// The circle nearest to the junction that touches the line and the arc, inside both.
    fn solve(&self, radius: f64) -> Result<FilletCircle, SketchError> {
        if !radius.is_finite() || radius <= 0.0 {
            return Err(SketchError::Definition(format!(
                "fillet radius {radius}: expected a finite positive length"
            )));
        }
        let mut distances = self.valid_contact_distances(radius);
        distances.sort_by(f64::total_cmp);
        distances
            .first()
            .and_then(|along| self.circle(radius, *along))
            .ok_or_else(|| {
                SketchError::Definition(format!(
                    "fillet radius {radius}: expected a radius that fits between the arc and the line"
                ))
            })
    }

    fn valid_contact_distances(&self, radius: f64) -> Vec<f64> {
        [self.arc_radius + radius, self.arc_radius - radius]
            .into_iter()
            .filter(|distance| *distance > GEOMETRIC_COINCIDENCE_TOL)
            .flat_map(|distance| self.contacts_along_line(radius, distance))
            .filter(|along| self.circle(radius, *along).is_some())
            .collect()
    }

    /// Positions on the line where a circle of `radius` has its center `distance` from the arc center.
    fn contacts_along_line(&self, radius: f64, distance: f64) -> Vec<f64> {
        let offset = plus(self.junction, scaled(self.toward_arc, radius));
        let start = minus(offset, self.arc_center);
        let half_b = dot(start, self.along_line);
        let discriminant = half_b * half_b - dot(start, start) + distance * distance;
        if discriminant < 0.0 {
            return Vec::new();
        }
        let root = discriminant.sqrt();
        [-half_b - root, -half_b + root]
            .into_iter()
            .filter(|along| {
                *along > GEOMETRIC_COINCIDENCE_TOL
                    && *along < self.line_length - GEOMETRIC_COINCIDENCE_TOL
            })
            .collect()
    }

    /// The circle at one position on the line, or `None` when it does not touch the drawn arc.
    fn circle(&self, radius: f64, along: f64) -> Option<FilletCircle> {
        let on_line = plus(self.junction, scaled(self.along_line, along));
        let center = plus(on_line, scaled(self.toward_arc, radius));
        let (direction, _) = unit(minus(center, self.arc_center)).ok()?;
        let on_arc = plus(self.arc_center, scaled(direction, self.arc_radius));
        self.contains_angle(angle(direction))
            .then_some(FilletCircle {
                center,
                on_arc,
                on_line,
            })
    }

    fn contains_angle(&self, at: f64) -> bool {
        let [start, end] = self.arc_angles;
        let sign = if self.counter_clockwise { 1.0 } else { -1.0 };
        let span = (sign * (end - start)).rem_euclid(TAU);
        let offset = (sign * (at - start)).rem_euclid(TAU);
        // The angle limit gives the same arc length as the length limit of the line.
        let limit = GEOMETRIC_COINCIDENCE_TOL / self.arc_radius;
        offset > limit && offset < span - limit
    }
}

type ArcLineJunction<'a> = (
    &'a crate::sketch::SketchArc2D,
    SketchEntityId,
    SketchEntityId,
);

fn resolve_arc_line_junction<'a>(
    sketch: &'a Sketch2D,
    input: &SketchArcLineFillet,
) -> Result<ArcLineJunction<'a>, SketchError> {
    let arc = sketch.arc(input.arc)?;
    let arc_junction = match input.arc_end {
        SketchLineEnd::First => arc.start,
        SketchLineEnd::Last => arc.end,
    };
    let [line_junction, line_far] = line_points(sketch, input.line, input.line_end)?;
    if !sketch.points_coincident(arc_junction, line_junction)? {
        return Err(SketchError::Definition(format!(
            "fillet of arc {:?} and line {:?}: expected curves that meet at one point",
            input.arc, input.line
        )));
    }
    Ok((arc, arc_junction, line_far))
}

fn normal_toward_arc(
    along_line: [f64; 2],
    radial: [f64; 2],
    counter_clockwise: bool,
    arc_end: SketchLineEnd,
) -> [f64; 2] {
    let leaves_ccw = counter_clockwise == (arc_end == SketchLineEnd::First);
    let along_arc = if leaves_ccw {
        left(radial)
    } else {
        scaled(left(radial), -1.0)
    };
    let normal = left(along_line);
    if dot(normal, along_arc) >= 0.0 {
        normal
    } else {
        scaled(normal, -1.0)
    }
}

fn plus(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] + b[0], a[1] + b[1]]
}

pub(super) fn minus(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] - b[0], a[1] - b[1]]
}

fn scaled(v: [f64; 2], factor: f64) -> [f64; 2] {
    [v[0] * factor, v[1] * factor]
}

fn dot(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

fn left(v: [f64; 2]) -> [f64; 2] {
    [-v[1], v[0]]
}

fn angle(v: [f64; 2]) -> f64 {
    v[1].atan2(v[0])
}

fn unit(v: [f64; 2]) -> Result<([f64; 2], f64), SketchError> {
    let length = v[0].hypot(v[1]);
    if length <= DIRECTION_TOL {
        return Err(SketchError::Definition(format!(
            "fillet direction {v:?}: expected a curve longer than {DIRECTION_TOL}"
        )));
    }
    Ok((scaled(v, 1.0 / length), length))
}
