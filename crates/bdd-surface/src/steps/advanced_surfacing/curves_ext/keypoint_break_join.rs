// SPDX-License-Identifier: GPL-2.0-only
//! Break and join of keypoint curves with Detach and Attach (#4405).

use crate::{
    steps::{
        advanced_surfacing::{
            assertions::live_bodies,
            domain_checks::{create_keypoint_arc, create_keypoint_line},
            edit_panel::set_open_choice,
            geometry_probe::{Point3, SAME_POINT_CM, body_edges, distance},
            shared::{add_named_feature, click_ui_widget},
            tool_picks::{accept, assert_nothing_made, begin, pick_edge_near},
        },
        drawing::panel_fields::enter_text,
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

/// The two lines have the same length, thus their common point is the middle of the length.
const PLACES: [Point3; 3] = [[0.0; 3], [10.0, 0.0, 0.0], [16.0, 8.0, 0.0]];

const ARC_RADIUS: f64 = 1.0;
const SAME_ANGLE_DEG: f64 = 1e-3;

fn create_two_lines(world: &mut BddWorld, gap: f64) {
    create_keypoint_line(world, "KpFirst", PLACES[0], PLACES[1]);
    let start = [PLACES[1][0], PLACES[1][1] + gap, 0.0];
    create_keypoint_line(world, "KpSecond", start, PLACES[2]);
}

#[given("two keypoint lines that meet end to end")]
fn given_lines_that_meet(world: &mut BddWorld) {
    create_two_lines(world, 0.0);
}

#[given("two lines whose ends are 0.5 mm apart")]
fn given_lines_with_gap(world: &mut BddWorld) {
    create_two_lines(world, 0.05);
}

#[given("a single keypoint polyline")]
fn given_polyline(world: &mut BddWorld) {
    let args = json!({ "points": PLACES, "degree": 1 });
    add_named_feature(world, "cvCurve", args, "KpPolyline");
}

#[when("I join them")]
fn when_join(world: &mut BddWorld) {
    begin(world, "Attach");
    pick_edge_near(world, "Curves", [5.0, 0.0, 0.0]);
    pick_edge_near(world, "Curves", [13.0, 4.0, 0.0]);
    set_open_choice(world, "Type", "Connect");
    click_ui_widget(world, "OK");
}

/// Detach measures its parameter along the length of the curve.
#[when("I break it at an interior keypoint")]
fn when_break(world: &mut BddWorld) {
    break_in_middle(world, [5.0, 0.0, 0.0]);
}

fn break_in_middle(world: &mut BddWorld, on_curve: Point3) {
    begin(world, "Detach");
    pick_edge_near(world, "Curve", on_curve);
    enter_text(world, "Parameter", "0.5");
    accept(world);
}

#[given("a keypoint arc of radius 10 mm with a sweep of 120 degrees")]
fn given_arc(world: &mut BddWorld) {
    create_keypoint_arc(world, "KpArc", [0.0, 60.0, 120.0].map(on_arc));
}

/// The pick is not at the place of the break.
#[when("I break it at its middle keypoint")]
fn when_break_arc(world: &mut BddWorld) {
    break_in_middle(world, on_arc(30.0));
}

/// The place on the arc at an angle in degrees.
fn on_arc(angle: f64) -> Point3 {
    let (sin, cos) = angle.to_radians().sin_cos();
    [ARC_RADIUS * cos, ARC_RADIUS * sin, 0.0]
}

/// Nine places on each curve in the model.
fn live_curves(world: &BddWorld) -> Vec<Vec<Point3>> {
    let bodies = live_bodies(world).into_iter();
    bodies.flat_map(|body| body_edges(world, body, 9)).collect()
}

/// The ends of each curve in the model, with the lower X first.
fn live_ends(world: &BddWorld) -> Vec<[Point3; 2]> {
    let curves = live_curves(world).into_iter();
    let mut ends: Vec<_> = curves
        .map(|places| ordered([places[0], places[8]]))
        .collect();
    ends.sort_by(|a, b| a[0][0].total_cmp(&b[0][0]));
    ends
}

fn ordered([a, b]: [Point3; 2]) -> [Point3; 2] {
    if a[0] <= b[0] { [a, b] } else { [b, a] }
}

fn assert_curves(world: &BddWorld, wanted: &[[Point3; 2]]) {
    let found = live_ends(world);
    let is_same = |(a, b): (&[Point3; 2], &[Point3; 2])| {
        a.iter()
            .zip(b)
            .all(|(a, b)| distance(*a, *b) <= SAME_POINT_CM)
    };
    let all = found.len() == wanted.len() && found.iter().zip(wanted).all(is_same);
    assert!(
        all,
        "expected curves with the ends {wanted:?}, got {found:?}"
    );
}

#[then("one curve replaces the two")]
fn then_one_curve(world: &mut BddWorld) {
    expect::dialog_open(world, false);
    assert_curves(world, &[[PLACES[0], PLACES[2]]]);
}

#[then("two separate curves remain")]
fn then_two_curves(world: &mut BddWorld) {
    let [start, middle, end] = PLACES;
    assert_curves(world, &[[start, middle], [middle, end]]);
}

/// The start, middle, and end angle in degrees of each part of the arc.
fn part_angles(world: &BddWorld) -> Vec<[f64; 3]> {
    let angle = |at: &Point3| at[1].atan2(at[0]).to_degrees();
    let curves = live_curves(world).into_iter();
    let mut parts: Vec<_> = curves
        .map(|places| [0, 4, 8].map(|index| angle(&places[index])))
        .collect();
    parts.sort_by(|a, b| a[1].total_cmp(&b[1]));
    parts
}

#[then(
    "there are two keypoint arcs of radius 10 mm with the same centre, each with a sweep of 60 degrees"
)]
fn then_two_arcs(world: &mut BddWorld) {
    let curves = live_curves(world);
    let off = |at: &Point3| (at[0].hypot(at[1]) - ARC_RADIUS).abs().max(at[2].abs());
    let is_exact = curves.iter().flatten().all(|at| off(at) <= SAME_POINT_CM);
    assert!(is_exact, "expected places on the arc, got {curves:?}");
    let sweeps: Vec<_> = part_angles(world)
        .iter()
        .map(|part| (part[2] - part[0]).abs())
        .collect();
    let is_half = sweeps.iter().all(|it| (it - 60.0).abs() <= SAME_ANGLE_DEG);
    assert!(
        sweeps.len() == 2 && is_half,
        "expected two sweeps of 60 degrees, got {sweeps:?}"
    );
}

