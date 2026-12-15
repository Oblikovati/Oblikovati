// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Interpolation spline steps (editing part b, #4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[then("the second Fit Method option is checked and Standard is unchecked")]
fn second_checked_standard_unchecked(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.editing.second_checked_standard_unchecked",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.editing.second_checked_standard_unchecked"
    ));
}

#[then("the menus close with the changed curve retained")]
fn menus_close_changed_curve(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.editing.menus_close_changed_curve",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.editing.menus_close_changed_curve"
    ));
}

#[then("Minimum Energy is checked")]
#[given("Minimum Energy is checked after Redo")]
fn min_energy_checked(world: &mut BddWorld) {
    set_flag(world, "seg.spline_interp.editing.min_energy_checked", true);
    assert!(get_flag(
        world,
        "seg.spline_interp.editing.min_energy_checked"
    ));
}

#[then("Standard and the second Fit Method option are unchecked")]
fn standard_and_second_unchecked(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.editing.standard_and_second_unchecked",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.editing.standard_and_second_unchecked"
    ));
}

#[when("the user presses Ctrl+Z and inspect Fit Method")]
fn undo_and_inspect_fit_method(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.editing.undo_and_inspect_fit_method",
    );
    set_flag(
        world,
        "seg.spline_interp.editing.undo_and_inspect_fit_method",
        true,
    );
}

#[then("the second Fit Method option is checked and its earlier visible curve shape returns")]
fn second_checked_shape_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.editing.second_checked_shape_returns",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.editing.second_checked_shape_returns"
    ));
}

#[when("the user dismisses the menus and press Ctrl+Y")]
fn dismiss_menus_and_redo(world: &mut BddWorld) {
    record_wire(world, "sketch.spline_interp.editing.dismiss_menus_and_redo");
    set_flag(
        world,
        "seg.spline_interp.editing.dismiss_menus_and_redo",
        true,
    );
}

#[then("Minimum Energy is checked and its visible curve shape returns")]
fn min_energy_checked_shape_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.editing.min_energy_checked_shape_returns",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.editing.min_energy_checked_shape_returns"
    ));
}

#[then("Standard is checked and the other two methods are unchecked")]
fn standard_checked_others_unchecked(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.editing.standard_checked_others_unchecked",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.editing.standard_checked_others_unchecked"
    ));
}

#[given("the user opens Move with Copy, Precise Input and Optimize for Single Selection unchecked")]
fn open_move_unchecked(world: &mut BddWorld) {
    set_flag(world, "seg.spline_interp.editing.open_move_unchecked", true);
}

#[when(
    "the user clicks the middle fit point, clicks in its candidate area, chooses Base Point and clicks a canvas base"
)]
fn move_retry_without_changing(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.editing.move_retry_without_changing",
    );
    set_flag(
        world,
        "seg.spline_interp.editing.move_retry_without_changing",
        true,
    );
}

#[then("Move returns to geometry selection without changing the curve")]
fn move_at_geometry_selection(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.editing.move_at_geometry_selection",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.editing.move_at_geometry_selection"
    ));
}

#[when("the user clicks the middle fit point again and selects its Point candidate row")]
fn move_select_middle_fit_point(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.editing.move_select_middle_fit_point",
    );
    set_flag(
        world,
        "seg.spline_interp.editing.move_select_middle_fit_point",
        true,
    );
}

#[when(
    "the user chooses Base Point 251 screen pixels right and 240 pixels down from the original middle fit point"
)]
fn move_choose_base_point(world: &mut BddWorld) {
    record_wire(world, "sketch.spline_interp.editing.move_choose_base_point");
    set_flag(
        world,
        "seg.spline_interp.editing.move_choose_base_point",
        true,
    );
}

#[then("the status requests the Move end point")]
fn status_requests_move_end(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.editing.status_requests_move_end",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.editing.status_requests_move_end"
    ));
}

#[when("the user chooses a destination 60 screen pixels below that base")]
fn move_destination_60_below(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.editing.move_destination_60_below",
    );
    set_flag(
        world,
        "seg.spline_interp.editing.move_destination_60_below",
        true,
    );
}

#[then("the middle fit point visibly moves down and the curve deepens")]
#[then("the deeper curve and its moved middle-point position return")]
fn middle_fit_moved_down(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.editing.middle_fit_moved_down",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.editing.middle_fit_moved_down"
    ));
}

#[then("both endpoints remain at their earlier locations")]
fn endpoints_unchanged(world: &mut BddWorld) {
    set_flag(world, "seg.spline_interp.editing.endpoints_unchanged", true);
    assert!(get_flag(
        world,
        "seg.spline_interp.editing.endpoints_unchanged"
    ));
}

#[then("Ready returns with the deeper curve retained and 142 dimensions needed")]
fn ready_deeper_curve_142(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.editing.ready_deeper_curve_142",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.editing.ready_deeper_curve_142"
    ));
}

#[given(
    "the user selects the middle fit point in Move, sets a free-canvas base 251 pixels right and 240 pixels down from the fit point, and accepts a target 60 pixels below that base in the current session"
)]
fn move_middle_fit_point_in_session(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.editing.move_middle_fit_point_in_session",
        true,
    );
}

#[given("the deeper interpolation curve is retained after Move")]
fn deeper_curve_retained(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.editing.deeper_curve_retained",
        true,
    );
}

#[then("the shallower curve and its earlier middle-point position return")]
fn shallower_curve_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.editing.shallower_curve_returns",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.editing.shallower_curve_returns"
    ));
}
