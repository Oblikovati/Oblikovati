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
const MAJOR: [Point3; 2] = [[-2.0, 0.0, 0.0], [2.0, 0.0, 0.0]];
const HALF_AXES: [f64; 2] = [2.0, 1.0];
/// An odd number, thus one place is the middle of the sweep.
const SAMPLES: usize = 33;

/// Open the tool for an ellipse. The ends of a line are the points that the user can pick.
fn begin_ellipse(world: &mut BddWorld) {
    create_keypoint_line(world, "EllipseAxis", MAJOR[0], MAJOR[1]);
    begin(world, "Surface.KeypointCurve");
    set_open_choice(world, "Shape", "Ellipse");
}

fn make_ellipse(world: &mut BddWorld) {
    set_open_choice(world, "Ellipse Definition", "Axis Endpoints");
    for end in MAJOR {
        pick_at(world, "Points", end);
    }
    accept(world);
}

#[when("I place the two major-axis end points 40 mm apart and set the minor half-axis to 10 mm")]
fn when_create_ellipse_40x20(world: &mut BddWorld) {
    begin_ellipse(world);
    let ratio = HALF_AXES[1] / HALF_AXES[0];
    enter_text(world, "Axis Length Ratio", &ratio.to_string());
    make_ellipse(world);
}

#[given("ellipse Sweep is 180")]
fn given_ellipse_sweep_180(world: &mut BddWorld) {
    begin_ellipse(world);
    expect::field_value(world, "Sweep", "360 deg");
    enter_text(world, "Sweep", "180 deg");
}

#[when("I create an ellipse")]
fn when_create_partial_ellipse(world: &mut BddWorld) {
    make_ellipse(world);
}

/// The places of the new curve, which are all on the ellipse with the half axes.
fn ellipse_places(world: &BddWorld) -> Vec<Point3> {
    let places = edge_samples(world, &made(world), 0, SAMPLES);
    let [major, minor] = HALF_AXES;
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
    let places = ellipse_places(world);
    assert_length(&places, circumference());
    let gap = distance(places[0], places[SAMPLES - 1]);
    assert!(
        gap <= SAME_POINT_CM,
        "expected a closed curve, got {gap} cm"
    );
}

#[then("an open half-ellipse is created")]
fn then_half_ellipse(world: &mut BddWorld) {
    let places = ellipse_places(world);
    assert_length(&places, 0.5 * circumference());
    let gaps = [
        distance(places[0], MAJOR[0]),
        distance(places[SAMPLES - 1], MAJOR[1]),
    ];
    let is_open = gaps.iter().all(|gap| *gap <= SAME_POINT_CM);
    assert!(is_open, "expected the ends {MAJOR:?}, got {places:?}");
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
