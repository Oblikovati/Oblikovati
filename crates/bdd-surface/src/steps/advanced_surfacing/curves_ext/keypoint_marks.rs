// SPDX-License-Identifier: GPL-2.0-only
//! The keypoints of a curve are places that a click can select. Each check draws a line between
//! the clicked places, and reads the ends of that line from the model (#4405).

use crate::{
    steps::advanced_surfacing::{
        geometry_probe::{Point3, SAME_POINT_CM, distance, edge_poles, edge_samples, minus},
        shared::list_model_features,
        tool_picks::{accept, begin, made, pick_at},
    },
    world::BddWorld,
};

/// An odd number, thus one place is the middle of a symmetric curve.
const SAMPLES: usize = 33;
const QUARTER: f64 = std::f64::consts::FRAC_PI_2;

/// A place on the curve is `centre + cos(angle) * start + sin(angle) * side`.
struct Turn {
    centre: Point3,
    start: Point3,
    side: Point3,
}

impl Turn {
    fn at(&self, angle: f64) -> Point3 {
        let (sin, cos) = angle.sin_cos();
        std::array::from_fn(|axis| {
            self.centre[axis] + cos * self.start[axis] + sin * self.side[axis]
        })
    }
}

/// The name of the curve that the scenario made last.
fn newest_curve(world: &BddWorld) -> String {
    let features = list_model_features(world);
    features.last().expect("a curve in the model").name.clone()
}

fn newest_samples(world: &BddWorld) -> Vec<Point3> {
    edge_samples(world, &newest_curve(world), 0, SAMPLES)
}

/// The centre of the circle through three places in the XY plane.
pub(super) fn circle_centre([a, b, c]: [Point3; 3]) -> Point3 {
    let ([bx, by, _], [cx, cy, _]) = (minus(b, a), minus(c, a));
    let twice = 2.0 * (bx * cy - by * cx);
    assert!(twice.abs() > 1e-9, "places on one line: {a:?} {b:?} {c:?}");
    let (b2, c2) = (bx * bx + by * by, cx * cx + cy * cy);
    let (x, y) = ((cy * b2 - by * c2) / twice, (bx * c2 - cx * b2) / twice);
    [a[0] + x, a[1] + y, a[2]]
}

/// The turn of a round curve in the XY plane. The first samples give the direction of the turn.
fn turn_of(samples: &[Point3]) -> Turn {
    let centre = circle_centre([samples[0], samples[SAMPLES / 4], samples[SAMPLES / 2]]);
    let (start, next) = (minus(samples[0], centre), minus(samples[1], centre));
    let side = (start[0] * next[1] - start[1] * next[0]).signum();
    Turn {
        centre,
        start,
        side: [-side * start[1], side * start[0], 0.0],
    }
}

/// The turn of a half ellipse: its centre is between its ends, and its middle is at a quarter.
fn half_ellipse_turn(samples: &[Point3]) -> Turn {
    let (first, last) = (samples[0], samples[SAMPLES - 1]);
    let centre = std::array::from_fn(|axis| (first[axis] + last[axis]) / 2.0);
    Turn {
        centre,
        start: minus(first, centre),
        side: minus(samples[SAMPLES / 2], centre),
    }
}

/// Click each place of `clicked` in the point selection of a new line. The line has its ends at
/// the two places `ends`, thus each other click selected nothing.
fn assert_line_between(world: &mut BddWorld, clicked: &[Point3], ends: [Point3; 2]) {
    begin(world, "Surface.KeypointLines");
    for place in clicked {
        pick_at(world, "Points", *place);
    }
    accept(world);
    let poles = edge_poles(world, &made(world), 0);
    let gaps = [
        distance(poles[0], ends[0]),
        distance(poles[poles.len() - 1], ends[1]),
    ];
    let is_same = poles.len() == 2 && gaps.iter().all(|gap| *gap <= SAME_POINT_CM);
    assert!(
        is_same,
        "clicked {clicked:?}: expected the line {ends:?}, got {poles:?}"
    );
}

fn assert_keypoints(world: &mut BddWorld, places: [Point3; 2]) {
    assert_line_between(world, &places, places);
}

