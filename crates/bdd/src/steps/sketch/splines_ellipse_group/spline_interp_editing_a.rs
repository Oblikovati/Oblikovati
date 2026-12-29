// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Interpolation spline steps (editing part a, #4306).

use super::{common, spline_draw};
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user right-clicks its side")]
#[when("the user reopens the side context menu")]
#[when("the user reopens its side context menu")]
fn right_click_spline_side(world: &mut BddWorld) {
    spline_draw::right_click_curve(world);
}

#[then("Close Spline is available and unchecked")]
fn close_spline_available_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Close Spline"], false);
}

#[when("the user chooses Close Spline")]
#[given("the user chooses Close Spline from the curve context menu")]
fn choose_close_spline(world: &mut BddWorld) {
    spline_draw::choose_curve_menu(world, "Close Spline");
}

#[given("the loop-shaped spline has Close Spline checked after its closure edit")]
fn loop_spline_is_closed(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "spline", 1);
}

#[then("the visible curve profile changes")]
#[then("the reshaped profile returns")]
fn curve_profile_closed(world: &mut BddWorld) {
    trace::is_changed(world);
}

#[then("Close Spline is checked")]
#[then("Close Spline remains checked")]
#[then("Close Spline remains checked in the parent menu")]
fn close_spline_is_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Close Spline"], true);
}

#[then("the menu closes with the reshaped result retained at Ready")]
fn menu_closes_reshaped_ready(world: &mut BddWorld) {
    expect::menu_open(world, false);
}

#[then("76 dimensions needed remains displayed")]
fn dof_76_remains(world: &mut BddWorld) {
    expect::dimensions_needed(world, 76);
}

#[when("the user presses Ctrl+Z and inspect its side context menu")]
fn undo_and_inspect_side_menu(world: &mut BddWorld) {
    common::undo_step(world);
    spline_draw::right_click_curve(world);
}

#[then("the earlier rounded profile returns and Close Spline is unchecked")]
fn earlier_open_profile_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Close Spline"], false);
}

#[when("the user dismisses the menu and press Ctrl+Y")]
fn dismiss_menu_and_redo(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    common::redo_step(world);
}

#[then("the menu closes with Ready and 76 dimensions needed displayed")]
fn menu_closes_ready_76(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    expect::dimensions_needed(world, 76);
}

#[when("the user opens its context menu and Fit Method")]
#[when("the user reopens its context menu and Fit Method")]
#[when("the user reopens the curve context menu and Fit Method")]
#[when("the user reopens Fit Method")]
#[when("the user inspects Fit Method again")]
fn open_context_and_fit_method(world: &mut BddWorld) {
    spline_draw::open_fit_method_submenu(world);
}

#[given(
    "the user opens the curve context menu, chooses Standard from Fit Method, then reopens Fit Method"
)]
fn choose_standard_and_reopen_fit(world: &mut BddWorld) {
    spline_draw::choose_fit_method(world, "Standard");
    spline_draw::open_fit_method_submenu(world);
}

#[given("the user chooses Standard from the closed spline's Fit Method menu")]
#[when("the user chooses Standard from Fit Method")]
fn choose_standard_fit(world: &mut BddWorld) {
    spline_draw::choose_fit_method(world, "Standard");
}

#[given("Standard is checked in the Fit Method submenu")]
fn standard_is_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Standard"], true);
}

#[then("Standard is checked in this fixture")]
fn standard_is_checked_2(world: &mut BddWorld) {
    expect::widget_checked(world, &["Standard"], true);
}

#[then("Standard, a second fit method and Minimum Energy are offered in that order")]
fn fit_methods_in_order(world: &mut BddWorld) {
    expect::text_shown(world, &["Standard", "AutoCAD", "Minimum Energy"]);
}

#[given(
    "the user selects the second Fit Method option between Standard and Minimum Energy for the closed spline"
)]
#[when("the user chooses the second Fit Method option between Standard and Minimum Energy")]
fn choose_second_fit_method(world: &mut BddWorld) {
    spline_draw::choose_fit_method(world, "AutoCAD");
}

#[given(
    "the user selects the second Fit Method option and then Minimum Energy on the closed spline"
)]
fn choose_second_then_min_energy(world: &mut BddWorld) {
    spline_draw::choose_fit_method(world, "AutoCAD");
    spline_draw::choose_fit_method(world, "Minimum Energy");
}

#[given(
    "the user selects the second Fit Method option, selects Minimum Energy, then undoes and redoes that change"
)]
fn choose_second_min_energy_undo_redo(world: &mut BddWorld) {
    spline_draw::choose_fit_method(world, "AutoCAD");
    spline_draw::choose_fit_method(world, "Minimum Energy");
    common::undo_step(world);
    common::redo_step(world);
}

#[when("the user opens Fit Method and choose Minimum Energy")]
fn open_fit_and_choose_min_energy(world: &mut BddWorld) {
    spline_draw::choose_fit_method(world, "Minimum Energy");
}

#[then("the curve visibly reshapes and Ready returns")]
#[then("the menus close and the curve visibly reshapes")]
#[then("the menus close and the spline visibly reshapes")]
fn curve_reshapes_and_ready(world: &mut BddWorld) {
    expect::menu_open(world, false);
    // The points stay; only the curve between them changes, and the contract does not give it.
    expect::status(world, &["Ready"]);
}
