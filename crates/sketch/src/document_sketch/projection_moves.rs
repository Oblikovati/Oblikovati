// SPDX-License-Identifier: GPL-2.0-only
//! A projected entity takes the current shape of its source, together with the relation that holds
//! it (#4430).

use super::{
    PlacedSketch,
    projected_shape::{ProjectedShape, ProjectedSpline},
};
use crate::sketch::{
    PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId, SketchError, SketchSpline2D,
};
use oblikovati_foundation::RecipeIdError;

// tol:geometric — minimum point/radius delta (cm) before rewriting a projected entity.
const REPROJECT_EPS_CM: f64 = 1.0e-9;

/// The source of new entity identities in the document.
pub type ReserveEntity<'a> = &'a mut dyn FnMut() -> Result<SketchEntityId, RecipeIdError>;

type Place = [f64; 2];
type Ground = Option<SketchConstraintId>;

/// The new places of the points of one projected entity.
pub(super) struct PointMoves {
    pub points: Vec<(SketchEntityId, Place)>,
    pub ground: Ground,
}

impl PlacedSketch {
    /// Move the points of the entities; the result is the number of moved entities.
    pub(super) fn move_projected_points(
        &mut self,
        moves: Vec<PointMoves>,
    ) -> Result<usize, SketchError> {
        let mut changed = 0;
        for PointMoves { points, ground } in moves {
            changed += usize::from(move_points(&mut self.geometry, &points, ground)?);
        }
        if changed > 0 {
            self.evaluation = None;
        }
        Ok(changed)
    }

    /// Give the entity of one projection record its new shape. An entity whose source has now a
    /// different kind, for example a circle that is a line from its side, keeps its last shape.
    pub(super) fn move_projection(
        &mut self,
        record: usize,
        shape: ProjectedShape,
        reserve: ReserveEntity<'_>,
    ) -> Result<bool, SketchError> {
        let link = &self.geometry_projections[record];
        let (entity, ground) = (link.entity, link.ground_constraint);
        let changed = match shape {
            ProjectedShape::Spline(spline) => self.move_spline(record, &spline, reserve)?,
            shape => move_curve(&mut self.geometry, entity, ground, &shape)?,
        };
        if changed {
            self.evaluation = None;
        }
        Ok(changed)
    }

    fn move_spline(
        &mut self,
        record: usize,
        shape: &ProjectedSpline,
        reserve: ReserveEntity<'_>,
    ) -> Result<bool, SketchError> {
        let link = &self.geometry_projections[record];
        let (entity, ground) = (link.entity, link.ground_constraint);
        let Ok(old) = self.geometry.spline(entity).map(|it| it.points().to_vec()) else {
            return Ok(false);
        };
        let points = resize_points(&mut self.geometry, (&old, shape.places.len()), reserve)?;
        let redefined = redefine_copy(&mut self.geometry, entity, (&points, shape))?;
        let moves: Vec<_> = points.iter().copied().zip(shape.places.clone()).collect();
        let moved = move_points(&mut self.geometry, &moves, ground)?;
        if old != points {
            self.hold_new_points(record, &old, points)?;
        }
        Ok(moved || redefined)
    }

    fn hold_new_points(
        &mut self,
        record: usize,
        old: &[SketchEntityId],
        points: Vec<SketchEntityId>,
    ) -> Result<(), SketchError> {
        let link = &mut self.geometry_projections[record];
        hold_points(&mut self.geometry, &points, link.ground_constraint)?;
        let unused = old.iter().filter(|id| !points.contains(id));
        self.geometry.delete_loose_points(unused.copied())?;
        link.points = points;
        Ok(())
    }
}

fn redefine_copy(
    geometry: &mut Sketch2D,
    entity: SketchEntityId,
    (points, shape): (&[SketchEntityId], &ProjectedSpline),
) -> Result<bool, SketchError> {
    let spline = SketchSpline2D::new(entity, points.to_vec(), shape.closed, shape.kind)?;
    geometry.redefine_spline(spline, shape.tension)
}

/// The same points for the same count. The two end points stay always, because the relations of a
/// user are on them.
fn resize_points(
    geometry: &mut Sketch2D,
    (old, count): (&[SketchEntityId], usize),
    reserve: ReserveEntity<'_>,
) -> Result<Vec<SketchEntityId>, SketchError> {
    let invalid = |cause: &str| {
        SketchError::Definition(format!("projected spline of {count} points: {cause}"))
    };
    let split = old.split_last().filter(|_| count >= 2);
    let (last, first) = split.ok_or_else(|| invalid("expected two or more"))?;
    let mut points: Vec<_> = first.iter().copied().take(count - 1).collect();
    while points.len() < count - 1 {
        let id = reserve().map_err(|cause| invalid(&format!("{cause:?}")))?;
        geometry.add_defining_point(id, [0.0, 0.0])?;
        points.push(id);
    }
    points.push(*last);
    Ok(points)
}

fn move_curve(
    dst: &mut Sketch2D,
    entity: SketchEntityId,
    ground: Ground,
    shape: &ProjectedShape,
) -> Result<bool, SketchError> {
    if let Some((points, places)) = matching_points(dst, entity, shape) {
        let pairs: Vec<_> = points.into_iter().zip(places).collect();
        let moved = move_points(dst, &pairs, ground)?;
        let turned = match shape {
            ProjectedShape::Arc(_, turn) => dst.set_arc_direction(entity, *turn)?,
            _ => false,
        };
        return Ok(moved || turned);
    }
    move_conic(dst, entity, ground, shape)
}

