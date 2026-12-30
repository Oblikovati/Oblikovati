// SPDX-License-Identifier: GPL-2.0-only
//! Steps of Rotate with a typed center and with the optimization for one selection in the live window (rotate-09, rotate-21 to rotate-23) (#4430).

use super::{ops, rotate_picks, rotate_state, rotate_tool};
use crate::{
    steps::{
        expect,
        sketch::{assertions, format_text_group::precise_tool},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("no equation-linked conditional contrast is claimed")]
fn no_equation_contrast_claimed(world: &mut BddWorld) {
    // Without a dimension, the scenario cannot show the effect of an equation on the policy.
    let index = ops::active_sketch_index(world);
    let dimensions = assertions::sketch_dimensions(world, index);
    assert!(
        dimensions.is_empty(),
        "dimensions: expected none, got {dimensions:?}"
    );
}

#[given("the diagonal is selected in Rotate and the command is requesting a center")]
#[given("the user opens Rotate, selects the diagonal and requests a rotation center")]
fn diagonal_selected_requesting_center(world: &mut BddWorld) {
    rotate_tool::open(world);
    rotate_picks::only_diagonal(world);
    rotate_tool::request_center(world);
}

#[when("Precise Input is enabled and Absolute selected and Reset to Origin clicked")]
#[given("the user enables Precise Input, selects Absolute and resets to the sketch origin")]
fn precise_enabled_abs_reset_origin(world: &mut BddWorld) {
    rotate_tool::set_option(world, rotate_tool::PRECISE, true);
    // A second click on the check box closes the window again.
    precise_tool::choose_first_mode(world);
    precise_tool::press(world, "Relative reference");
    ops::click_ui(world, "Absolute");
    ops::click_ui(world, "Reset to Origin");
}

#[when("individual keys replace X and Y with zero and Return is pressed")]
fn replace_xy_zero_return(world: &mut BddWorld) {
    rotate_tool::note_center(world, rotate_picks::ORIGIN);
    precise_tool::enter(world, "X", ["0", "0"]);
}

#[then("the toolbar retains X 0 and Y 0 while Angle remains blank and Apply disabled")]
fn toolbar_retains_x0_y0_angle_blank(world: &mut BddWorld) {
    expect::field_value(world, "X", "0");
    expect::field_value(world, "Y", "0");
    rotate_tool::is_blank(world);
}

#[when("the toolbar settings menu is opened")]
fn open_toolbar_settings_menu(world: &mut BddWorld) {
    precise_tool::press(world, "Options");
}

#[then("Pin Mini-Toolbar Position and Auto Fade and Close are listed")]
fn toolbar_menu_items_listed(world: &mut BddWorld) {
    expect::text_shown(world, &["Pin Mini-Toolbar Position", "Auto Fade", "Close"]);
}

#[when("Close is chosen")]
fn toolbar_close_chosen(world: &mut BddWorld) {
    ops::click_ui(world, "Close");
}

#[then("the toolbar disappears and Angle entry with enabled Apply is exposed")]
fn toolbar_gone_angle_exposed(world: &mut BddWorld) {
    expect::dialog_absent(world, rotate_tool::PRECISE);
    rotate_tool::is_at_zero(world);
}

#[then("Precise Input remains checked in this reference")]
fn precise_input_remains_checked(world: &mut BddWorld) {
    rotate_tool::options_are(world, &[rotate_tool::PRECISE], true);
}

#[given("the user enters X 0 and Y 0, presses Return and closes the mini-toolbar")]
fn setup_xy_zero_close_toolbar(world: &mut BddWorld) {
    replace_xy_zero_return(world);
    precise_tool::close(world);
}

#[given("Angle entry is exposed")]
fn angle_entry_exposed(world: &mut BddWorld) {
    rotate_tool::is_at_zero(world);
}

#[then("Angle clears and the displaced steeper line replaces the original diagonal position")]
fn angle_clears_steeper_diagonal(world: &mut BddWorld) {
    rotate_tool::is_blank(world);
    rotate_state::is_turned(world, 15.0);
}

#[then("the horizontal reference remains")]
fn horizontal_reference_remains(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
    rotate_picks::pair(world);
}

#[then("the diagonal returns to its prior visible position")]
fn diagonal_returns_prior(world: &mut BddWorld) {
    rotate_state::is_at(world, 1);
}

#[given("Rotate is open with its three checkboxes unchecked")]
fn rotate_open_three_unchecked(world: &mut BddWorld) {
    rotate_tool::open(world);
    let options = [rotate_tool::PRECISE, "Copy", rotate_tool::OPTIMIZE];
    expect::widget_checked(world, &options, false);
}

#[when("Optimize for Single Selection is enabled and the ellipse is selected")]
fn optimize_single_select_ellipse(world: &mut BddWorld) {
    rotate_tool::set_option(world, rotate_tool::OPTIMIZE, true);
    rotate_picks::ellipse(world);
}

#[then("selection automatically advances to Center Point")]
fn advances_to_center_point(world: &mut BddWorld) {
    rotate_tool::asks_for_center(world);
}

#[when("Escape is pressed before choosing a center")]
fn escape_before_center(world: &mut BddWorld) {
    rotate_tool::escape(world);
}

#[then("the ellipse remains in its previous visible location")]
fn ellipse_remains_previous(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
}
