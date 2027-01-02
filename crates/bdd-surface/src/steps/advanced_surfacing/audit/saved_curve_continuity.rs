// SPDX-License-Identifier: GPL-2.0-only
//! The curve continuity locators in the view and in the file (#4405).

use super::drawn_panels::{click_place, look_down_at};
use crate::{
    steps::advanced_surfacing::{
        domain_checks::create_keypoint_line,
        edit_panel::set_open_choice,
        geometry_probe::Point3,
        locator_text::{assert_browser_row, assert_label_at, count_browser_rows},
        shared::click_ui_widget,
        tool_windows::{fill_field, open_tool},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

/// The end of the first curve and the start of the second one.
const JOINT: Point3 = [0.0; 3];
/// Length in cm of each curve.
const LENGTH: f64 = 5.0;

/// The place at `along` cm on the second curve, which turns `degrees` from the first one.
fn on_second(degrees: f64, along: f64) -> Point3 {
    let (sine, cosine) = degrees.to_radians().sin_cos();
    [along * cosine, along * sine, 0.0]
}

fn add_curves(world: &mut BddWorld, degrees: f64) {
    create_keypoint_line(world, "Arriving", [-LENGTH, 0.0, 0.0], JOINT);
    create_keypoint_line(world, "Leaving", JOINT, on_second(degrees, LENGTH));
}

/// The open panel covers the left part of the view, thus the joint is to the right of the middle.
fn look_at_joint(world: &BddWorld) {
    look_down_at(world, [-3.0, 0.0, 0.0]);
}

/// Check the two curves after `choose` changed the open panel.
fn keep_check(world: &mut BddWorld, degrees: f64, choose: impl Fn(&mut BddWorld)) {
    open_tool(world, "Curve Continuity");
    choose(world);
    look_at_joint(world);
    click_place(world, [-1.5, 0.0, 0.0]);
    click_place(world, on_second(degrees, 3.0));
    click_ui_widget(world, "OK");
    assert_browser_row(world, "G0: pass");
    assert_eq!(count_browser_rows(world, "CurveContinuity"), 1);
}

fn show_tangent(world: &mut BddWorld) {
    set_open_choice(world, "Display", "Tangent");
}

#[given("two curves meeting with a 2 degree tangent break")]
fn given_break_of_two(world: &mut BddWorld) {
    add_curves(world, 2.0);
}

#[when("I check curve continuity at G1")]
fn when_check_tangent(world: &mut BddWorld) {
    keep_check(world, 2.0, show_tangent);
}

#[then("a locator at the joint reports a tangent deviation of about 2 degrees")]
fn then_break_of_two(world: &mut BddWorld) {
    look_at_joint(world);
    assert_label_at(world, "Tangent: 2 deg", JOINT);
    assert_browser_row(world, "G1: fail with 2.00 deg");
}

#[given("two curves meeting at a point with end tangents 0.5 degrees apart")]
fn given_small_break(world: &mut BddWorld) {
    add_curves(world, 0.5);
}

#[when("I run the curve continuity check")]
fn when_check_curves(world: &mut BddWorld) {
    keep_check(world, 0.5, |_| {});
}

#[then("the tangent result reports 0.5 degrees and fails the 0.1 degree threshold")]
fn then_small_break_fails(world: &mut BddWorld) {
    assert_browser_row(world, "Angle Tolerance: 0.1 deg");
    assert_browser_row(world, "G1: fail with 0.50 deg");
}

#[given(
    "a persistent curve continuity locator made with Tangency Scale 20, Curvature Scale 8 and Display Tangent"
)]
fn given_scaled_check(world: &mut BddWorld) {
    add_curves(world, 2.0);
    keep_check(world, 2.0, |world| {
        fill_field(world, "Tangency Scale", "20");
        fill_field(world, "Curvature Scale", "8");
        show_tangent(world);
    });
    assert_scaled_check(world);
}

#[then(
    "the locator is present at the joint with Tangency Scale 20, Curvature Scale 8 and Display Tangent"
)]
fn then_scaled_check(world: &mut BddWorld) {
    assert_scaled_check(world);
}

fn assert_scaled_check(world: &BddWorld) {
    look_at_joint(world);
    assert_label_at(world, "Tangent: 2 deg", JOINT);
    for row in [
        "Tangency Scale: 20",
        "Curvature Scale: 8",
        "Display: Tangent",
    ] {
        assert_browser_row(world, row);
    }
}

#[given("a persistent curve continuity locator made with a tangent tolerance of 0.1 degrees")]
fn given_tolerance(world: &mut BddWorld) {
    add_curves(world, 2.0);
    keep_check(world, 2.0, |_| {});
    assert_tolerance(world);
}

#[then("the locator reports pass or fail against a tangent tolerance of 0.1 degrees")]
fn then_tolerance(world: &mut BddWorld) {
    assert_tolerance(world);
}

fn assert_tolerance(world: &BddWorld) {
    assert_browser_row(world, "Angle Tolerance: 0.1 deg");
    assert_browser_row(world, "G1: fail with 2.00 deg");
}