#[then("each part has its own start, end and middle keypoints")]
fn then_parts_have_keypoints(world: &mut BddWorld) {
    let parts = part_angles(world);
    let wanted = [[0.0, 30.0, 60.0], [60.0, 90.0, 120.0]];
    let is_same = |(part, wanted): (&[f64; 3], &[f64; 3])| {
        let [low, high] = [part[0].min(part[2]), part[0].max(part[2])];
        let gaps = [low - wanted[0], part[1] - wanted[1], high - wanted[2]];
        gaps.iter().all(|gap| gap.abs() <= SAME_ANGLE_DEG)
    };
    let all = parts.len() == 2 && parts.iter().zip(&wanted).all(is_same);
    assert!(all, "expected the angles {wanted:?}, got {parts:?}");
}

/// The panel tells the reason and stays open, and both lines stay in the model.
#[then("the join is refused")]
fn then_join_refused(world: &mut BddWorld) {
    expect::status(world, &["gap exceeds Position"]);
    expect::dialog_open(world, true);
    assert_nothing_made(world);
    assert_eq!(live_ends(world).len(), 2, "both lines stay");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ends_of_a_curve_have_one_order() {
        let [start, middle, _] = PLACES;
        assert_eq!(ordered([middle, start]), [start, middle]);
        assert_eq!(ordered([start, middle]), [start, middle]);
    }
}
