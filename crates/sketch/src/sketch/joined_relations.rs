// SPDX-License-Identifier: GPL-2.0-only
//! The relations that a drawing shows but does not have: the right angles and the tangencies of the
//! curves that share an end (#4430).

use super::{
    AutoDimensionPlan, PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId, SketchError,
    SketchGeometricConstraintCreation as Relation, auto_dimension_rank::keep_independent,
    constraint::LineRelation,
};
use crate::{parameter::ParameterCollection, tolerances::GEOMETRIC_COINCIDENCE_TOL};
use oblikovati_foundation::UnitsOfMeasure;
use std::collections::{BTreeMap, BTreeSet};

type AtPoint = BTreeMap<SketchEntityId, Vec<SketchEntityId>>;

/// Relate the curves of `ids` that share an end. A relation that repeats an earlier one is left out.
/// Each group of joined curves has its own analysis, thus the time does not depend on the size of
/// the sketch.
///
/// # Example
/// `relate_joined_curves(&mut geometry, &ids, &mut next)?;`
pub(crate) fn relate_joined_curves(
    geometry: &mut Sketch2D,
    ids: &[SketchEntityId],
    next: &mut dyn FnMut() -> Result<SketchEntityId, SketchError>,
) -> Result<(), SketchError> {
    let at_point = curves_at_points(geometry, ids);
    for group in joined_groups(&at_point) {
        let relations = group_relations(geometry, &group, &at_point)?;
        for relation in relations {
            relation.append(geometry, SketchConstraintId(next()?.0))?;
        }
    }
    Ok(())
}

fn ends_of(geometry: &Sketch2D, curve: SketchEntityId) -> Option<[SketchEntityId; 2]> {
    let line = geometry.line(curve).map(|line| line.endpoints);
    line.or_else(|_| geometry.arc(curve).map(|arc| [arc.start, arc.end]))
        .ok()
}

fn curves_at_points(geometry: &Sketch2D, ids: &[SketchEntityId]) -> AtPoint {
    let mut at_point = AtPoint::new();
    for curve in ids {
        for end in ends_of(geometry, *curve).into_iter().flatten() {
            at_point.entry(end).or_default().push(*curve);
        }
    }
    at_point
}

/// The points of each group of curves that a common end joins.
fn joined_groups(at_point: &AtPoint) -> Vec<BTreeSet<SketchEntityId>> {
    let points_of = points_on_curves(at_point);
    let mut seen = BTreeSet::new();
    let mut groups = Vec::new();
    for start in at_point.keys() {
        let mut group = BTreeSet::new();
        let mut waiting = vec![*start];
        while let Some(point) = waiting.pop() {
            if seen.insert(point) {
                group.insert(point);
                waiting.extend(at_point[&point].iter().flat_map(|curve| &points_of[curve]));
            }
        }
        groups.push(group);
    }
    groups.retain(|group| group.len() > 2);
    groups
}

fn points_on_curves(at_point: &AtPoint) -> AtPoint {
    let mut points_of = AtPoint::new();
    for (point, curves) in at_point {
        for curve in curves {
            points_of.entry(*curve).or_default().push(*point);
        }
    }
    points_of
}

fn group_relations(
    geometry: &Sketch2D,
    group: &BTreeSet<SketchEntityId>,
    at_point: &AtPoint,
) -> Result<Vec<Relation>, SketchError> {
    let mut plan = AutoDimensionPlan::default();
    for point in group {
        let curves = &at_point[point];
        for (index, first) in curves.iter().enumerate() {
            for second in &curves[index + 1..] {
                let found = relation_at(geometry, *point, [*first, *second])?;
                plan.constraints.extend(found);
            }
        }
    }
    let trial = group_geometry(geometry, group, at_point)?;
    let parameters = ParameterCollection::new(UnitsOfMeasure::default());
    Ok(keep_independent(&trial, &parameters, plan)?.constraints)
}

/// Only the curves of one group, with the identities of the sketch.
fn group_geometry(
    geometry: &Sketch2D,
    group: &BTreeSet<SketchEntityId>,
    at_point: &AtPoint,
) -> Result<Sketch2D, SketchError> {
    let mut trial = Sketch2D::default();
    for point in group {
        trial.add_defining_point(*point, geometry.point(*point)?.position)?;
    }
    let curves: BTreeSet<_> = group.iter().flat_map(|point| &at_point[point]).collect();
    for curve in curves {
        copy_curve(geometry, *curve, &mut trial)?;
    }
    Ok(trial)
}

/// The ends of the curve are in `trial` already.
fn copy_curve(
    geometry: &Sketch2D,
    curve: SketchEntityId,
    trial: &mut Sketch2D,
) -> Result<(), SketchError> {
    if let Ok(line) = geometry.line(curve) {
        return trial.add_line(curve, line.endpoints);
    }
    let arc = geometry.arc(curve)?;
    trial.add_defining_point(arc.center, geometry.point(arc.center)?.position)?;
    let ends = [arc.start, arc.end];
    trial.add_arc(curve, arc.center, ends, arc.counter_clockwise)
}

/// What two curves have at their common point: a right angle, a tangency, or nothing.
fn relation_at(
    geometry: &Sketch2D,
    point: SketchEntityId,
    [first, second]: [SketchEntityId; 2],
) -> Result<Option<Relation>, SketchError> {
    let is_line = |curve| geometry.line(curve).is_ok();
    let normal_or_way = |curve| direction_at(geometry, point, curve);
    // The radius of an arc is normal to its tangent, thus one test is sufficient for both relations.
    if !are_square(normal_or_way(first)?, normal_or_way(second)?) {
        return Ok(None);
    }
    Ok(match [is_line(first), is_line(second)] {
        [true, true] => Some(right_angle([first, second])),
        [true, false] => Some(tangent(first, second)),
        [false, true] => Some(tangent(second, first)),
        [false, false] => None,
    })
}

fn right_angle(lines: [SketchEntityId; 2]) -> Relation {
    Relation::Relation(PlanarConstraint::Lines {
        lines,
        relation: LineRelation::Perpendicular,
    })
}

fn tangent(line: SketchEntityId, curve: SketchEntityId) -> Relation {
    Relation::LineTangent { line, curve }
}

/// The way of a line, or the way from the center of an arc to `point`.
fn direction_at(
    geometry: &Sketch2D,
    point: SketchEntityId,
    curve: SketchEntityId,
) -> Result<[f64; 2], SketchError> {
    let [from, to] = match geometry.line(curve) {
        Ok(line) => line.endpoints,
        Err(_) => [geometry.arc(curve)?.center, point],
    };
    let [from, to] = [geometry.point(from)?.position, geometry.point(to)?.position];
    Ok([to[0] - from[0], to[1] - from[1]])
}

/// A drawing has rounded positions, thus the angle has the tolerance of a coincidence.
fn are_square(a: [f64; 2], b: [f64; 2]) -> bool {
    let lengths = a[0].hypot(a[1]) * b[0].hypot(b[1]);
    (a[0] * b[0] + a[1] * b[1]).abs() <= GEOMETRIC_COINCIDENCE_TOL * lengths
}
