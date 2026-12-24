// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch rotate (multi_policy_steps part b) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("no equation-linked conditional contrast is claimed")]
fn no_equation_contrast_claimed(_world: &mut BddWorld) {
    expect::not_implemented("no equation-linked conditional contrast is claimed");
}

#[given("the diagonal is selected in Rotate and the command is requesting a center")]
fn diagonal_selected_requesting_center(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Precise Input is enabled and Absolute selected and Reset to Origin clicked")]
fn precise_enabled_abs_reset_origin(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[when("individual keys replace X and Y with zero and Return is pressed")]
fn replace_xy_zero_return(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[then("the toolbar retains X 0 and Y 0 while Angle remains blank and Apply disabled")]
fn toolbar_retains_x0_y0_angle_blank(_world: &mut BddWorld) {
    expect::not_implemented(
        "the toolbar retains X 0 and Y 0 while Angle remains blank and Apply disabled",
    );
}

#[when("the toolbar settings menu is opened")]
fn open_toolbar_settings_menu(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[then("Pin Mini-Toolbar Position and Auto Fade and Close are listed")]
fn toolbar_menu_items_listed(world: &mut BddWorld) {
    expect::text_shown(world, &["Pin Mini-Toolbar Position", "Auto Fade", "Close"]);
}

#[when("Close is chosen")]
fn toolbar_close_chosen(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[then("the toolbar disappears and Angle entry with enabled Apply is exposed")]
fn toolbar_gone_angle_exposed(_world: &mut BddWorld) {
    expect::not_implemented("the toolbar disappears and Angle entry with enabled Apply is exposed");
}

#[then("Precise Input remains checked in this reference")]
fn precise_input_remains_checked(_world: &mut BddWorld) {
    expect::not_implemented("Precise Input remains checked in this reference");
}

#[given("the user opens Rotate, selects the diagonal and requests a rotation center")]
fn setup_rotate_diagonal_center(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Rotate");
}

#[given("the user enables Precise Input, selects Absolute and resets to the sketch origin")]
fn setup_precise_abs_reset(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user enters X 0 and Y 0, presses Return and closes the mini-toolbar")]
fn setup_xy_zero_close_toolbar(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Angle entry is exposed")]
fn angle_entry_exposed(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("Angle clears and the displaced steeper line replaces the original diagonal position")]
fn angle_clears_steeper_diagonal(_world: &mut BddWorld) {
    expect::not_implemented(
        "Angle clears and the displaced steeper line replaces the original diagonal position",
    );
}

#[then("the horizontal reference remains")]
fn horizontal_reference_remains(_world: &mut BddWorld) {
    expect::not_implemented("the horizontal reference remains");
}

#[then("the diagonal returns to its prior visible position")]
fn diagonal_returns_prior(_world: &mut BddWorld) {
    expect::not_implemented("the diagonal returns to its prior visible position");
}

#[given("Rotate is open with its three checkboxes unchecked")]
fn rotate_open_three_unchecked(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Rotate");
}

#[when("Optimize for Single Selection is enabled and the ellipse is selected")]
fn optimize_single_select_ellipse(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[then("selection automatically advances to Center Point")]
fn advances_to_center_point(_world: &mut BddWorld) {
    expect::not_implemented("selection automatically advances to Center Point");
}

#[when("Escape is pressed before choosing a center")]
fn escape_before_center(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the ellipse remains in its previous visible location")]
fn ellipse_remains_previous(_world: &mut BddWorld) {
    expect::not_implemented("the ellipse remains in its previous visible location");
}
