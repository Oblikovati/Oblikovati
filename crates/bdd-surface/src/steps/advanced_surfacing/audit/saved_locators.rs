// SPDX-License-Identifier: GPL-2.0-only
//! Locators that measure keep their geometry, their place, and their options in the file (#4405).

use super::{collections::add_flat_patch, drawn_panels::look_down_at};
use crate::{
    steps::advanced_surfacing::{
        domain_checks::{create_keypoint_arc, create_keypoint_circle, create_keypoint_line},
        edit_panel::set_open_choice,
        eval_ext2::locators::{add_points, click_places, measure},
        geometry_probe::{Point3, edge_samples, edit_arguments},
        locator_text::{DEGREES, MM, assert_label_at, assert_label_count, assert_value_shown},
        shared::{click_ui_widget, start_named_tool},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

const ARC: &str = "MeasuredArc";
const CIRCLE: &str = "MeasuredCircle";
const SURFACE: &str = "MeasuredPanel";
/// The name that the steps of an unsaved distance locator give to its two points.
const POINTS: &str = "ConstructionPoints";
const SIDES: [&str; 2] = ["AngleSideA", "AngleSideB"];
/// The ends in cm of a line of 50 mm that has a length of 30 mm in the view from the top.
const RISING: [Point3; 2] = [[0.0; 3], [3.0, 0.0, 4.0]];
/// The two ends in cm of an angle of 68.9 degrees at the origin, that is square from the top.
const RISING_ANGLE: [Point3; 3] = [[4.0, 0.0, 3.0], [0.0; 3], [0.0, 4.0, 3.0]];
const SQUARE: [Point3; 3] = [[4.0, 0.0, 0.0], [0.0; 3], [0.0, 4.0, 0.0]];
/// The point is 5 mm above the surface, and the foot point is below it.
pub(super) const REFERENCE: Point3 = [5.0, 5.0, 0.5];
pub(super) const FOOT: Point3 = [5.0, 5.0, 0.0];
/// Target in cm of a camera that is 5 cm above a curve, because a label is found only by its
/// distance in pixels from the measured place.
const CLOSE_VIEW_CM: f64 = -35.0;

/// The start, the middle, and the end of a semicircle.
fn semicircle(radius: f64) -> [Point3; 3] {
    [[radius, 0.0, 0.0], [0.0, radius, 0.0], [-radius, 0.0, 0.0]]
}

/// The label with `mm` is at the place `at`, and not at a different place of the same curve.
fn assert_length_at(world: &mut BddWorld, expected: f64, at: Point3) {
    assert_value_shown(world, expected, MM);
    look_down_at(world, [at[0], at[1], CLOSE_VIEW_CM]);
    assert_label_at(world, "mm", at);
}

/// Measure `places` with the list `mode` at Projected, and with the prefix if the tool has one.
fn measure_projected(world: &mut BddWorld, tool: &str, mode: &str, places: &[Point3]) {
    start_named_tool(world, tool);
    set_open_choice(world, mode, "Projected");
    if tool != "Closest Point" {
        click_ui_widget(world, "Show Prefix");
    }
    click_places(world, places);
    click_ui_widget(world, "OK");
}

#[given("a distance locator between two construction points 50 mm apart")]
pub(super) fn given_distance_locator(world: &mut BddWorld) {
    let ends = [[0.0; 3], [5.0, 0.0, 0.0]];
    create_keypoint_line(world, POINTS, ends[0], ends[1]);
    measure(world, "Measure Distance", &ends);
    click_ui_widget(world, "OK");
}

#[given("a distance locator created with Length set to Projected and Show Prefix on")]
fn given_projected_distance(world: &mut BddWorld) {
    create_keypoint_line(world, POINTS, RISING[0], RISING[1]);
    measure_projected(world, "Measure Distance", "Length", &RISING);
}

#[then("the locator displays 50 mm")]
fn then_locator_displays_50(world: &mut BddWorld) {
    assert_value_shown(world, 50.0, MM);
}

#[then("the locator still reports the projected length with its prefix")]
fn then_projected_length_with_prefix(world: &mut BddWorld) {
    assert_value_shown(world, 30.0, MM);
    assert_label_count(world, "Distance: 30 mm", 1);
}

#[given("a radius locator at the middle of an arc of radius 10 mm")]
pub(super) fn given_radius_locator(world: &mut BddWorld) {
    let places = semicircle(1.0);
    create_keypoint_arc(world, ARC, places);
    measure(world, "Measure Radius", &places[1..2]);
}

#[when("I scale the arc to radius 20 mm")]
fn when_scale_arc(world: &mut BddWorld) {
    edit_arguments(world, ARC, &json!({ "points": semicircle(2.0) }));
}

#[then(regex = r"^the locator displays (10|20) mm at the middle of the arc$")]
fn then_radius_at_middle(world: &mut BddWorld, radius: f64) {
    assert_length_at(world, radius, [0.0, radius / 10.0, 0.0]);
}

/// A place on the circle away from its start.
fn on_circle(world: &BddWorld) -> Point3 {
    edge_samples(world, CIRCLE, 0, 11)[3]
}

#[given("a diameter locator on a circle of radius 10 mm")]
fn given_diameter_locator(world: &mut BddWorld) {
    create_keypoint_circle(world, CIRCLE, "10 mm");
    let place = on_circle(world);
    measure(world, "Measure Diameter", &[place]);
}

#[then("the locator displays 20 mm on the same circle")]
fn then_diameter_on_circle(world: &mut BddWorld) {
    let place = on_circle(world);
    assert_length_at(world, 20.0, place);
}

/// The API cannot move a Work Point, thus the three points are the ends of two lines.
fn create_angle_sides(world: &mut BddWorld, [first, vertex, second]: [Point3; 3]) {
    create_keypoint_line(world, SIDES[0], vertex, first);
    create_keypoint_line(world, SIDES[1], vertex, second);
}

#[given("an angle locator on three construction points that displays 90 degrees")]
pub(super) fn given_angle_locator(world: &mut BddWorld) {
    create_angle_sides(world, SQUARE);
    measure(world, "Measure Angle", &SQUARE);
    assert_value_shown(world, 90.0, DEGREES);
    click_ui_widget(world, "OK");
}

#[given("an angle locator created with Angle set to Projected and Show Prefix on")]
fn given_projected_angle(world: &mut BddWorld) {
    create_angle_sides(world, RISING_ANGLE);
    measure_projected(world, "Measure Angle", "Angle", &RISING_ANGLE);
}

#[then("the locator displays 90 degrees")]
fn then_locator_displays_90(world: &mut BddWorld) {
    assert_value_shown(world, 90.0, DEGREES);
}

#[then("moving one of the points updates the displayed angle")]
fn then_moved_point_changes_angle(world: &mut BddWorld) {
    let ends = json!({ "points": [[0.0, 0.0, 0.0], [4.0, 4.0, 0.0]] });
    edit_arguments(world, SIDES[1], &ends);
    assert_value_shown(world, 45.0, DEGREES);
}

#[then("the locator still reports the projected angle with its prefix")]
fn then_projected_angle_with_prefix(world: &mut BddWorld) {
    assert_value_shown(world, 90.0, DEGREES);
    assert_label_count(world, "Angle: 90", 1);
}

#[given("a closest-point locator between a reference point and a surface that displays 5 mm")]
fn given_closest_point_locator(world: &mut BddWorld) {
    add_flat_patch(world, SURFACE, [0.0, 10.0], [0.0, 10.0]);
    add_points(world, &[REFERENCE]);
    measure(world, "Closest Point", &[REFERENCE, [2.0, 5.0, 0.0]]);
    assert_value_shown(world, 5.0, MM);
    click_ui_widget(world, "OK");
}

#[then("the locator displays 5 mm and marks the same foot point")]
fn then_closest_point_is_kept(world: &mut BddWorld) {
    assert_length_at(world, 5.0, FOOT);
}

/// The nearest place of the line is its start, 50 mm away and 30 mm away from the top.
#[given("a closest-point locator created with Length set to Projected")]
fn given_projected_closest_point(world: &mut BddWorld) {
    let line = [[3.0, 0.0, 0.0], [8.0, 0.0, 0.0]];
    create_keypoint_line(world, POINTS, line[0], line[1]);
    let source = [0.0, 0.0, 4.0];
    add_points(world, &[source]);
    measure_projected(world, "Closest Point", "Length", &[source, [6.0, 0.0, 0.0]]);
}

#[then("the locator still reports the projected length")]
fn then_projected_length(world: &mut BddWorld) {
    assert_value_shown(world, 30.0, MM);
}
