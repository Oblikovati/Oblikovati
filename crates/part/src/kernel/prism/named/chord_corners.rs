// SPDX-License-Identifier: GPL-2.0-only
//! The corners that a row of points needs to stay in a distance from its curve (#4405).

/// The first and the last point, and each point that is necessary because the lines between the
/// corners are then not more than `tolerance` from all points. The corners are points of the row,
/// thus two curves that meet still have one common end.
pub(super) fn chord_corners(points: &[[f64; 2]], tolerance: f64) -> Vec<[f64; 2]> {
    let Some(last) = points.len().checked_sub(1) else {
        return Vec::new();
    };
    let mut is_corner = vec![false; points.len()];
    (is_corner[0], is_corner[last]) = (true, true);
    let mut open = vec![(0, last)];
    while let Some((start, end)) = open.pop() {
        let Some((corner, distance)) = farthest(points, start, end) else {
            continue;
        };
        if distance > tolerance {
            is_corner[corner] = true;
            open.extend([(start, corner), (corner, end)]);
        }
    }
    let kept = points.iter().zip(is_corner).filter(|(_, kept)| *kept);
    kept.map(|(at, _)| *at).collect()
}

/// The point between `start` and `end` that is farthest from the line between them. The first one
/// wins when two have the same distance.
fn farthest(points: &[[f64; 2]], start: usize, end: usize) -> Option<(usize, f64)> {
    let inner = start + 1..end;
    let far = inner.map(|at| (at, to_segment(points[at], [points[start], points[end]])));
    far.reduce(|best, next| if next.1 > best.1 { next } else { best })
}

fn to_segment(at: [f64; 2], [start, end]: [[f64; 2]; 2]) -> f64 {
    let along = [end[0] - start[0], end[1] - start[1]];
    let offset = [at[0] - start[0], at[1] - start[1]];
    let square = along[0] * along[0] + along[1] * along[1];
    // A closed curve starts and ends at one point.
    let part = match square > 0.0 {
        true => ((offset[0] * along[0] + offset[1] * along[1]) / square).clamp(0.0, 1.0),
        false => 0.0,
    };
    (offset[0] - part * along[0]).hypot(offset[1] - part * along[1])
}

#[cfg(test)]
#[path = "chord_corners_tests.rs"]
mod tests;
