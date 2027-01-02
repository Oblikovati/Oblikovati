// SPDX-License-Identifier: GPL-2.0-only
//! The rows of the locators in the browser, and their labels, stay in the file (#4405).

use super::{
    collections::add_flat_patch,
    drawn_panels::look_down_at,
    notes::{recall, remember},
    saved_locators::{
        FOOT, REFERENCE, given_angle_locator, given_distance_locator, given_radius_locator,
    },
};
use crate::{
    steps::{
        advanced_surfacing::{
            domain_checks::create_keypoint_line,
            eval_ext1::locators::{NOTED_AT, add_annotation},
            eval_ext2::locators::{add_points, measure},
            geometry_probe::Point3,
            label_drag::{assert_label_dragged, assert_leader, drag_label},
            locator_text::{
                MM, assert_label_at, assert_no_label_at, assert_row_at, assert_value_shown,
                row_places,
            },
            shared::click_ui_widget,
            tool_windows::enter,
        },
        expect,
        shell::live_controls::nodes,
    },
    world::BddWorld,
};
use cucumber::{given, then};
use oblikovati_bdd_core::steps::assembly::helpers::right_click_browser_row;

const TEXT: &str = "datum A";
const ON_SURFACE: &str = "Point-on-Surface Locator";
/// The ends in cm on a line and on a surface.
const MIXED_ENDS: [Point3; 2] = [[4.0, -2.0, 0.0], [4.0, 5.0, 0.0]];
/// The label and the measured place in cm of the locators whose label a step drags.
const DISTANCE: (&str, Point3) = ("50 mm", [2.5, 0.0, 0.0]);
const RADIUS: (&str, Point3) = ("10 mm", [0.0, 1.0, 0.0]);
const ANGLE: (&str, Point3) = ("90 deg", [0.0; 3]);
/// The label that a step dragged.
const DRAGGED: &str = "dragged-locator";
/// The distance in the middle of two curves that are 0.5 mm apart.
pub(super) const DEVIATION: (&str, Point3) = ("0.5 mm", [5.0, 0.0, 0.025]);
const LABELS: [(&str, Point3); 4] = [DISTANCE, RADIUS, ANGLE, DEVIATION];

/// The place of the camera when the steps measure. The same view after the file is open again
/// gives the same pixels.
fn look_as_before(world: &BddWorld) {
    look_down_at(world, [-3.0, 0.0, 0.0]);
}

#[given("a distance locator from a point on a curve to a point on a surface")]
fn given_distance_between_curve_and_surface(world: &mut BddWorld) {
    add_flat_patch(world, "LocatedSurface", [0.0, 10.0], [0.0, 10.0]);
    create_keypoint_line(world, "LocatedCurve", [0.0, -2.0, 0.0], [10.0, -2.0, 0.0]);
    measure(world, "Measure Distance", &MIXED_ENDS);
    click_ui_widget(world, "OK");
}

#[then(
    "the document lists a point-on-curve locator and a point-on-surface locator at the two ends"
)]
fn then_two_ends_are_listed(world: &mut BddWorld) {
    assert_row_at(world, "Point-on-Curve Locator", MIXED_ENDS[0]);
    assert_row_at(world, ON_SURFACE, MIXED_ENDS[1]);
}

#[given("a distance locator renamed to \"wheelbase\"")]
fn given_renamed_distance(world: &mut BddWorld) {
    given_distance_locator(world);
    right_click_browser_row(world, "Distance1");
    enter(world, "Rename", "wheelbase");
    expect::browser_rows(world, &["wheelbase"], true);
}

#[then("the locator is listed as \"wheelbase\"")]
fn then_listed_as_wheelbase(world: &mut BddWorld) {
    expect::browser_rows(world, &["wheelbase"], true);
    expect::browser_rows(world, &["Distance1"], false);
}

#[given("a reference point above a surface")]
fn given_reference_above_surface(world: &mut BddWorld) {
    add_flat_patch(world, "MeasuredPanel", [0.0, 10.0], [0.0, 10.0]);
    add_points(world, &[REFERENCE]);
}

#[then("the document lists a point locator at the reference point")]
fn then_reference_is_listed(world: &mut BddWorld) {
    assert_row_at(world, "Point Locator", REFERENCE);
}

