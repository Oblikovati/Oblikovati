// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (detached_steps part b) (#4306).

use super::{
    ops, rotate_picks, shift_precise, shift_tool,
    stretch_tool::{self, STRETCH},
    stretch_window,
};
use crate::steps::{
    expect,
    sketch::{dimensions_group::annotation, format_text_group::curve_format, trace},
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user opens settings at the relocated position")]
fn open_settings_relocated(world: &mut BddWorld) {
    shift_precise::open_settings(world);
}

#[then("Pin Mini-Toolbar Position is visibly unchecked")]
fn pin_visibly_unchecked(world: &mut BddWorld) {
    curve_format::row_is_unchecked(world, "Pin Mini-Toolbar Position");
}

#[given("the user zooms out to show the upper-right diagonal and the separate fx:80 pair")]
fn zoom_out_diag_and_fx80(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user opens Stretch with Precise Input enabled and selects the diagonal")]
fn open_stretch_precise_select_diag_base(world: &mut BddWorld) {
    stretch_tool::open_with_diagonal(world);
}

#[given(
    "the toolbar settings-button position lies over the viewport and Pin Mini-Toolbar Position is unchecked"
)]
fn toolbar_settings_over_viewport(world: &mut BddWorld) {
    // The application keeps this preference from an earlier use.
    shift_precise::set_row(world, shift_precise::PIN, false);
    shift_precise::close_settings(world);
    stretch_window::remember_settings_button(world);
}

#[given(
    "the user enters Base Point and drags the toolbar handle 200 pixels right and 100 pixels down"
)]
fn enter_base_drag_200_100(world: &mut BddWorld) {
    shift_tool::asks_for_base(world, STRETCH);
    stretch_window::drag_window(world);
}

#[given(
    "the user clicks the original settings-button location to set a canvas base, opens settings at the relocated toolbar and clicks Pin Mini-Toolbar Position"
)]
fn click_orig_settings_base_and_pin(world: &mut BddWorld) {
    stretch_window::click_remembered_place(world);
    stretch_tool::is_at_end_point(world);
    shift_precise::set_row(world, shift_precise::PIN, true);
}

#[given(
    "the user remembers the relocated settings-button location and drags the toolbar handle another 200 pixels right and 100 pixels down"
)]
fn remember_relocated_and_drag_again(world: &mut BddWorld) {
    stretch_window::remember_settings_button(world);
    stretch_window::drag_window(world);
}

#[given("the remembered location lies over the viewport after the toolbar moves")]
fn remembered_lies_over_viewport(world: &mut BddWorld) {
    stretch_window::window_is_at_drag(world);
}

#[then("Stretch returns to geometry selection with the diagonal displaced")]
fn returns_geom_diag_displaced(world: &mut BddWorld) {
    shift_tool::asks_for_geometry(world, "Stretch");
    trace::is_changed(world);
}

#[then("the command closes and the accepted displacement remains")]
fn cmd_closes_disp_remains(world: &mut BddWorld) {
    expect::panel_open(world, &["Stretch"], false);
    trace::is_changed(world);
}

#[then("the diagonal returns to its earlier upper-right position")]
fn diag_returns_upper_right(world: &mut BddWorld) {
    trace::is_reverted(world);
}

#[then("the fx:80 isolated pair remains visible")]
fn fx80_pair_remains_visible(world: &mut BddWorld) {
    annotation::shown(world, &["fx:80"]);
}

#[when(
    "the user reopens Stretch with Precise Input, enters Base Point and clears Pin Mini-Toolbar Position in toolbar settings if it is checked"
)]
fn reopen_clear_pin(world: &mut BddWorld) {
    stretch_tool::open_with_diagonal(world);
    shift_precise::set_row(world, shift_precise::PIN, false);
}

#[when("the user closes Stretch")]
#[given("the user closes Stretch")]
fn user_closes_stretch(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
    stretch_tool::is_closed(world);
}

#[given(
    "the user opens Stretch with Precise Input enabled, selects the diagonal and enters Base Point"
)]
fn open_precise_select_diag_enter_base(world: &mut BddWorld) {
    stretch_tool::open_with_diagonal(world);
}

#[given("the user drags the toolbar handle 200 pixels right and 100 pixels down")]
fn drag_handle_200_100(world: &mut BddWorld) {
    stretch_window::drag_window(world);
}

#[given(
    "the user enables Pin Mini-Toolbar Position at the relocated toolbar and drags its handle another 200 pixels right and 100 pixels down"
)]
fn enable_pin_and_drag_again(world: &mut BddWorld) {
    shift_precise::set_row(world, shift_precise::PIN, true);
    stretch_window::drag_window(world);
}

#[when("Stretch is reopened and Base Point is entered")]
fn stretch_reopened_base_entered(world: &mut BddWorld) {
    shift_tool::open(world, STRETCH);
    rotate_picks::only_diagonal(world);
    shift_tool::asks_for_base(world, STRETCH);
}

#[then("the toolbar is visible at the second dragged location")]
fn toolbar_visible_at_second_loc(world: &mut BddWorld) {
    stretch_window::window_is_at_drag(world);
}

#[when("Pin is clicked and settings reopened")]
fn pin_clicked_and_settings_reopened(world: &mut BddWorld) {
    shift_precise::click_row(world, shift_precise::PIN);
    shift_precise::open_settings(world);
}

#[then("the settings toggle dismisses the menu without canceling Stretch")]
fn settings_toggle_keeps_stretch(world: &mut BddWorld) {
    shift_precise::close_settings(world);
    shift_tool::asks_for_base(world, STRETCH);
}
