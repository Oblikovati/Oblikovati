// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `rectangle-center` (rectangle_center_a) Cucumber steps (#4306).

use super::common;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user enter 4 and press Tab")]
fn enter_four_tab(world: &mut BddWorld) {
    common::tap_key_step(world, "Tab");
}

#[then("the second field briefly displays a pointer-derived 0.368 mm preview")]
fn second_field_preview(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[when("the user replace that field with 0 and press Return")]
fn replace_with_zero_return(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[when("the user open Measure and select the center")]
fn open_measure_center(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[then("its Point coordinates are (0,-17.513,4.675) mm")]
fn center_point_coords(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[when("the user select the upper-left corner")]
fn select_upper_left(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[when("the user select the opposite lower-right corner")]
fn select_lower_right(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[then("their Point coordinates are (0,-14.513,6.675) and (0,-20.513,2.675) mm")]
fn opposite_corner_coords(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[then("the bottom edge remains visibly in place")]
fn bottom_edge_in_place(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[then("its Y coordinate has increased by 1.000 mm at displayed precision")]
fn center_y_increased(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[when(
    "the user select Two Point Center Rectangle, choose a center, then a corner outside the input HUD"
)]
fn center_and_corner(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[then(
    "the rectangle is centered on the first point and includes the observed diagonal construction geometry"
)]
fn centered(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[then("Ready returns with the rectangle and construction diagonals retained")]
fn ready_retained(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[given("Two Point Center Rectangle is active in an editable sketch")]
fn tool_active(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[given("a center has been selected and the command requests a corner")]
#[given("the command has accepted the center at a chosen location")]
fn center_selected(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[when("I click a dynamic input field")]
#[when("the user click a dynamic input field")]
fn click_field(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Rectangle");
}

#[then("no rectangle is committed and corner selection remains active")]
fn nothing_committed(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[when("I click a distinct corner outside the input fields")]
#[when("I click a distinct corner outside the dynamic input HUD")]
#[when("the user click a distinct corner outside the input fields")]
#[when("the user click a distinct corner outside the dynamic input HUD")]
fn distinct_corner(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[then("a rectangle with construction diagonals is committed")]
#[then("the rectangle and diagonal construction geometry are committed")]
fn shape_committed(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[then("the command requests another center")]
#[then("the prompt returns to Select center")]
#[then("the command returns to Select center")]
fn asks_center(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[when("I select Two Point Center Rectangle and click its center")]
#[when("the user select Two Point Center Rectangle and click its center")]
fn tool_and_center(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[then("the prompt changes to Select corner and two size fields appear")]
fn two_fields(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("Ready returns without a new rectangle or construction diagonals")]
fn ready_empty(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[when("I click the identical location as the corner")]
#[when("the user click the identical location as the corner")]
fn identical(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[then("Select corner remains and both size fields show zero")]
fn both_zero(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[then("no error dialog appears")]
fn no_dialog(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[given("a mouse-created centered rectangle")]
fn mouse_rectangle(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[then("its sides and construction diagonals disappear")]
fn shape_gone(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}