/// The curve has a keypoint at its centre, start, end and, for an arc, its middle.
///
/// # Example
/// `assert_round_keypoints(world, "the arc has keypoints at its centre, start, end and middle");`
pub(in crate::steps::advanced_surfacing) fn assert_round_keypoints(
    world: &mut BddWorld,
    step: &str,
) {
    let samples = newest_samples(world);
    let (start, end) = (samples[0], samples[SAMPLES - 1]);
    if step.starts_with("the ellipse") {
        let turn = half_ellipse_turn(&samples);
        assert_keypoints(world, [turn.centre, start]);
        return assert_keypoints(world, [start, end]);
    }
    let turn = turn_of(&samples);
    assert_keypoints(world, [turn.centre, start]);
    if step.starts_with("the arc") {
        // The arc is symmetric, thus the middle sample is the middle of the sweep.
        assert_keypoints(world, [end, samples[SAMPLES / 2]]);
    }
}

/// The first round curve of the model, because the checks before this one drew lines.
fn first_turn(world: &BddWorld) -> Turn {
    let features = list_model_features(world);
    let name = features.first().expect("a curve").name.clone();
    let of = |name: &str| edge_samples(world, name, 0, SAMPLES);
    let samples = of(&name);
    // The axis line of an ellipse is before the ellipse.
    if edge_poles(world, &name, 0).len() == 2 {
        return half_ellipse_turn(&of(&features[1].name));
    }
    turn_of(&samples)
}

/// The curve has a keypoint at each quarter of a turn in `quarters`.
///
/// # Example
/// `assert_quarter_keypoints(world, &[1, 2]);`
pub(in crate::steps::advanced_surfacing) fn assert_quarter_keypoints(
    world: &mut BddWorld,
    quarters: &[u8],
) {
    let turn = first_turn(world);
    for quarter in quarters {
        let at = turn.at(f64::from(*quarter) * QUARTER);
        assert_keypoints(world, [turn.centre, at]);
    }
}

/// A click at three quarters of a turn selects nothing.
///
/// # Example
/// `assert_no_late_keypoint(world);`
pub(in crate::steps::advanced_surfacing) fn assert_no_late_keypoint(world: &mut BddWorld) {
    let turn = first_turn(world);
    let known = [turn.centre, turn.at(0.0)];
    let late = turn.at(3.0 * QUARTER);
    assert_line_between(world, &[late, known[0], known[1]], known);
}

/// The ends and the middle of the line are keypoints, and the places between them are not.
///
/// # Example
/// `assert_line_keypoints(world);`
pub(in crate::steps::advanced_surfacing) fn assert_line_keypoints(world: &mut BddWorld) {
    let samples = newest_samples(world);
    let at = |eighth: usize| samples[eighth * (SAMPLES - 1) / 8];
    let (start, middle, end) = (at(0), at(4), at(8));
    let clicked = [at(2), start, at(3), at(5), at(6), middle];
    assert_line_between(world, &clicked, [start, middle]);
    assert_keypoints(world, [middle, end]);
}

/// The last line of the check before this one starts at the middle keypoint.
///
/// # Example
/// `assert_middle_keypoint(world, [1.0, 0.0, 0.0]);`
pub(in crate::steps::advanced_surfacing) fn assert_middle_keypoint(
    world: &BddWorld,
    wanted: Point3,
) {
    let poles = edge_poles(world, &newest_curve(world), 0);
    let gap = distance(poles[0], wanted);
    assert!(
        gap <= SAME_POINT_CM,
        "expected {wanted:?}, got {:?}",
        poles[0]
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_clockwise_arc_turns_clockwise() {
        let at = |step: usize| {
            let (sin, cos) = (-0.1 * step as f64).sin_cos();
            [3.0 + 2.0 * cos, 1.0 + 2.0 * sin, 0.0]
        };
        let samples: Vec<Point3> = (0..SAMPLES).map(at).collect();
        let quarter = turn_of(&samples).at(QUARTER);
        assert!(distance(quarter, [3.0, -1.0, 0.0]) < 1e-9, "{quarter:?}");
    }

    #[test]
    fn a_half_ellipse_has_its_middle_at_a_quarter() {
        let at = |step: usize| {
            let angle = std::f64::consts::PI * step as f64 / (SAMPLES - 1) as f64;
            [2.0 * angle.cos(), angle.sin(), 0.0]
        };
        let samples: Vec<Point3> = (0..SAMPLES).map(at).collect();
        let late = half_ellipse_turn(&samples).at(3.0 * QUARTER);
        assert!(distance(late, [0.0, -1.0, 0.0]) < 1e-9, "{late:?}");
    }
}
