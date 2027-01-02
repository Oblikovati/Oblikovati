// SPDX-License-Identifier: GPL-2.0-only
//! The inner control vertices of a bridge curve between two curve ends.
use super::bridge_curve::SketchBridgeCurveEnd;

/// The longest handle of a bridge without a loop, as a part of the distance between its ends.
const LONGEST_HANDLE: f64 = 1.5;
/// A shorter handle than this part of the distance makes a corner that only looks like a curve.
const SHORTEST_HANDLE: f64 = 0.05;
/// The first leg of a bridge with six vertices, as a part of the distance between its ends.
const FIRST_LEG: f64 = 0.2;

/// The start values of a bridge with four vertices: each handle has a third of the distance.
/// Example: `short(ends)` for two collinear lines is their exact straight bridge.
pub(super) fn short(ends: [SketchBridgeCurveEnd; 2]) -> [[f64; 2]; 2] {
    let handle = length(ends) / 3.0;
    ends.map(|end| beside(end, handle, 0.0))
}

/// The start values beside fit splines that lead straight to the other curve: the handle of such an
/// adapted end covers the distance, and the other end only turns the bridge into its curve.
/// Example: `reaching(ends, [true, false])`.
pub(super) fn reaching(ends: [SketchBridgeCurveEnd; 2], adapts: [bool; 2]) -> [[f64; 2]; 2] {
    let distance = length(ends);
    let handle = |adapted: bool| match (adapts, adapted) {
        ([true, true], _) => distance / 3.0,
        (_, true) => distance,
        (_, false) => distance * FIRST_LEG,
    };
    let [first, second] = ends;
    [
        beside(first, handle(adapts[0]), 0.0),
        beside(second, handle(adapts[1]), 0.0),
    ]
}

/// The four inner vertices of a cubic spline with three equal knot spans. Each side has its own
/// two vertices, thus the tangent and the curvature at one end do not depend on the other end.
///
/// With the first leg `a` along the tangent, the curvature at the end is `w / (3 a^2)` for a
/// third vertex at the distance `w` from the tangent.
/// Example: `long(ends)` for two arcs with parallel tangents.
pub(super) fn long(ends: [SketchBridgeCurveEnd; 2]) -> [[f64; 2]; 4] {
    let longest = length(ends) * FIRST_LEG;
    let side = |end: SketchBridgeCurveEnd| {
        // A leg of a third of the radius follows the circle of curvature.
        let leg = longest.min(1.0 / (3.0 * end.curvature.abs()));
        let rise = 3.0 * end.curvature * leg * leg;
        [beside(end, leg, 0.0), beside(end, 3.0 * leg, rise)]
    };
    let [[a, b], [d, c]] = ends.map(side);
    [a, b, c, d]
}

/// True when both handles continue their curves and are not so long that the bridge has a loop.
/// Example: `is_regular(ends, short(ends))`.
pub(super) fn is_regular(ends: [SketchBridgeCurveEnd; 2], inner: [[f64; 2]; 2]) -> bool {
    let length = length(ends);
    let allowed = SHORTEST_HANDLE * length..=LONGEST_HANDLE * length;
    ends.iter()
        .zip(inner)
        .all(|(end, place)| allowed.contains(&distance(end.position, place)))
}

/// The place `along` the outward tangent of `end` and `left` of it.
fn beside(end: SketchBridgeCurveEnd, along: f64, left: f64) -> [f64; 2] {
    let [x, y] = end.outward_tangent;
    [
        end.position[0] + x * along - y * left,
        end.position[1] + y * along + x * left,
    ]
}

fn length([first, second]: [SketchBridgeCurveEnd; 2]) -> f64 {
    distance(first.position, second.position)
}

fn distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
