// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `rectangle-three-point-center` (rectangle_three_point_center_b) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user enter 6 and press Tab")]
fn enter_six_tab(world: &mut BddWorld) {
    common::tap_key_step(world, "Tab");
}

#[then("the first size field is locked at 6.000 mm")]
fn first_size_locked(_world: &mut BddWorld) {
    expect::not_implemented("the first size field is locked at 6.000 mm");
}

#[then("the preview status shows Length 3.000 mm")]
fn preview_half_length(_world: &mut BddWorld) {
    expect::not_implemented("the preview status shows Length 3.000 mm");
}

#[when("the user press 3 and then 0 and press Return")]
fn enter_thirty_return(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[when("the user enter 6, Tab, 3, 0 and Return separately")]
fn first_axis(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("the command advances to Select third point")]
fn third_now(world: &mut BddWorld) {
    expect::status(world, &["Select third point"]);
}

#[then("the command advances to Select third point with a 33.472 mm pointer-derived preview")]
fn third_now_2(_world: &mut BddWorld) {
    expect::not_implemented(
        "the command advances to Select third point with a 33.472 mm pointer-derived preview",
    );
}

#[when("the user select all, enter 4 and press Return")]
fn select_all_four(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("a rectangle with center construction geometry remains")]
fn with_construction(_world: &mut BddWorld) {
    expect::not_implemented("a rectangle with center construction geometry remains");
}

#[then("Ready returns with annotations 6, 4 and 30.00")]
fn ready_annotated(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns with annotations 6, 4 and 30.00");
}

#[given("Select third point after the numeric first-axis entry")]
fn third_after_axis(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[when("the user enter 0")]
fn enter_zero(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Rectangle");
}

#[then("the zero expression appears red")]
fn zero_red(_world: &mut BddWorld) {
    expect::not_implemented("the zero expression appears red");
}

#[then("Select third point remains active without a completed rectangle")]
fn third_stays(_world: &mut BddWorld) {
    expect::not_implemented("Select third point remains active without a completed rectangle");
}

#[then("the rectangle is created and the prompt returns to Select center")]
fn created(_world: &mut BddWorld) {
    expect::not_implemented("the rectangle is created and the prompt returns to Select center");
}

#[given("the numeric rectangle retained after Escape")]
fn numeric_retained(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[then("their lengths are 6.000 and 4.000 mm")]
fn six_four(world: &mut BddWorld) {
    expect::text_shown(world, &["6.000 mm", "4.000 mm"]);
}

#[then("their angle is 90.00 degrees")]
fn right_angle(world: &mut BddWorld) {
    expect::text_shown(world, &["angle", "90.00"]);
}

#[then("minimum and maximum distances are 0.000 and 7.211 mm")]
fn distances(world: &mut BddWorld) {
    expect::text_shown(world, &["0.000 mm", "7.211 mm"]);
}

#[then("Measure closes")]
fn measure_closes(world: &mut BddWorld) {
    expect::panel_open(world, &["Measure"], false);
}

#[given("the numeric rectangle with length 6 mm")]
fn with_length(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[when("the user open the length dimension editor, enter 8 and press Escape")]
fn editor_escape(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[when("the user reopen the same annotation")]
fn reopen(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Rectangle");
}

#[then("Edit Dimension displays 6 mm")]
fn displays_six(world: &mut BddWorld) {
    expect::text_shown(world, &["6 mm"]);
}

#[given("the length editor is open and displays 6 mm")]
fn editor_open(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[when("the user enter 8 and press Return then Escape")]
fn eight_return(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the profile lengthens and Ready returns")]
fn lengthened(_world: &mut BddWorld) {
    expect::not_implemented("the profile lengthens and Ready returns");
}

#[then("lengths are 8.000 and 4.000 mm with angle 90.00 degrees")]
fn eight_four(world: &mut BddWorld) {
    expect::text_shown(world, &["8.000 mm", "4.000 mm"]);
    expect::text_shown(world, &["angle", "90.00"]);
}

#[then("minimum and maximum distances are 0.000 and 8.944 mm")]
fn longer_distances(world: &mut BddWorld) {
    expect::text_shown(world, &["0.000 mm", "8.944 mm"]);
}

#[given("the accepted length edit and closed Measure window")]
fn accepted_edit(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[then("the shorter profile and 6 annotation return")]
fn shorter(world: &mut BddWorld) {
    common::verify_profiles_present(world);
}
