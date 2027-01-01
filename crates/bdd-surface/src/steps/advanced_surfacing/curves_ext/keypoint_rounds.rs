// SPDX-License-Identifier: GPL-2.0-only
//! Arcs and circles from the live keypoint tools, measured in the model (#4405).

use super::{
    keypoint_chains::type_places, keypoint_marks::circle_centre, keypoints::assert_continues,
};
use crate::{
    steps::{
        advanced_surfacing::{
            audit::drawn_panels::{look_down_at, pixel_of},
            domain_checks::create_keypoint_line,
            geometry_probe::{
                Point3, SAME_POINT_CM, distance, edge_poles, edge_samples, edit_arguments,
            },
            shared::submit_line,
            tool_picks::{accept, begin, made, pick_at},
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

const LINE: &str = "KpLine1";
const LINE_ENDS: [Point3; 2] = [[0.0; 3], [10.0, 0.0, 0.0]];
/// Ends and middle in mm of the arc through three points.
const THREE: [[i32; 2]; 3] = [[0, 0], [100, 50], [200, 0]];
/// The open panel covers the left part of the view.
const BESIDE_PANEL_CM: f64 = 7.0;
/// An odd number, thus one place is the middle of the curve.
const SAMPLES: usize = 33;

fn open_arc(world: &mut BddWorld, mode: &str) {
    begin(world, "Surface.KeypointArc");
    let chosen = world.click_widget_with_role(mode, "radio button");
    chosen.unwrap_or_else(|cause| panic!("the mode {mode:?}: {cause}"));
    expect::radio_chosen(world, mode);
}

#[given("a keypoint line is present")]
fn given_keypoint_line(world: &mut BddWorld) {
    create_keypoint_line(world, LINE, LINE_ENDS[0], LINE_ENDS[1]);
}

#[given("two picked points 20 mm apart")]
fn given_two_points(world: &mut BddWorld) {
    open_arc(world, "Arc (two point)");
    type_places(world, &[[0, 0], [20, 0]]);
}

#[when("I create a three-point arc through three placed points")]
fn when_three_point_arc(world: &mut BddWorld) {
    open_arc(world, "Arc (three point)");
    type_places(world, &THREE);
    accept(world);
}

#[when("I create an arc tangent to the line's end")]
fn when_tangent_arc(world: &mut BddWorld) {
    open_arc(world, "Arc Tangent to Curve");
    pick_at(world, "Points", LINE_ENDS[1]);
    type_places(world, &[[200, 100]]);
    accept(world);
}

/// The pointer stays above the two points while the number goes to the tool.
#[when("I type radius 15 with the cursor above the chord")]
fn when_radius_with_cursor_above(world: &mut BddWorld) {
    let above = [1.0, 2.0, 0.0];
    look_down_at(world, [above[0] - BESIDE_PANEL_CM, above[1], 0.0]);
    let pixel = pixel_of(world, above);
    let hovered = world.hover_at(pixel);
    hovered.unwrap_or_else(|cause| panic!("the pointer at {pixel:?}: {cause}"));
    submit_line(world, "15");
    accept(world);
}

#[when("I place a centre point and then a point 10 mm away")]
fn when_centre_and_place(world: &mut BddWorld) {
    begin(world, "Surface.KeypointCircle");
    type_places(world, &[[0, 0], [10, 0]]);
    accept(world);
}

#[when(regex = r#"^I place a circle centre and type "(d \d+)"$"#)]
fn when_centre_and_diameter(world: &mut BddWorld, typed: String) {
    begin(world, "Surface.KeypointCircle");
    type_places(world, &[[0, 0]]);
    submit_line(world, &typed);
    accept(world);
}

/// Places on the new curve, after a check that all of them have the distance `radius` from the
/// centre. Gives the centre also.
fn round_places(world: &BddWorld, radius: f64) -> (Vec<Point3>, Point3) {
    let places = edge_samples(world, &made(world), 0, SAMPLES);
    let quarters = [0, 1, 2].map(|part| places[part * (SAMPLES - 1) / 4]);
    let centre = circle_centre(quarters);
    for place in &places {
        let found = distance(*place, centre);
        assert!(
            (found - radius).abs() <= SAME_POINT_CM,
            "expected a radius of {radius} cm, got {found} at {place:?}"
        );
    }
    (places, centre)
}

fn assert_through(places: &[Point3], wanted: [Point3; 3]) {
    let found = [0, 1, 2].map(|half| places[half * (SAMPLES - 1) / 2]);
    let is_same = |(a, b): (&Point3, &Point3)| distance(*a, *b) <= SAME_POINT_CM;
    let all = found.iter().zip(&wanted).all(is_same);
    assert!(all, "expected the arc through {wanted:?}, got {found:?}");
}

/// The points are symmetric, thus the second one is the middle of the arc.
#[then("a circular arc passes through all three points")]
fn then_arc_through_points(world: &mut BddWorld) {
    let (places, _) = round_places(world, 12.5);
    let wanted = THREE.map(|[x, y]| [f64::from(x) / 10.0, f64::from(y) / 10.0, 0.0]);
    assert_through(&places, wanted);
}

#[then("the arc starts at the line's end and is tangent to it")]
fn then_arc_continues_line(world: &mut BddWorld) {
    let (places, _) = round_places(world, 10.0);
    let gap = distance(places[0], LINE_ENDS[1]);
    assert!(
        gap <= SAME_POINT_CM,
        "the arc starts {gap} cm from the line"
    );
    let arc = edge_poles(world, &made(world), 0);
    assert_continues(&edge_poles(world, LINE, 0), &arc);
}

#[then("the arc bulges above the chord")]
fn then_arc_above_chord(world: &mut BddWorld) {
    let (places, _) = round_places(world, 1.5);
    let height = 1.5 - (1.5_f64.powi(2) - 1.0).sqrt();
    assert_through(&places, [[0.0; 3], [1.0, height, 0.0], [2.0, 0.0, 0.0]]);
}

/// A full circle about the origin.
fn assert_circle(world: &BddWorld, radius: f64) {
    let (places, centre) = round_places(world, radius);
    let gaps = [
        distance(centre, [0.0; 3]),
        distance(places[0], places[SAMPLES - 1]),
    ];
    assert!(
        gaps.iter().all(|gap| *gap <= SAME_POINT_CM),
        "expected a closed circle about the origin, got the gaps {gaps:?} cm"
    );
}

#[then("a keypoint circle of radius 10 mm is created with editable keypoints")]
fn then_editable_circle(world: &mut BddWorld) {
    assert_circle(world, 1.0);
    let circle = made(world);
    edit_arguments(world, &circle, &json!({ "points": [[3, 1, 0]] }));
    let (_, centre) = round_places(world, 1.0);
    let gap = distance(centre, [3.0, 1.0, 0.0]);
    assert!(gap <= SAME_POINT_CM, "the centre is at {centre:?} cm");
}

#[then("a circle of radius 10 mm is created")]
fn then_circle(world: &mut BddWorld) {
    assert_circle(world, 1.0);
}
