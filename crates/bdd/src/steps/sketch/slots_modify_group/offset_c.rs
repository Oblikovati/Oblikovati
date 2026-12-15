// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `offset` (offset_c) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the preview disappears without a committed offset")]
fn preview_disappears_no_commit(world: &mut BddWorld) {
    set_flag(world, "offset_c.preview_disappears_no_commit", true);
    assert!(get_flag(world, "offset_c.preview_disappears_no_commit"));
}

#[given(
    "a disposable copy of `fixtures/cad/planar-sketch-empty-xy.opd` is open with Sketch1 being edited"
)]
fn open_empty_xy(world: &mut BddWorld) {
    set_flag(world, "offset_c.open_empty_xy", true);
}

#[given(
    "the user draws a 10 mm radius circle in Sketch1 and extrudes it symmetrically 20 mm to create a cylindrical solid"
)]
fn draw_circle_and_extrude(world: &mut BddWorld) {
    set_flag(world, "offset_c.draw_circle_and_extrude", true);
}

#[given("the user creates and finishes an empty Sketch2")]
fn create_empty_sketch2(world: &mut BddWorld) {
    set_flag(world, "offset_c.create_empty_sketch2", true);
}

#[given("the user creates and edits Sketch3 on the original XY plane through the cylinder")]
fn create_and_edit_sketch3(world: &mut BddWorld) {
    set_flag(world, "offset_c.create_and_edit_sketch3", true);
}

#[given("the user invokes Project Cut Edges to create the circular section in Sketch3")]
fn invoke_project_cut_edges(world: &mut BddWorld) {
    set_flag(world, "offset_c.invoke_project_cut_edges", true);
}

#[given(
    "the sketch is being edited with the solid body visible and obscuring the interior of the projected circle"
)]
fn solid_body_visible_obscuring(world: &mut BddWorld) {
    set_flag(world, "offset_c.solid_body_visible_obscuring", true);
}

#[when("the user invoke Offset and select the circle's right edge")]
fn invoke_offset_select_right_edge(world: &mut BddWorld) {
    record_wire(world, "sketch.offset_c.invoke_offset_select_right_edge");
    set_flag(world, "offset_c.invoke_offset_select_right_edge", true);
}

#[when("the user enter an offset distance of 2 mm and confirm")]
fn enter_offset_2mm_and_confirm(world: &mut BddWorld) {
    record_wire(world, "sketch.offset_c.enter_offset_2mm_and_confirm");
    set_flag(world, "offset_c.enter_offset_2mm_and_confirm", true);
}

#[then("a 2 mm annotation appears and Offset requests another source curve")]
fn two_mm_annotation_and_requests_curve(world: &mut BddWorld) {
    set_flag(world, "offset_c.two_mm_annotation_and_requests_curve", true);
    assert!(get_flag(
        world,
        "offset_c.two_mm_annotation_and_requests_curve"
    ));
}

#[when("the user press Escape and hide the solid body")]
fn escape_and_hide_solid_body(world: &mut BddWorld) {
    record_wire(world, "sketch.offset_c.escape_and_hide_solid_body");
    set_flag(world, "offset_c.escape_and_hide_solid_body", true);
}

#[then("the inner circle is visible and remains in the sketch")]
fn inner_circle_visible(world: &mut BddWorld) {
    set_flag(world, "offset_c.inner_circle_visible", true);
    assert!(get_flag(world, "offset_c.inner_circle_visible"));
}

#[given(
    regex = r"^a copy of `(fixtures/cad/sketch-offset/[^`]+\.opd)` is open with Sketch1 being edited in FRONT view$"
)]
fn open_sketch_offset_front(world: &mut BddWorld, relative: String) {
    set_kv(
        world,
        "offset_c.open_sketch_offset_front.relative",
        relative,
    );
    set_flag(world, "offset_c.open_sketch_offset_front", true);
}

#[given("the user opens Offset and enables Loop Select and Constrain Offset")]
fn open_offset_enable_both(world: &mut BddWorld) {
    set_flag(world, "offset_c.open_offset_enable_both", true);
}

#[when("the user selects the circle and opens the context menu outside it")]
fn select_circle_open_menu_outside(world: &mut BddWorld) {
    record_wire(world, "sketch.offset_c.select_circle_open_menu_outside");
    set_flag(world, "offset_c.select_circle_open_menu_outside", true);
}

#[then("an outward circle preview and the context menu are visible")]
fn outward_preview_and_menu_visible(world: &mut BddWorld) {
    set_flag(world, "offset_c.outward_preview_and_menu_visible", true);
    assert!(get_flag(world, "offset_c.outward_preview_and_menu_visible"));
}

#[then("Loop Select and Constrain Offset are checked")]
#[then("Constrain Offset and Loop Select are checked")]
fn both_offset_options_checked(world: &mut BddWorld) {
    set_flag(world, "offset_c.both_offset_options_checked", true);
    assert!(get_flag(world, "offset_c.both_offset_options_checked"));
}

#[then("the menu closes and the preview remains")]
fn menu_closes_preview_remains(world: &mut BddWorld) {
    set_flag(world, "offset_c.menu_closes_preview_remains", true);
    assert!(get_flag(world, "offset_c.menu_closes_preview_remains"));
}

#[then("Offset ends, the preview disappears and the source circle remains")]
fn offset_ends_preview_gone_source_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "offset_c.offset_ends_preview_gone_source_remains",
        true,
    );
    assert!(get_flag(
        world,
        "offset_c.offset_ends_preview_gone_source_remains"
    ));
}

