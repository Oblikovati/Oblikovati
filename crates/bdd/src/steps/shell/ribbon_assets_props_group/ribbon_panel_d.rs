// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_panel_d` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the Sketch Create panel's additional command area is open")]
fn create_area_open(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "create_area_open");
}

#[when("the user selects Create Block from that area")]
#[when("I select Create Block from that area")]
fn choose_create_block(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "choose_create_block");
}

#[then("the Create Block dialog opens over the sketch")]
fn create_dialog_open(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "create_dialog_open");
}

#[then("the dialog offers geometry and insert-point selectors")]
fn create_dialog_selectors(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "create_dialog_selectors");
}

#[then("the block name and description fields are visible")]
fn create_dialog_fields(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "create_dialog_fields");
}

#[then("the dialog closes without creating a block")]
fn create_dialog_closed(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "create_dialog_closed");
}

#[then("the sketch remains active and unchanged")]
fn sketch_remains_active(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "sketch_remains_active");
}

#[when("the user presses Alt, then S, then D")]
fn open_create_by_keys(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "open_create_by_keys");
}

#[then("the Create additional-command area opens")]
fn create_area_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "create_area_visible");
}

#[then("the Create additional-command area closes")]
fn create_area_closes(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "create_area_closes");
}

#[then("the full Sketch ribbon is displayed")]
fn full_sketch_ribbon_displayed(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "full_sketch_ribbon_displayed");
}

#[when("the user enters sketch edit from the model browser")]
fn edit_sketch(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "edit_sketch");
}

#[when("the user selects Finish without changing sketch geometry")]
fn finish_sketch(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "finish_sketch");
}

#[given("the full Sketch ribbon is visible")]
#[then("the full Sketch ribbon is visible")]
fn full_sketch_ribbon(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "full_sketch_ribbon");
    step_check(world, "ribbon_panel", "full_sketch_ribbon");
}

#[given("the Constrain additional command area is open")]
#[given("the Constrain additional-command area is open")]
fn constrain_area_open(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "constrain_area_open");
}

#[when("the user right-clicks the lower Constrain title")]
fn right_click_constrain_title(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "right_click_constrain_title");
}

#[then(
    "the title context menu offers Ribbon Appearance, Show Panels, Customize User Commands, Undock Ribbon and Docking Positions"
)]
fn title_menu_choices(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "title_menu_choices");
}

#[then("the Constrain additional command area remains open")]
#[then("the Constrain additional-command area remains open")]
fn constrain_remains_open(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "constrain_remains_open");
}

#[then("Top is checked and Left and Right are available")]
fn docking_options(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "docking_options");
}

#[then("the title context menu and Constrain additional command area close")]
#[then("the command context menu and Constrain additional command area close")]
#[then("the context menu and Constrain additional-command area close")]
fn menu_and_constrain_close(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "menu_and_constrain_close");
}

#[when("the user right-clicks Constraint Inference Scope in the additional area")]
fn right_click_inference_scope(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "right_click_inference_scope");
}

#[then("the Constrain area context menu is visible")]
fn constrain_context_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "constrain_context_visible");
}

#[when("the user right-clicks Edit Coordinate System")]
fn right_click_coordinate_command(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "right_click_coordinate_command");
}

#[then(
    "the command context menu lists Ribbon Appearance, Add to Quick Access Toolbar, Move to Main Panel, Show Panels, Customize User Commands, Undock Ribbon and Docking Positions"
)]
fn coordinate_command_menu(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "coordinate_command_menu");
}

#[then("the command context menu is visible")]
fn command_menu_is_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "command_menu_is_visible");
}

#[then("Sketch, Create, Modify, Pattern, Constrain, Insert and Format are checked")]
fn sketch_panels_checked(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "sketch_panels_checked");
}

#[then("Layout and Parameters are unchecked")]
fn optional_sketch_panels_unchecked(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "optional_sketch_panels_unchecked");
}

#[then("the Show Panels submenu closes and the command context menu remains open")]
fn sketch_panel_submenu_closed(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "sketch_panel_submenu_closed");
}

#[then("the command context menu closes")]
fn command_menu_closes(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "command_menu_closes");
}

#[then(
    "the Edit Coordinate System help tooltip appears while the pointer remains over that command"
)]
fn unavailable_command_tooltip(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "unavailable_command_tooltip");
}

#[then("sketch edit remains active")]
fn sketch_edit_active(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "sketch_edit_active");
}

#[then("the Constrain additional command area remains closed")]
#[then("the Constrain additional-command area remains closed")]
fn constrain_remains_closed(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "constrain_remains_closed");
}

#[given("the MCAD Software has an active part containing an existing sketch")]
fn part_with_existing_sketch(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "part_with_existing_sketch");
}

#[when("the user opens the Constrain panel additional area")]
fn open_additional(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "open_additional");
}

#[then("Edit Coordinate System and Constraint Inference Scope are unavailable")]
fn commands_are_unavailable(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "commands_are_unavailable");
}

#[when("the user clicks the unavailable Edit Coordinate System command")]
fn click_unavailable_command(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "click_unavailable_command");
}

#[then("the additional area remains open and no command starts")]
fn unavailable_command_is_ignored(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "unavailable_command_is_ignored");
}

#[when("the user pins the additional area")]
fn pin_area(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "pin_area");
}

#[when("the user opens the existing sketch for editing")]
fn edit_existing_sketch(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "edit_existing_sketch");
}

#[then("the Constrain additional area remains open and pinned")]
fn constrain_stays_pinned(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "constrain_stays_pinned");
}

#[then("Edit Coordinate System and Constraint Inference Scope are available")]
fn commands_are_available(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "commands_are_available");
}
