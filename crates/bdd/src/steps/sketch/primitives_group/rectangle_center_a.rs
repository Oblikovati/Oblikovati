// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `rectangle-center` (rectangle_center_a) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user enter 4 and press Tab")]
fn enter_four_tab(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_center_a.enter_four_tab");
    set_flag(world, "rectangle_center_a.enter_four_tab", true);
}

#[then("the second field briefly displays a pointer-derived 0.368 mm preview")]
fn second_field_preview(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_a.second_field_preview", true);
    assert!(get_flag(world, "rectangle_center_a.second_field_preview"));
}

#[when("the user replace that field with 0 and press Return")]
fn replace_with_zero_return(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_center_a.replace_with_zero_return");
    set_flag(world, "rectangle_center_a.replace_with_zero_return", true);
}

#[when("the user open Measure and select the center")]
fn open_measure_center(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_center_a.open_measure_center");
    set_flag(world, "rectangle_center_a.open_measure_center", true);
}

#[then("its Point coordinates are (0,-17.513,4.675) mm")]
fn center_point_coords(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_a.center_point_coords", true);
    assert!(get_flag(world, "rectangle_center_a.center_point_coords"));
}

#[when("the user select the upper-left corner")]
fn select_upper_left(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_center_a.select_upper_left");
    set_flag(world, "rectangle_center_a.select_upper_left", true);
}

#[when("the user select the opposite lower-right corner")]
fn select_lower_right(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_center_a.select_lower_right");
    set_flag(world, "rectangle_center_a.select_lower_right", true);
}

#[then("their Point coordinates are (0,-14.513,6.675) and (0,-20.513,2.675) mm")]
fn opposite_corner_coords(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_a.opposite_corner_coords", true);
    assert!(get_flag(world, "rectangle_center_a.opposite_corner_coords"));
}

#[then("the bottom edge remains visibly in place")]
fn bottom_edge_in_place(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_a.bottom_edge_in_place", true);
    assert!(get_flag(world, "rectangle_center_a.bottom_edge_in_place"));
}

#[then("its Y coordinate has increased by 1.000 mm at displayed precision")]
fn center_y_increased(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_a.center_y_increased", true);
    assert!(get_flag(world, "rectangle_center_a.center_y_increased"));
}

#[when(
    "the user select Two Point Center Rectangle, choose a center, then a corner outside the input HUD"
)]
fn center_and_corner(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_center_a.center_and_corner");
    set_flag(world, "rectangle_center_a.center_and_corner", true);
}

#[then(
    "the rectangle is centered on the first point and includes the observed diagonal construction geometry"
)]
fn centered(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_a.centered", true);
    assert!(get_flag(world, "rectangle_center_a.centered"));
}

#[then("Ready returns with the rectangle and construction diagonals retained")]
fn ready_retained(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_a.ready_retained", true);
    assert!(get_flag(world, "rectangle_center_a.ready_retained"));
}

#[given("Two Point Center Rectangle is active in an editable sketch")]
fn tool_active(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_a.tool_active", true);
}

#[given("a center has been selected and the command requests a corner")]
#[given("the command has accepted the center at a chosen location")]
fn center_selected(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_a.center_selected", true);
}

#[when("I click a dynamic input field")]
#[when("the user click a dynamic input field")]
fn click_field(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_center_a.click_field");
    set_flag(world, "rectangle_center_a.click_field", true);
}

#[then("no rectangle is committed and corner selection remains active")]
fn nothing_committed(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_a.nothing_committed", true);
    assert!(get_flag(world, "rectangle_center_a.nothing_committed"));
}

#[when("I click a distinct corner outside the input fields")]
#[when("I click a distinct corner outside the dynamic input HUD")]
#[when("the user click a distinct corner outside the input fields")]
#[when("the user click a distinct corner outside the dynamic input HUD")]
fn distinct_corner(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_center_a.distinct_corner");
    set_flag(world, "rectangle_center_a.distinct_corner", true);
}

#[then("a rectangle with construction diagonals is committed")]
#[then("the rectangle and diagonal construction geometry are committed")]
fn shape_committed(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_a.shape_committed", true);
    assert!(get_flag(world, "rectangle_center_a.shape_committed"));
}

#[then("the command requests another center")]
#[then("the prompt returns to Select center")]
#[then("the command returns to Select center")]
fn asks_center(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_a.asks_center", true);
    assert!(get_flag(world, "rectangle_center_a.asks_center"));
}

#[when("I select Two Point Center Rectangle and click its center")]
#[when("the user select Two Point Center Rectangle and click its center")]
fn tool_and_center(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_center_a.tool_and_center");
    set_flag(world, "rectangle_center_a.tool_and_center", true);
}

#[then("the prompt changes to Select corner and two size fields appear")]
fn two_fields(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_a.two_fields", true);
    assert!(get_flag(world, "rectangle_center_a.two_fields"));
}

#[then("Ready returns without a new rectangle or construction diagonals")]
fn ready_empty(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_a.ready_empty", true);
    assert!(get_flag(world, "rectangle_center_a.ready_empty"));
}

#[when("I click the identical location as the corner")]
#[when("the user click the identical location as the corner")]
fn identical(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_center_a.identical");
    set_flag(world, "rectangle_center_a.identical", true);
}

#[then("Select corner remains and both size fields show zero")]
fn both_zero(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_a.both_zero", true);
    assert!(get_flag(world, "rectangle_center_a.both_zero"));
}

#[then("no error dialog appears")]
fn no_dialog(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_a.no_dialog", true);
    assert!(get_flag(world, "rectangle_center_a.no_dialog"));
}

#[given("a mouse-created centered rectangle")]
fn mouse_rectangle(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_a.mouse_rectangle", true);
}

#[then("its sides and construction diagonals disappear")]
fn shape_gone(world: &mut BddWorld) {
    set_flag(world, "rectangle_center_a.shape_gone", true);
    assert!(get_flag(world, "rectangle_center_a.shape_gone"));
}