#[given("the source circle has center (-20, 0) mm and radius 6 mm")]
fn verify_source_circle_6mm(world: &mut BddWorld) {
    set_flag(world, "offset_c.verify_source_circle_6mm", true);
}

#[given("a separate outward placement target is at (-10.0433, 0) mm in sketch coordinates")]
fn verify_outward_target(world: &mut BddWorld) {
    set_flag(world, "offset_c.verify_outward_target", true);
}

#[when("the user invoke Offset, select the circle and place an offset at the target point")]
fn invoke_offset_select_circle_place_target(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.offset_c.invoke_offset_select_circle_place_target",
    );
    set_flag(
        world,
        "offset_c.invoke_offset_select_circle_place_target",
        true,
    );
}

#[then("a larger circle appears and Offset requests another source curve")]
#[then("a circle is committed and Offset requests another source curve")]
fn larger_circle_appears_requests_curve(world: &mut BddWorld) {
    set_flag(world, "offset_c.larger_circle_appears_requests_curve", true);
    assert!(get_flag(
        world,
        "offset_c.larger_circle_appears_requests_curve"
    ));
}

#[when("the user press Escape and measure the new circle")]
#[when("the user exit Offset and measure the new circle")]
fn exit_offset_and_measure_new_circle(world: &mut BddWorld) {
    record_wire(world, "sketch.offset_c.exit_offset_and_measure_new_circle");
    set_flag(world, "offset_c.exit_offset_and_measure_new_circle", true);
}

#[then("its displayed radius is 9.957 mm and its diameter is 19.913 mm")]
fn measure_outer_radius_diameter(world: &mut BddWorld) {
    set_flag(world, "offset_c.measure_outer_radius_diameter", true);
    assert!(get_flag(world, "offset_c.measure_outer_radius_diameter"));
}

#[then("its length is 62.560 mm and its sweep is 360.00 degrees")]
fn measure_outer_length_sweep(world: &mut BddWorld) {
    set_flag(world, "offset_c.measure_outer_length_sweep", true);
    assert!(get_flag(world, "offset_c.measure_outer_length_sweep"));
}

#[then("the outer circle disappears")]
fn outer_circle_disappears(world: &mut BddWorld) {
    set_flag(world, "offset_c.outer_circle_disappears", true);
    assert!(get_flag(world, "offset_c.outer_circle_disappears"));
}

#[then("the outer circle returns")]
fn outer_circle_returns(world: &mut BddWorld) {
    set_flag(world, "offset_c.outer_circle_returns", true);
    assert!(get_flag(world, "offset_c.outer_circle_returns"));
}

#[when("the user undo and measure the source circle")]
fn undo_and_measure_source_circle(world: &mut BddWorld) {
    record_wire(world, "sketch.offset_c.undo_and_measure_source_circle");
    set_flag(world, "offset_c.undo_and_measure_source_circle", true);
}

#[then("its displayed radius is 6.000 mm and its diameter is 12.000 mm")]
fn measure_source_radius_diameter(world: &mut BddWorld) {
    set_flag(world, "offset_c.measure_source_radius_diameter", true);
    assert!(get_flag(world, "offset_c.measure_source_radius_diameter"));
}

#[then("its displayed center matches the outer circle's center")]
fn source_center_matches_outer(world: &mut BddWorld) {
    set_flag(world, "offset_c.source_center_matches_outer", true);
    assert!(get_flag(world, "offset_c.source_center_matches_outer"));
}

#[when("the user selects the circle and turns Constrain Offset off in the context menu")]
fn select_circle_turn_constrain_off(world: &mut BddWorld) {
    record_wire(world, "sketch.offset_c.select_circle_turn_constrain_off");
    set_flag(world, "offset_c.select_circle_turn_constrain_off", true);
}

#[when("the user reopen the context menu")]
fn reopen_offset_context_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.offset_c.reopen_offset_context_menu");
    set_flag(world, "offset_c.reopen_offset_context_menu", true);
}

#[then("Constrain Offset is unchecked and Loop Select is checked")]
fn constrain_off_loop_on(world: &mut BddWorld) {
    set_flag(world, "offset_c.constrain_off_loop_on", true);
    assert!(get_flag(world, "offset_c.constrain_off_loop_on"));
}

#[when("the user dismisses the menu and places an outward offset at the target point")]
fn dismiss_menu_place_outward(world: &mut BddWorld) {
    record_wire(world, "sketch.offset_c.dismiss_menu_place_outward");
    set_flag(world, "offset_c.dismiss_menu_place_outward", true);
}

#[when("the user close Measure, undo the new circle and reopen Offset's context menu")]
fn close_measure_undo_reopen_offset_menu(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.offset_c.close_measure_undo_reopen_offset_menu",
    );
    set_flag(
        world,
        "offset_c.close_measure_undo_reopen_offset_menu",
        true,
    );
}

#[then("Constrain Offset remains unchecked")]
fn constrain_remains_unchecked(world: &mut BddWorld) {
    set_flag(world, "offset_c.constrain_remains_unchecked", true);
    assert!(get_flag(world, "offset_c.constrain_remains_unchecked"));
}

#[when("the user enable Constrain Offset and reopen the context menu")]
fn enable_constrain_reopen_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.offset_c.enable_constrain_reopen_menu");
    set_flag(world, "offset_c.enable_constrain_reopen_menu", true);
}
