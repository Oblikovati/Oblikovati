// SPDX-License-Identifier: GPL-2.0-only
//! The ellipse of Keypoint Curve through its panel, measured in the live model (#4405).

use crate::{
    steps::{
        advanced_surfacing::{
            domain_checks::create_keypoint_line,
            edit_panel::set_open_choice,
            geometry_probe::{Point3, SAME_POINT_CM, distance, edge_samples},
            tool_picks::{accept, begin, made, pick_at},
        },
        drawing::panel_fields::enter_text,
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

/// Ends of the major axis in cm.
const MAJOR: [Point3; 2] = major_ends(HALF_AXES);
const HALF_AXES: [f64; 2] = [2.0, 1.0];
/// Half axes in cm of the ellipse that is saved.
const SAVED_AXES: [f64; 2] = [5.0, 3.0];
/// An odd number, thus one place is the middle of the sweep.
const SAMPLES: usize = 33;

const fn major_ends([major, _]: [f64; 2]) -> [Point3; 2] {
    [[-major, 0.0, 0.0], [major, 0.0, 0.0]]
}

/// Open the tool for an ellipse. The ends of a line are the points that the user can pick.
fn begin_ellipse(world: &mut BddWorld, [start, end]: [Point3; 2]) {
    create_keypoint_line(world, "EllipseAxis", start, end);
    begin(world, "Surface.KeypointCurve");
    set_open_choice(world, "Shape", "Ellipse");
}

fn make_ellipse(world: &mut BddWorld, ends: [Point3; 2]) {
    set_open_choice(world, "Ellipse Definition", "Axis Endpoints");
    for end in ends {
        pick_at(world, "Points", end);
    }
    accept(world);
}

#[when("I place the two major-axis end points 40 mm apart and set the minor half-axis to 10 mm")]
fn when_create_ellipse_40x20(world: &mut BddWorld) {
    make_full_ellipse(world, HALF_AXES);
}

fn make_full_ellipse(world: &mut BddWorld, axes: [f64; 2]) {
    begin_ellipse(world, major_ends(axes));
    enter_text(world, "Axis Length Ratio", &(axes[1] / axes[0]).to_string());
    make_ellipse(world, major_ends(axes));
}

#[given("a full keypoint ellipse with half axes 50 mm and 30 mm")]
fn given_full_ellipse(world: &mut BddWorld) {
    make_full_ellipse(world, SAVED_AXES);
    assert_quarter_points(world);
}

#[given("ellipse Sweep is 180")]
fn given_ellipse_sweep_180(world: &mut BddWorld) {
    begin_ellipse(world, MAJOR);
    expect::field_value(world, "Sweep", "360 deg");
    enter_text(world, "Sweep", "180 deg");
}

#[when("I create an ellipse")]
fn when_create_partial_ellipse(world: &mut BddWorld) {
    make_ellipse(world, MAJOR);
}

/// The places of the new curve, which are all on the ellipse with the half axes about the origin.
fn ellipse_places(world: &BddWorld, [major, minor]: [f64; 2]) -> Vec<Point3> {
    let places = edge_samples(world, &made(world), 0, SAMPLES);
    let is_on = |[x, y, z]: &Point3| {
        let sum = (x / major).powi(2) + (y / minor).powi(2);
        (sum - 1.0).abs() <= 1e-6 && z.abs() <= SAME_POINT_CM
    };
    assert!(places.iter().all(is_on), "not on the ellipse: {places:?}");
    places
}

/// Length in cm of the lines between the places.
fn length_of(places: &[Point3]) -> f64 {
    places
        .windows(2)
        .map(|pair| distance(pair[0], pair[1]))
        .sum()
}

/// Circumference in cm of the ellipse, from the first formula of Ramanujan.
fn circumference() -> f64 {
    let [a, b] = HALF_AXES;
    std::f64::consts::PI * (3.0 * (a + b) - ((3.0 * a + b) * (a + 3.0 * b)).sqrt())
}

fn assert_length(places: &[Point3], wanted: f64) {
    let length = length_of(places);
    let gap = (length / wanted - 1.0).abs();
    assert!(
        gap < 0.01,
        "expected a length of {wanted} cm, got {length} cm"
    );
}

#[then("an ellipse with a 40 mm major axis and 20 mm minor axis is created")]
fn then_full_ellipse(world: &mut BddWorld) {
    let places = ellipse_places(world, HALF_AXES);
    assert_length(&places, circumference());
    let gap = distance(places[0], places[SAMPLES - 1]);
    assert!(
        gap <= SAME_POINT_CM,
        "expected a closed curve, got {gap} cm"
    );
}

#[then("an open half-ellipse is created")]
fn then_half_ellipse(world: &mut BddWorld) {
    let places = ellipse_places(world, HALF_AXES);
    assert_length(&places, 0.5 * circumference());
    let gaps = [
        distance(places[0], MAJOR[0]),
        distance(places[SAMPLES - 1], MAJOR[1]),
    ];
    let is_open = gaps.iter().all(|gap| *gap <= SAME_POINT_CM);
    assert!(is_open, "expected the ends {MAJOR:?}, got {places:?}");
}

#[then("the ellipse reports half axes 50 mm and 30 mm and the same centre and plane")]
fn then_same_ellipse(world: &mut BddWorld) {
    let _ = ellipse_places(world, SAVED_AXES);
}

/// The saved ellipse starts at one end of its major axis and has a keypoint at each quarter turn.
///
/// # Example
/// `assert_quarter_points(world);`
pub(in crate::steps::advanced_surfacing) fn assert_quarter_points(world: &BddWorld) {
    let places = ellipse_places(world, SAVED_AXES);
    let [major, minor] = SAVED_AXES;
    let [start, end] = major_ends(SAVED_AXES);
    let read = [0, 1, 2, 3, 4].map(|quarter| places[quarter * (SAMPLES - 1) / 4]);
    let side = read[1][1].signum() * minor;
    let wanted = [start, [0.0, side, 0.0], end, [0.0, -side, 0.0], start];
    let is_same = read
        .iter()
        .zip(&wanted)
        .all(|(a, b)| distance(*a, *b) <= SAME_POINT_CM);
    assert!(
        is_same,
        "half axes {major} and {minor} cm: expected the keypoints {wanted:?}, got {read:?}"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_circumference_agrees_with_the_length_of_many_lines() {
        let at = |step: usize| {
            let (sin, cos) = (std::f64::consts::TAU * step as f64 / 32.0).sin_cos();
            [HALF_AXES[0] * cos, HALF_AXES[1] * sin, 0.0]
        };
        let places: Vec<Point3> = (0..=32).map(at).collect();
        assert_length(&places, circumference());
    }
}