#[then("it lists a point-on-surface locator at the foot point")]
fn then_foot_is_listed(world: &mut BddWorld) {
    assert_row_at(world, ON_SURFACE, FOOT);
}

#[then("it lists a distance locator between the two points")]
fn then_distance_is_listed(world: &mut BddWorld) {
    expect::browser_rows(world, &["Distance: 5 mm"], true);
}

/// Drag the label of one of the `LABELS`, and keep which one it is.
pub(super) fn drag_measured(world: &mut BddWorld, label: (&str, Point3)) {
    let index = LABELS.iter().position(|it| *it == label);
    let index = index.expect("a label of the list");
    let (words, at) = label;
    drag_label(world, words, at);
    remember(world, DRAGGED, &[index as f64]);
}

#[given("a distance locator whose label was dragged aside")]
fn given_dragged_distance(world: &mut BddWorld) {
    given_distance_locator(world);
    drag_measured(world, DISTANCE);
}

#[given("a radius locator whose label was dragged aside")]
fn given_dragged_radius(world: &mut BddWorld) {
    given_radius_locator(world);
    drag_measured(world, RADIUS);
}

#[given("an angle locator whose label was dragged aside")]
fn given_dragged_angle(world: &mut BddWorld) {
    given_angle_locator(world);
    drag_measured(world, ANGLE);
}

#[then("the label is at the dragged position")]
fn then_label_at_dragged_position(world: &mut BddWorld) {
    let (words, at) = LABELS[recall(world, DRAGGED)[0] as usize];
    look_as_before(world);
    assert_label_dragged(world, words, at);
}

#[then("the label is at the dragged position and the measured value is unchanged")]
fn then_dragged_label_has_same_value(world: &mut BddWorld) {
    then_label_at_dragged_position(world);
    assert_value_shown(world, 50.0, MM);
}

#[given("an annotation reading \"datum A\" anchored at a point on a surface")]
fn given_annotation(world: &mut BddWorld) {
    add_annotation(world);
    assert_row_at(world, ON_SURFACE, NOTED_AT);
    let places = row_places(&nodes(world), ON_SURFACE);
    remember(world, TEXT, &places[0]);
}

#[then("the annotation reads \"datum A\" and its leader starts at the same point")]
fn then_annotation_is_kept(world: &mut BddWorld) {
    assert_row_at(world, ON_SURFACE, NOTED_AT);
    let places = row_places(&nodes(world), ON_SURFACE);
    assert_eq!(
        places,
        [recall(world, TEXT)],
        "the place in mm of the leader"
    );
    look_as_before(world);
    assert_label_at(world, TEXT, NOTED_AT);
    assert_leader(world, NOTED_AT, [16, -16]);
}

#[given("an annotation whose label was dragged away from its anchor")]
fn given_dragged_annotation(world: &mut BddWorld) {
    add_annotation(world);
    drag_label(world, TEXT, NOTED_AT);
}

#[then("the label is at the same distance from the anchor as before")]
fn then_annotation_at_same_distance(world: &mut BddWorld) {
    look_as_before(world);
    assert_label_dragged(world, TEXT, NOTED_AT);
}

/// Hide the locator `name` with the menu of its row.
fn hide_locator(world: &mut BddWorld, name: &str) {
    right_click_browser_row(world, name);
    click_ui_widget(world, "Visibility");
}

#[given("an annotation that I have hidden")]
fn given_hidden_annotation(world: &mut BddWorld) {
    add_annotation(world);
    hide_locator(world, "Annotation1");
    assert_no_label_at(world, TEXT, NOTED_AT);
}

#[then("the annotation is still hidden and still listed among the locators")]
fn then_annotation_is_hidden(world: &mut BddWorld) {
    expect::browser_rows(world, &["Annotation1", TEXT], true);
    look_as_before(world);
    assert_no_label_at(world, TEXT, NOTED_AT);
}

#[given("a distance measurement that I have made invisible")]
fn given_hidden_distance(world: &mut BddWorld) {
    given_distance_locator(world);
    hide_locator(world, "Distance1");
    assert_no_label_at(world, DISTANCE.0, DISTANCE.1);
}

#[then("the measurement is not drawn")]
fn then_measurement_is_not_drawn(world: &mut BddWorld) {
    expect::browser_rows(world, &["Distance1"], true);
    look_as_before(world);
    assert_no_label_at(world, DISTANCE.0, DISTANCE.1);
}
