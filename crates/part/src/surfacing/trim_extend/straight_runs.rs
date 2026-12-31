// SPDX-License-Identifier: GPL-2.0-only
//! One edge for each straight part of a trim boundary (#4405).
//!
//! A cut is sampled at up to 96 places. Without this step, the cut of a flat surface with a plane
//! made an edge between each two of them, and each pick and each later feature read all of them.

/// The largest distance of a left out point from the line, as a part of the size of the boundary.
const STRAIGHT_RATIO: f64 = 1e-7; // tol:approx

/// The corners of the closed `polygon`, without the points on a straight line between two others.
///
/// # Example
/// ```ignore
/// let square = without_straight_points(&[[0.0, 0.0], [0.5, 0.0], [1.0, 0.0], [1.0, 1.0]]);
/// assert_eq!(square.len(), 3);
/// ```
pub(super) fn without_straight_points(polygon: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let tolerance = STRAIGHT_RATIO * size(polygon);
    let mut corners = corners_from_start(polygon, tolerance);
    // The start of the list can also be in the middle of a straight part.
    if let [_, second, .., last] = corners[..]
        && is_straight(polygon, last, polygon.len() + second, tolerance)
    {
        corners.remove(0);
    }
    match corners.len() < 3 {
        true => polygon.to_vec(),
        false => corners.into_iter().map(|at| polygon[at]).collect(),
    }
}

/// The places of the first point and of each corner after it.
fn corners_from_start(polygon: &[[f64; 2]], tolerance: f64) -> Vec<usize> {
    let mut corners = vec![0];
    for at in 1..polygon.len() {
        let first = corners[corners.len() - 1];
        if !is_straight(polygon, first, at + 1, tolerance) {
            corners.push(at);
        }
    }
    corners
}

/// True when the points between two places are on the line between them, and in its direction.
fn is_straight(polygon: &[[f64; 2]], first: usize, last: usize, tolerance: f64) -> bool {
    let at = |i: usize| polygon[i % polygon.len()];
    let from = |i: usize| [at(i)[0] - at(first)[0], at(i)[1] - at(first)[1]];
    let whole = from(last);
    let length = whole[0].hypot(whole[1]);
    if length <= tolerance {
        return false;
    }
    let mut reached = 0.0;
    (first + 1..last).all(|i| {
        let step = from(i);
        let aside = (whole[0] * step[1] - whole[1] * step[0]) / length;
        let along = (whole[0] * step[0] + whole[1] * step[1]) / length;
        let goes_on = along >= reached && along <= length;
        reached = along;
        aside.abs() <= tolerance && goes_on
    })
}

fn size(polygon: &[[f64; 2]]) -> f64 {
    let span = |axis: usize| {
        let ends = polygon
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), point| {
                (low.min(point[axis]), high.max(point[axis]))
            });
        ends.1 - ends.0
    };
    span(0).hypot(span(1))
}
