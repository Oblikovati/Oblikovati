// SPDX-License-Identifier: GPL-2.0-only
//! Split a projection where it goes from the front to the back of the shape (#4405).
//!
//! On a closed surface the section of the sweep is one loop. At the outline of the shape, as the
//! projection sees it, the loop turns back below the source, and there it starts the other side.

use crate::{
    surfacing::{
        NurbsCurve3D, align_rebuild::curve_edit::detach_curve_at,
        curves_math::join_nurbs_curves_exact,
    },
    tolerances::{DIRECTION_TOL, GEOMETRIC_COINCIDENCE_TOL},
    vec3,
};

const STEPS_FOR_EACH_SPAN: usize = 16;
/// After this number of halves, an interval is as small as the numbers permit.
const HALVES: usize = 60;

/// The parts of `curve`, each on one side of the shape for a projection along the unit vector
/// `direction`.
pub(super) fn split_at_outline(
    curve: NurbsCurve3D,
    direction: [f64; 3],
) -> Result<Vec<NurbsCurve3D>, String> {
    let places = outline_places(&curve, direction);
    let is_one_side_at_start = is_closed(&curve) && !turns_at_start(&curve, direction);
    let mut parts = Vec::new();
    let mut rest = curve;
    for place in places {
        let (part, after) = detach_curve_at(&rest, place)?;
        parts.push(part);
        rest = after;
    }
    parts.push(rest);
    if is_one_side_at_start && parts.len() > 2 {
        join_ends(&mut parts)?;
    }
    Ok(parts)
}

/// The start of a loop is a place in the middle of one side.
fn join_ends(parts: &mut Vec<NurbsCurve3D>) -> Result<(), String> {
    let last = parts.pop().ok_or("projection: expected parts of a loop")?;
    let (joined, _) = join_nurbs_curves_exact(&[last, parts[0].clone()])?;
    parts[0] = joined;
    Ok(())
}

fn is_closed(curve: &NurbsCurve3D) -> bool {
    let (start, end) = curve.domain();
    vec3::dist(curve.eval(start), curve.eval(end)) <= GEOMETRIC_COINCIDENCE_TOL
}

fn turns_at_start(curve: &NurbsCurve3D, direction: [f64; 3]) -> bool {
    let (start, end) = curve.domain();
    let ends = [start, end].map(|at| travel(curve, at, direction));
    matches!(ends, [Some(a), Some(b)] if vec3::dot(a, b) < 0.0) || ends.contains(&None)
}

/// The movement of the curve across `direction`, thus along the source. It has no value where the
/// curve goes along `direction`.
fn travel(curve: &NurbsCurve3D, at: f64, direction: [f64; 3]) -> Option<[f64; 3]> {
    let tangent = curve.derivatives(at, 1)[1];
    let along = vec3::scale(direction, vec3::dot(tangent, direction));
    let across = vec3::sub(tangent, along);
    (vec3::norm(across) > DIRECTION_TOL * vec3::norm(tangent)).then_some(across)
}

fn outline_places(curve: &NurbsCurve3D, direction: [f64; 3]) -> Vec<f64> {
    let (start, end) = curve.domain();
    let steps = STEPS_FOR_EACH_SPAN * curve.control_points.len();
    let at = |step: usize| start + (end - start) * step as f64 / steps as f64;
    let moves =
        (0..=steps).filter_map(|step| Some((at(step), travel(curve, at(step), direction)?)));
    let moves: Vec<(f64, [f64; 3])> = moves.collect();
    let turns = moves
        .windows(2)
        .filter(|pair| vec3::dot(pair[0].1, pair[1].1) < 0.0);
    turns
        .map(|pair| turn_between(curve, direction, pair[0], pair[1].0))
        .collect()
}

/// The place after `low` and before `high` where the movement changes to the opposite.
fn turn_between(
    curve: &NurbsCurve3D,
    direction: [f64; 3],
    (mut low, before): (f64, [f64; 3]),
    mut high: f64,
) -> f64 {
    for _ in 0..HALVES {
        let middle = 0.5 * (low + high);
        match travel(curve, middle, direction) {
            Some(now) if vec3::dot(now, before) > 0.0 => low = middle,
            Some(_) => high = middle,
            None => return middle,
        }
    }
    0.5 * (low + high)
}

#[cfg(test)]
#[path = "curve_projection_sides_tests.rs"]
mod tests;
