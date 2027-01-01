// SPDX-License-Identifier: GPL-2.0-only
//! The parts of a polyline and of a chain of lines and arcs. Each part is a curve of its own, and
//! has its ends in common with the parts beside it (#4405).
use super::drag::{Arrival, arrival, side_of, tangent_arc_middle};
use crate::{
    tolerances::CONFUSION_TOL,
    vec3::{add, dist, dot, scale, sub},
};

/// The points of one part: two for a line, three for an arc.
pub(super) type Part = Vec<[f64; 3]>;

/// The lines between the points; a closed polyline comes back to its first point.
pub(super) fn polyline(points: &[[f64; 3]], is_closed: bool) -> Result<Vec<Part>, String> {
    let least = if is_closed { 3 } else { 2 };
    if points.len() < least {
        let count = points.len();
        return Err(format!("{count} points: expected {least} or more"));
    }
    let back = is_closed.then(|| points[0]);
    let path: Vec<[f64; 3]> = points.iter().copied().chain(back).collect();
    let lines = path.windows(2).map(|ends| {
        arrival(ends[0], ends[1])?;
        Ok(ends.to_vec())
    });
    lines.collect()
}

/// A line to the second point, then an arc, a line, and so on. Each part continues the direction of
/// the part before it.
pub(super) fn line_arc(points: &[[f64; 3]]) -> Result<Vec<Part>, String> {
    let [first, second, rest @ ..] = points else {
        return Err(format!("{} points: expected 2 or more", points.len()));
    };
    let mut direction = arrival(*first, *second)?;
    let mut parts = vec![vec![*first, *second]];
    let mut from = *second;
    for (index, to) in rest.iter().enumerate() {
        let part = match index % 2 {
            0 => tangent_part(from, direction, *to)?,
            _ => tangent_line(from, direction, *to)?,
        };
        direction = leaving(&part, direction);
        from = part[part.len() - 1];
        parts.push(part);
    }
    Ok(parts)
}

/// An arc, or a line to a point that is straight ahead.
fn tangent_part(from: [f64; 3], direction: Arrival, to: [f64; 3]) -> Result<Part, String> {
    match side_of(sub(to, from), direction) {
        Some(_) => Ok(vec![from, tangent_arc_middle(from, direction, to)?, to]),
        None => tangent_line(from, direction, to),
    }
}

/// The line ends at the place on its direction that is nearest to the point.
fn tangent_line(from: [f64; 3], direction: Arrival, to: [f64; 3]) -> Result<Part, String> {
    let length = dot(sub(to, from), direction);
    if length <= CONFUSION_TOL {
        return Err(format!("Cannot fold back from {from:?} to {to:?} cm"));
    }
    Ok(vec![from, add(from, scale(direction, length))])
}

/// The direction at the end of a part. The chord of an arc has the same angle with both ends.
fn leaving(part: &Part, direction: Arrival) -> Arrival {
    let [start, .., end] = part.as_slice() else {
        return direction;
    };
    let chord = sub(*end, *start);
    let twice = 2.0 * dot(chord, direction) / dist(*end, *start).powi(2);
    sub(scale(chord, twice), direction)
}

#[cfg(test)]
#[path = "chain_tests.rs"]
mod tests;
