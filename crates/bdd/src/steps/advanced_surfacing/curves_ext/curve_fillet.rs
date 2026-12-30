// SPDX-License-Identifier: GPL-2.0-only
//! Curve Fillet through its panel, with checks of the round and of the two lines (#4405).

use crate::{
    steps::{
        advanced_surfacing::{
            assertions::live_bodies,
            audit::reopened_surfaces::edit_last_feature,
            curves::{FILLET_LINE_A, FILLET_LINE_B},
            domain_checks::create_keypoint_line,
            edit_panel::{close_with, set_open_choice},
            geometry_probe::{Point3, SAME_POINT_CM, body_edges, distance, edge_samples},
            shared::create_cv_curve,
            tool_picks::{accept, begin, made, pick_edge_near},
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const TOOL: &str = "Curve Fillet";
const CIRCULAR: (&str, &str) = ("Section Type", "G1 Circular");
const TRIM_OFF: (&str, &str) = ("Trim Type", "Off");
const TRIM_BOTH: (&str, &str) = ("Trim Type", "Both Curves");
/// The lines meet at (10, 0, 0) cm. A round of 5 mm touches them 5 mm from there.
const RADIUS_CM: f64 = 0.5;
const CENTRE: Point3 = [9.5, 0.5, 0.0];
const TOUCHES: [Point3; 2] = [[9.5, 0.0, 0.0], [10.0, 0.5, 0.0]];
const FAR_ENDS: [Point3; 2] = [[0.0, 0.0, 0.0], [10.0, 10.0, 0.0]];
const POINTS: usize = 9;

type Ends = [Point3; 2];

#[given("two intersecting lines are present")]
#[given("Section Type G1 Circular and radius 5 mm")]
fn given_two_intersecting_lines(world: &mut BddWorld) {
    create_cv_curve(world, "LineA", &FILLET_LINE_A);
    create_cv_curve(world, "LineB", &FILLET_LINE_B);
}

/// Pick both lines, set the options, and accept the panel with its radius of 5 mm.
fn fillet_lines(world: &mut BddWorld, picks: Ends, options: &[(&str, &str)]) {
    begin(world, TOOL);
    pick_edge_near(world, "Curve", picks[0]);
    pick_edge_near(world, "Second Curve", picks[1]);
    expect::field_value(world, "Center radius", "5 mm");
    for (field, option) in options {
        set_open_choice(world, field, option);
    }
    accept(world);
}

fn fillet_corner(world: &mut BddWorld, options: &[(&str, &str)]) {
    fillet_lines(world, [FILLET_LINE_A[1], FILLET_LINE_B[2]], options);
}

#[when("I create a curve fillet of radius 5 mm between them with trimming on")]
fn when_fillet_and_trim(world: &mut BddWorld) {
    fillet_corner(world, &[CIRCULAR, TRIM_BOTH]);
}

#[when("I fillet two intersecting lines")]
fn when_fillet(world: &mut BddWorld) {
    fillet_corner(world, &[CIRCULAR]);
}

#[when("I create a curve fillet between them with Trim Type Off")]
fn when_fillet_without_trim(world: &mut BddWorld) {
    fillet_corner(world, &[TRIM_OFF]);
}

#[given("an accepted curve fillet between two intersecting lines that trimmed both lines")]
fn given_trimmed_fillet(world: &mut BddWorld) {
    given_two_intersecting_lines(world);
    when_fillet_and_trim(world);
    assert_lines_end_at_round(world);
}

#[given("an accepted curve fillet whose Fillet Plane is given by the direction Z")]
fn given_fillet_with_plane(world: &mut BddWorld) {
    create_keypoint_line(world, "PlaneLineA", [0.0; 3], [5.0, 0.0, 0.0]);
    create_keypoint_line(world, "PlaneLineB", [0.0; 3], [0.0, 5.0, 0.0]);
    let picks = [[2.5, 0.0, 0.0], [0.0, 2.5, 0.0]];
    fillet_lines(world, picks, &[("Fillet Plane", "Z")]);
}

#[when("I choose Edit Feature, set Trim Type to Off and accept")]
fn when_set_trim_off(world: &mut BddWorld) {
    edit_last_feature(world);
    set_open_choice(world, TRIM_OFF.0, TRIM_OFF.1);
    close_with(world, "OK");
}

#[then("a circular arc of radius 5 mm tangent to both lines is created")]
#[then("the fillet is a circular arc of radius 5 mm")]
#[then("one fillet curve is created")]
fn then_round_touches_lines(world: &mut BddWorld) {
    let name = made(world);
    let round = edge_samples(world, &name, 0, POINTS);
    for at in &round {
        let gap = (distance(*at, CENTRE) - RADIUS_CM).abs();
        assert!(gap <= SAME_POINT_CM, "{name}: {at:?} is {gap} cm off");
    }
    // A circle around CENTRE is tangent to both lines at these two places.
    let ends = [round[0], round[POINTS - 1]];
    assert!(same_ends(ends, TOUCHES), "{name}: ends {ends:?}");
}

#[then("the lines are trimmed to the arc's end points")]
fn then_lines_end_at_round(world: &mut BddWorld) {
    assert_lines_end_at_round(world);
}

fn assert_lines_end_at_round(world: &BddWorld) {
    let line = |at: usize| [FAR_ENDS[at], TOUCHES[at]];
    assert_curves(world, &[TOUCHES, line(0), line(1)]);
}

#[then("both lines have the same end points as before")]
#[then("both lines have the end points they had before the fillet")]
fn then_lines_are_whole(world: &mut BddWorld) {
    let line = |points: [Point3; 4]| [points[0], points[3]];
    assert_curves(world, &[TOUCHES, line(FILLET_LINE_A), line(FILLET_LINE_B)]);
}

#[then("Fillet Plane shows the direction Z and not Automatic")]
fn then_plane_is_z(world: &mut BddWorld) {
    expect::field_value(world, "Fillet Plane", "Z");
}

/// The part has a curve with each of these pairs of end points, and it has no other curve.
fn assert_curves(world: &BddWorld, expected: &[Ends]) {
    let bodies = live_bodies(world).into_iter();
    let edges = bodies.flat_map(|body| body_edges(world, body, 2));
    let found: Vec<Ends> = edges.map(|points| [points[0], points[1]]).collect();
    let has = |wanted: &Ends| found.iter().any(|ends| same_ends(*ends, *wanted));
    assert!(
        found.len() == expected.len() && expected.iter().all(has),
        "expected curves with the ends {expected:?}, got {found:?}"
    );
}

fn same_ends(a: Ends, b: Ends) -> bool {
    let near = |i: usize, j: usize| distance(a[i], b[j]) <= SAME_POINT_CM;
    (near(0, 0) && near(1, 1)) || (near(0, 1) && near(1, 0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ends_are_the_same_in_both_directions() {
        let [a, b] = TOUCHES;
        assert!(same_ends([a, b], [b, a]));
        assert!(!same_ends([a, b], [a, CENTRE]));
    }
}
