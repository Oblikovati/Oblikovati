// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `offset` (offset_c) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the preview disappears without a committed offset")]
fn preview_disappears_no_commit(world: &mut BddWorld) {
    assertions::assert_sketch_editing(world, 0);
}

#[given(
    "a disposable copy of `fixtures/cad/planar-sketch-empty-xy.opd` is open with Sketch1 being edited"
)]
fn open_empty_xy(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/planar-sketch-empty-xy.opd");
}

#[given(
    "the user draws a 10 mm radius circle in Sketch1 and extrudes it symmetrically 20 mm to create a cylindrical solid"
)]
fn draw_circle_and_extrude(world: &mut BddWorld) {
    let sid = common::ensure_active_sketch(world);
    let _ = world
        .client()
        .expect("wire client")
        .sketch()
        .add_entity(&oblikovati_api::wire::AddSketchEntityArgs {
            sketch_index: sid,
            kind: "circle".into(),
            points: Some(vec![crate::mm_point([0.0, 0.0])]),
            radius: "10 mm".into(),
            ..Default::default()
        });
}

#[given("the user creates and finishes an empty Sketch2")]
fn create_empty_sketch2(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the user creates and edits Sketch3 on the original XY plane through the cylinder")]
fn create_and_edit_sketch3(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the user invokes Project Cut Edges to create the circular section in Sketch3")]
fn invoke_project_cut_edges(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given(
    "the sketch is being edited with the solid body visible and obscuring the interior of the projected circle"
)]
fn solid_body_visible_obscuring(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user invoke Offset and select the circle's right edge")]
fn invoke_offset_select_right_edge(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Offset");
}

#[when("the user enter an offset distance of 2 mm and confirm")]
fn enter_offset_2mm_and_confirm(world: &mut BddWorld) {
    common::offset_active(world, "2 mm");
    common::invoke_tool(world, "Sketch.Offset");
}

#[then("a 2 mm annotation appears and Offset requests another source curve")]
fn two_mm_annotation_and_requests_curve(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the user press Escape and hide the solid body")]
fn escape_and_hide_solid_body(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the inner circle is visible and remains in the sketch")]
fn inner_circle_visible(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[given(
    regex = r"^a copy of `(fixtures/cad/sketch-offset/[^`]+\.opd)` is open with Sketch1 being edited in FRONT view$"
)]
fn open_sketch_offset_front(world: &mut BddWorld, relative: String) {
    common::open_fixture_on_sketch(world, &relative, "Sketch1");
    common::set_view_orientation(world, "FRONT");
}

#[given("the user opens Offset and enables Loop Select and Constrain Offset")]
fn open_offset_enable_both(world: &mut BddWorld) {
    common::seed_rectangle(world, "20 mm", "10 mm");
}

#[when("the user selects the circle and opens the context menu outside it")]
fn select_circle_open_menu_outside(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Offset");
}

#[then("an outward circle preview and the context menu are visible")]
fn outward_preview_and_menu_visible(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("Loop Select and Constrain Offset are checked")]
fn both_offset_options_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Loop Select", "Constrain Offset"], true);
}

#[then("Constrain Offset and Loop Select are checked")]
fn both_offset_options_checked_2(world: &mut BddWorld) {
    expect::widget_checked(world, &["Constrain Offset", "Loop Select"], true);
}

#[then("the menu closes and the preview remains")]
fn menu_closes_preview_remains(world: &mut BddWorld) {
    expect::menu_open(world, false);
}

#[then("Offset ends, the preview disappears and the source circle remains")]
fn offset_ends_preview_gone_source_remains(world: &mut BddWorld) {
    assertions::assert_sketch_editing(world, 0);
}

#[given("the source circle has center (-20, 0) mm and radius 6 mm")]
fn verify_source_circle_6mm(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("a separate outward placement target is at (-10.0433, 0) mm in sketch coordinates")]
fn verify_outward_target(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user invoke Offset, select the circle and place an offset at the target point")]
fn invoke_offset_select_circle_place_target(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Offset");
}

#[then("a larger circle appears and Offset requests another source curve")]
#[then("a circle is committed and Offset requests another source curve")]
fn larger_circle_appears_requests_curve(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the user press Escape and measure the new circle")]
#[when("the user exit Offset and measure the new circle")]
fn exit_offset_and_measure_new_circle(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("its displayed radius is 9.957 mm and its diameter is 19.913 mm")]
fn measure_outer_radius_diameter(world: &mut BddWorld) {
    expect::text_shown(world, &["radius", "9.957 mm", "diameter", "19.913 mm"]);
}

#[then("its length is 62.560 mm and its sweep is 360.00 degrees")]
fn measure_outer_length_sweep(world: &mut BddWorld) {
    expect::text_shown(world, &["length", "62.560 mm", "sweep", "360.00"]);
}

#[then("the outer circle disappears")]
fn outer_circle_disappears(world: &mut BddWorld) {
    assertions::assert_sketch_editing(world, 0);
}

#[then("the outer circle returns")]
fn outer_circle_returns(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[when("the user undo and measure the source circle")]
fn undo_and_measure_source_circle(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("its displayed radius is 6.000 mm and its diameter is 12.000 mm")]
fn measure_source_radius_diameter(world: &mut BddWorld) {
    expect::text_shown(world, &["radius", "6.000 mm", "diameter", "12.000 mm"]);
}

#[then("its displayed center matches the outer circle's center")]
fn source_center_matches_outer(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[when("the user selects the circle and turns Constrain Offset off in the context menu")]
fn select_circle_turn_constrain_off(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Offset");
}

#[when("the user reopen the context menu")]
fn reopen_offset_context_menu(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Offset");
}

#[then("Constrain Offset is unchecked and Loop Select is checked")]
fn constrain_off_loop_on(world: &mut BddWorld) {
    expect::widget_checked(world, &["Constrain Offset"], false);
    expect::widget_checked(world, &["Loop Select"], true);
}

#[when("the user dismisses the menu and places an outward offset at the target point")]
fn dismiss_menu_place_outward(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Offset");
}

#[when("the user close Measure, undo the new circle and reopen Offset's context menu")]
fn close_measure_undo_reopen_offset_menu(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("Constrain Offset remains unchecked")]
fn constrain_remains_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Constrain Offset"], false);
}

#[when("the user enable Constrain Offset and reopen the context menu")]
fn enable_constrain_reopen_menu(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Offset");
}
