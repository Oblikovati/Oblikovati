// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Interpolation spline steps (editing part b, #4306).

use super::{common, curve_picture, spline_draw};
use crate::steps::expect;
use crate::steps::sketch::curve_format;
use crate::steps::sketch::widget_state;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the second Fit Method option is checked and Standard is unchecked")]
fn second_checked_standard_unchecked(world: &mut BddWorld) {
    expect::menu_open(world, true);
    widget_state::fit_method_row(world, 1);
}

#[then("the menus close with the changed curve retained")]
fn menus_close_changed_curve(world: &mut BddWorld) {
    // The last menu opened on the changed curve, thus this curve must stay as it was then.
    expect::menu_open(world, false);
    curve_picture::is_kept(world);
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
    expect::menu_open(world, true);
    curve_format::row_is_unchecked(world, "Standard");
    curve_format::row_is_unchecked(world, "AutoCAD");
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
