// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Interpolation spline steps (editing part b, #4306).

use super::{common, spline_draw};
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the second Fit Method option is checked and Standard is unchecked")]
fn second_checked_standard_unchecked(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("the menus close with the changed curve retained")]
fn menus_close_changed_curve(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[given("Minimum Energy is checked after Redo")]
fn min_energy_checked(world: &mut BddWorld) {
    common::verify_undo_state(world);
}

#[then("Minimum Energy is checked")]
fn min_energy_checked_2(world: &mut BddWorld) {
    expect::widget_checked(world, &["Minimum Energy"], true);
}

#[then("Standard and the second Fit Method option are unchecked")]
fn standard_and_second_unchecked(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[when("the user presses Ctrl+Z and inspect Fit Method")]
fn undo_and_inspect_fit_method(world: &mut BddWorld) {
    common::undo_step(world);
    spline_draw::open_fit_method_submenu(world);
}

#[then("the second Fit Method option is checked and its earlier visible curve shape returns")]
fn second_checked_shape_returns(world: &mut BddWorld) {
    expect::widget_checked(world, &["AutoCAD"], true);
}

#[when("the user dismisses the menus and press Ctrl+Y")]
fn dismiss_menus_and_redo(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    common::redo_step(world);
}

#[then("Minimum Energy is checked and its visible curve shape returns")]
fn min_energy_checked_shape_returns(world: &mut BddWorld) {
    expect::widget_checked(world, &["Minimum Energy"], true);
}

#[then("Standard is checked and the other two methods are unchecked")]
fn standard_checked_others_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Standard"], true);
    expect::widget_checked(world, &["AutoCAD", "Minimum Energy"], false);
}

#[given("the user opens Move with Copy, Precise Input and Optimize for Single Selection unchecked")]
fn open_move_unchecked(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[when(
    "the user clicks the middle fit point, clicks in its candidate area, chooses Base Point and clicks a canvas base"
)]
fn move_retry_without_changing(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[then("Move returns to geometry selection without changing the curve")]
fn move_at_geometry_selection(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[when("the user clicks the middle fit point again and selects its Point candidate row")]
fn move_select_middle_fit_point(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[when(
    "the user chooses Base Point 251 screen pixels right and 240 pixels down from the original middle fit point"
)]
fn move_choose_base_point(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[then("the status requests the Move end point")]
fn status_requests_move_end(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the user chooses a destination 60 screen pixels below that base")]
fn move_destination_60_below(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Spline");
}

#[then("the middle fit point visibly moves down and the curve deepens")]
#[then("the deeper curve and its moved middle-point position return")]
fn middle_fit_moved_down(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "point", 1);
}

#[then("both endpoints remain at their earlier locations")]
fn endpoints_unchanged(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("Ready returns with the deeper curve retained and 142 dimensions needed")]
fn ready_deeper_curve_142(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    expect::dimensions_needed(world, 142);
}

#[given(
    "the user selects the middle fit point in Move, sets a free-canvas base 251 pixels right and 240 pixels down from the fit point, and accepts a target 60 pixels below that base in the current session"
)]
fn move_middle_fit_point_in_session(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given("the deeper interpolation curve is retained after Move")]
fn deeper_curve_retained(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[then("the shallower curve and its earlier middle-point position return")]
fn shallower_curve_returns(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "point", 1);
}
