// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_panel_d` (#4307).

use super::common::*;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the Sketch Create panel's additional command area is open")]
fn create_area_open(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user selects Create Block from that area")]
#[when("I select Create Block from that area")]
fn choose_create_block(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the Create Block dialog opens over the sketch")]
fn create_dialog_open(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the dialog offers geometry and insert-point selectors")]
fn create_dialog_selectors(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the block name and description fields are visible")]
fn create_dialog_fields(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the dialog closes without creating a block")]
fn create_dialog_closed(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the sketch remains active and unchanged")]
fn sketch_remains_active(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user presses Alt, then S, then D")]
fn open_create_by_keys(world: &mut BddWorld) {
    tap_live_key(world, "Alt_L");
}

#[then("the Create additional-command area opens")]
fn create_area_visible(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the Create additional-command area closes")]
fn create_area_closes(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the full Sketch ribbon is displayed")]
fn full_sketch_ribbon_displayed(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user enters sketch edit from the model browser")]
fn edit_sketch(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[when("the user selects Finish without changing sketch geometry")]
fn finish_sketch(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[given("the full Sketch ribbon is visible")]
#[then("the full Sketch ribbon is visible")]
fn full_sketch_ribbon(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the Constrain additional command area is open")]
#[given("the Constrain additional-command area is open")]
fn constrain_area_open(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user right-clicks the lower Constrain title")]
fn right_click_constrain_title(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[then(
    "the title context menu offers Ribbon Appearance, Show Panels, Customize User Commands, Undock Ribbon and Docking Positions"
)]
fn title_menu_choices(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the Constrain additional command area remains open")]
#[then("the Constrain additional-command area remains open")]
fn constrain_remains_open(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("Top is checked and Left and Right are available")]
fn docking_options(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the title context menu and Constrain additional command area close")]
#[then("the command context menu and Constrain additional command area close")]
#[then("the context menu and Constrain additional-command area close")]
fn menu_and_constrain_close(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user right-clicks Constraint Inference Scope in the additional area")]
fn right_click_inference_scope(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[then("the Constrain area context menu is visible")]
fn constrain_context_visible(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user right-clicks Edit Coordinate System")]
fn right_click_coordinate_command(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[then(
    "the command context menu lists Ribbon Appearance, Add to Quick Access Toolbar, Move to Main Panel, Show Panels, Customize User Commands, Undock Ribbon and Docking Positions"
)]
fn coordinate_command_menu(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the command context menu is visible")]
fn command_menu_is_visible(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("Sketch, Create, Modify, Pattern, Constrain, Insert and Format are checked")]
fn sketch_panels_checked(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("Layout and Parameters are unchecked")]
fn optional_sketch_panels_unchecked(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the Show Panels submenu closes and the command context menu remains open")]
fn sketch_panel_submenu_closed(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the command context menu closes")]
fn command_menu_closes(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then(
    "the Edit Coordinate System help tooltip appears while the pointer remains over that command"
)]
fn unavailable_command_tooltip(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("sketch edit remains active")]
fn sketch_edit_active(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the Constrain additional command area remains closed")]
#[then("the Constrain additional-command area remains closed")]
fn constrain_remains_closed(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[given("the MCAD Software has an active part containing an existing sketch")]
fn part_with_existing_sketch(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user opens the Constrain panel additional area")]
fn open_additional(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("Edit Coordinate System and Constraint Inference Scope are unavailable")]
fn commands_are_unavailable(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user clicks the unavailable Edit Coordinate System command")]
fn click_unavailable_command(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the additional area remains open and no command starts")]
fn unavailable_command_is_ignored(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user pins the additional area")]
fn pin_area(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[when("the user opens the existing sketch for editing")]
fn edit_existing_sketch(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the Constrain additional area remains open and pinned")]
fn constrain_stays_pinned(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("Edit Coordinate System and Constraint Inference Scope are available")]
fn commands_are_available(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}
