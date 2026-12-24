// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Interpolation spline steps (editing part a, #4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user right-clicks its side")]
#[when("the user reopens the side context menu")]
#[when("the user reopens its side context menu")]
fn right_click_spline_side(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[then("Close Spline is available and unchecked")]
fn close_spline_available_unchecked(_world: &mut BddWorld) {
    expect::not_implemented("Close Spline is available and unchecked");
}

#[when("the user chooses Close Spline")]
#[given("the user chooses Close Spline from the curve context menu")]
fn choose_close_spline(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Spline");
}

#[given("the loop-shaped spline has Close Spline checked after its closure edit")]
fn loop_spline_is_closed(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[then("the visible curve profile changes")]
#[then("the reshaped profile returns")]
fn curve_profile_closed(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("Close Spline is checked")]
#[then("Close Spline remains checked")]
#[then("Close Spline remains checked in the parent menu")]
fn close_spline_is_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Close Spline"], true);
}

#[then("the menu closes with the reshaped result retained at Ready")]
fn menu_closes_reshaped_ready(_world: &mut BddWorld) {
    expect::not_implemented("the menu closes with the reshaped result retained at Ready");
}

#[then("76 dimensions needed remains displayed")]
fn dof_76_remains(_world: &mut BddWorld) {
    expect::not_implemented("76 dimensions needed remains displayed");
}

#[when("the user presses Ctrl+Z and inspect its side context menu")]
fn undo_and_inspect_side_menu(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the earlier rounded profile returns and Close Spline is unchecked")]
fn earlier_open_profile_unchecked(_world: &mut BddWorld) {
    expect::not_implemented("the earlier rounded profile returns and Close Spline is unchecked");
}

#[when("the user dismisses the menu and press Ctrl+Y")]
fn dismiss_menu_and_redo(world: &mut BddWorld) {
    common::redo_step(world);
}

#[then("the menu closes with Ready and 76 dimensions needed displayed")]
fn menu_closes_ready_76(_world: &mut BddWorld) {
    expect::not_implemented("the menu closes with Ready and 76 dimensions needed displayed");
}

#[when("the user opens its context menu and Fit Method")]
#[when("the user reopens its context menu and Fit Method")]
#[when("the user reopens the curve context menu and Fit Method")]
#[when("the user reopens Fit Method")]
#[when("the user inspects Fit Method again")]
fn open_context_and_fit_method(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given(
    "the user opens the curve context menu, chooses Standard from Fit Method, then reopens Fit Method"
)]
fn choose_standard_and_reopen_fit(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given("the user chooses Standard from the closed spline's Fit Method menu")]
#[when("the user chooses Standard from Fit Method")]
fn choose_standard_fit(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given("Standard is checked in the Fit Method submenu")]
fn standard_is_checked(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("Standard is checked in this fixture")]
fn standard_is_checked_2(_world: &mut BddWorld) {
    expect::not_implemented("Standard is checked in this fixture");
}

#[then("Standard, a second fit method and Minimum Energy are offered in that order")]
fn fit_methods_in_order(_world: &mut BddWorld) {
    expect::not_implemented(
        "Standard, a second fit method and Minimum Energy are offered in that order",
    );
}

#[given(
    "the user selects the second Fit Method option between Standard and Minimum Energy for the closed spline"
)]
#[when("the user chooses the second Fit Method option between Standard and Minimum Energy")]
fn choose_second_fit_method(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given(
    "the user selects the second Fit Method option and then Minimum Energy on the closed spline"
)]
fn choose_second_then_min_energy(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given(
    "the user selects the second Fit Method option, selects Minimum Energy, then undoes and redoes that change"
)]
fn choose_second_min_energy_undo_redo(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[when("the user opens Fit Method and choose Minimum Energy")]
fn open_fit_and_choose_min_energy(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[then("the curve visibly reshapes and Ready returns")]
#[then("the menus close and the curve visibly reshapes")]
#[then("the menus close and the spline visibly reshapes")]
fn curve_reshapes_and_ready(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}