fn move_conic(
    dst: &mut Sketch2D,
    entity: SketchEntityId,
    ground: Ground,
    shape: &ProjectedShape,
) -> Result<bool, SketchError> {
    let (center, axis, radii) = match *shape {
        ProjectedShape::Circle { center, radius } => {
            if dst.circle(entity).is_ok() {
                return move_circle(dst, entity, (center, radius), ground);
            }
            // A circle is an ellipse with two equal radii, thus the entity keeps its kind.
            let axis = dst.ellipse(entity).map_or([1.0, 0.0], |it| it.major_axis());
            (center, axis, [radius; 2])
        }
        ProjectedShape::Ellipse(center, axis, radii) => (center, axis, radii),
        _ => return Ok(false),
    };
    move_ellipse(dst, entity, (center, axis, radii), ground)
}

/// The points and their new places, when the entity has the kind of the shape and only points.
fn matching_points(
    dst: &Sketch2D,
    entity: SketchEntityId,
    shape: &ProjectedShape,
) -> Option<(Vec<SketchEntityId>, Vec<Place>)> {
    Some(match shape {
        ProjectedShape::Point(place) => (vec![dst.point(entity).ok()?.id], vec![*place]),
        ProjectedShape::Line(ends) => (dst.line(entity).ok()?.endpoints.to_vec(), ends.to_vec()),
        ProjectedShape::Arc(places, _) => {
            let arc = dst.arc(entity).ok()?;
            (vec![arc.center, arc.start, arc.end], places.to_vec())
        }
        _ => return None,
    })
}

fn move_points(
    dst: &mut Sketch2D,
    moves: &[(SketchEntityId, Place)],
    ground: Ground,
) -> Result<bool, SketchError> {
    let mut changed = false;
    for (point, place) in moves {
        changed |= move_point_if_needed(dst, *point, *place)?;
    }
    if changed {
        let points: Vec<_> = moves.iter().map(|(point, _)| *point).collect();
        hold_points(dst, &points, ground)?;
    }
    Ok(changed)
}

fn move_circle(
    dst: &mut Sketch2D,
    circle: SketchEntityId,
    (center, radius): (Place, f64),
    ground: Ground,
) -> Result<bool, SketchError> {
    let old = *dst.circle(circle)?;
    let moved = move_point_if_needed(dst, old.center, center)?;
    let resized = (old.radius - radius).abs() > REPROJECT_EPS_CM;
    if !moved && !resized {
        return Ok(false);
    }
    dst.set_radius(circle, radius)?;
    replace_ground(dst, ground, fix_circle(circle, center, radius))?;
    Ok(true)
}

fn fix_circle(circle: SketchEntityId, center: Place, radius: f64) -> PlanarConstraint {
    PlanarConstraint::FixCircle {
        circle,
        center,
        radius,
    }
}

fn move_ellipse(
    dst: &mut Sketch2D,
    entity: SketchEntityId,
    (center, axis, radii): (Place, Place, Place),
    ground: Ground,
) -> Result<bool, SketchError> {
    if dst.circle(entity).is_ok() && !stretch_circle(dst, entity, (axis, radii), ground)? {
        return Ok(false);
    }
    let Ok(old) = dst.ellipse(entity).copied() else {
        return Ok(false);
    };
    let moved = move_points(dst, &[(old.center(), center)], ground)?;
    let shaped = !has_frame((old.major_axis(), old.radii()), (axis, radii));
    if shaped {
        dst.set_ellipse_frame(entity, axis, radii)?;
    }
    Ok(moved || shaped)
}

/// The plane of the source is now oblique, thus the projected circle becomes an ellipse with the
/// same identity. The result is false when a relation of the user needs the circle.
fn stretch_circle(
    dst: &mut Sketch2D,
    entity: SketchEntityId,
    (axis, radii): (Place, Place),
    ground: Ground,
) -> Result<bool, SketchError> {
    let mut trial = dst.clone();
    let center = trial.circle(entity)?.center;
    if let Some(ground) = ground {
        trial.remove_geometric_constraint(ground)?;
    }
    if trial.turn_circle_to_ellipse(entity, axis, radii).is_err() {
        return Ok(false);
    }
    hold_points(&mut trial, &[center], ground)?;
    *dst = trial;
    Ok(true)
}

/// The two ends of an axis are the same axis; an ellipse that is almost a circle has none.
fn has_frame(old: (Place, Place), new: (Place, Place)) -> bool {
    let (([ox, oy], old), ([nx, ny], new)) = (old, new);
    let near = |a: f64, b: f64| (a - b).abs() <= REPROJECT_EPS_CM;
    let turn = (ox * ny - oy * nx).abs() * (new[0] - new[1]).abs();
    near(old[0], new[0]) && near(old[1], new[1]) && turn <= REPROJECT_EPS_CM
}

fn move_point_if_needed(
    dst: &mut Sketch2D,
    point: SketchEntityId,
    place: Place,
) -> Result<bool, SketchError> {
    let old = dst.point(point)?.position;
    if (old[0] - place[0]).hypot(old[1] - place[1]) <= REPROJECT_EPS_CM {
        return Ok(false);
    }
    dst.set_position(point, place)?;
    Ok(true)
}

/// Hold the points at their current places.
fn hold_points(
    dst: &mut Sketch2D,
    points: &[SketchEntityId],
    ground: Ground,
) -> Result<(), SketchError> {
    let points = points.iter().map(|id| dst.point(*id).copied());
    let points = points.collect::<Result<Vec<_>, _>>()?;
    replace_ground(dst, ground, PlanarConstraint::Ground { points })
}

fn replace_ground(
    dst: &mut Sketch2D,
    ground: Ground,
    relation: PlanarConstraint,
) -> Result<(), SketchError> {
    if let Some(id) = ground {
        // The user can delete this relation; the projection then gets it back.
        let _ = dst.remove_geometric_constraint(id);
        dst.add_constraint(id, relation)?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "projection_moves_tests.rs"]
mod tests;
