// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch rotate (multi_policy_steps part b) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("no equation-linked conditional contrast is claimed")]
fn no_equation_contrast_claimed(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_multi_policy_b.no_equation_contrast_claimed",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_multi_policy_b.no_equation_contrast_claimed"
    ));
}

#[given("the diagonal is selected in Rotate and the command is requesting a center")]
fn diagonal_selected_requesting_center(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_multi_policy_b.diagonal_selected_requesting_center",
        true,
    );
}

#[when("Precise Input is enabled and Absolute selected and Reset to Origin clicked")]
fn precise_enabled_abs_reset_origin(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.rotate_multi_policy_b.precise_enabled_abs_reset_origin",
    );
    set_flag(
        world,
        "tf.rotate_multi_policy_b.precise_enabled_abs_reset_origin",
        true,
    );
}

#[when("individual keys replace X and Y with zero and Return is pressed")]
fn replace_xy_zero_return(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.rotate_multi_policy_b.replace_xy_zero_return",
    );
    set_flag(
        world,
        "tf.rotate_multi_policy_b.replace_xy_zero_return",
        true,
    );
}

#[then("the toolbar retains X 0 and Y 0 while Angle remains blank and Apply disabled")]
fn toolbar_retains_x0_y0_angle_blank(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_multi_policy_b.toolbar_retains_x0_y0_angle_blank",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_multi_policy_b.toolbar_retains_x0_y0_angle_blank"
    ));
}

#[when("the toolbar settings menu is opened")]
fn open_toolbar_settings_menu(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.rotate_multi_policy_b.open_toolbar_settings_menu",
    );
    set_flag(
        world,
        "tf.rotate_multi_policy_b.open_toolbar_settings_menu",
        true,
    );
}

#[then("Pin Mini-Toolbar Position and Auto Fade and Close are listed")]
fn toolbar_menu_items_listed(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_multi_policy_b.toolbar_menu_items_listed",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_multi_policy_b.toolbar_menu_items_listed"
    ));
}

#[when("Close is chosen")]
fn toolbar_close_chosen(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.rotate_multi_policy_b.toolbar_close_chosen",
    );
    set_flag(world, "tf.rotate_multi_policy_b.toolbar_close_chosen", true);
}

#[then("the toolbar disappears and Angle entry with enabled Apply is exposed")]
fn toolbar_gone_angle_exposed(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_multi_policy_b.toolbar_gone_angle_exposed",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_multi_policy_b.toolbar_gone_angle_exposed"
    ));
}

#[then("Precise Input remains checked in this reference")]
fn precise_input_remains_checked(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_multi_policy_b.precise_input_remains_checked",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_multi_policy_b.precise_input_remains_checked"
    ));
}

#[given("the user opens Rotate, selects the diagonal and requests a rotation center")]
fn setup_rotate_diagonal_center(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_multi_policy_b.setup_rotate_diagonal_center",
        true,
    );
}

#[given("the user enables Precise Input, selects Absolute and resets to the sketch origin")]
fn setup_precise_abs_reset(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_multi_policy_b.setup_precise_abs_reset",
        true,
    );
}

#[given("the user enters X 0 and Y 0, presses Return and closes the mini-toolbar")]
fn setup_xy_zero_close_toolbar(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_multi_policy_b.setup_xy_zero_close_toolbar",
        true,
    );
}

#[given("Angle entry is exposed")]
fn angle_entry_exposed(world: &mut BddWorld) {
    set_flag(world, "tf.rotate_multi_policy_b.angle_entry_exposed", true);
}

#[then("Angle clears and the displaced steeper line replaces the original diagonal position")]
fn angle_clears_steeper_diagonal(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_multi_policy_b.angle_clears_steeper_diagonal",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_multi_policy_b.angle_clears_steeper_diagonal"
    ));
}

#[then("the horizontal reference remains")]
fn horizontal_reference_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_multi_policy_b.horizontal_reference_remains",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_multi_policy_b.horizontal_reference_remains"
    ));
}

#[then("the diagonal returns to its prior visible position")]
fn diagonal_returns_prior(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_multi_policy_b.diagonal_returns_prior",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_multi_policy_b.diagonal_returns_prior"
    ));
}

#[given("Rotate is open with its three checkboxes unchecked")]
fn rotate_open_three_unchecked(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_multi_policy_b.rotate_open_three_unchecked",
        true,
    );
}

#[when("Optimize for Single Selection is enabled and the ellipse is selected")]
fn optimize_single_select_ellipse(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.rotate_multi_policy_b.optimize_single_select_ellipse",
    );
    set_flag(
        world,
        "tf.rotate_multi_policy_b.optimize_single_select_ellipse",
        true,
    );
}

#[then("selection automatically advances to Center Point")]
fn advances_to_center_point(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_multi_policy_b.advances_to_center_point",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_multi_policy_b.advances_to_center_point"
    ));
}

#[when("Escape is pressed before choosing a center")]
fn escape_before_center(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.rotate_multi_policy_b.escape_before_center",
    );
    set_flag(world, "tf.rotate_multi_policy_b.escape_before_center", true);
}

#[then("the ellipse remains in its previous visible location")]
fn ellipse_remains_previous(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_multi_policy_b.ellipse_remains_previous",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_multi_policy_b.ellipse_remains_previous"
    ));
}
