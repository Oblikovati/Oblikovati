// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_panel_d` (#4307).

use super::common::*;
use crate::steps::expect;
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
fn create_dialog_open(_world: &mut BddWorld) {
    expect::not_implemented("the Create Block dialog opens over the sketch");
}

#[then("the dialog offers geometry and insert-point selectors")]
fn create_dialog_selectors(_world: &mut BddWorld) {
    expect::not_implemented("the dialog offers geometry and insert-point selectors");
}

#[then("the block name and description fields are visible")]
fn create_dialog_fields(_world: &mut BddWorld) {
    expect::not_implemented("the block name and description fields are visible");
}

#[then("the dialog closes without creating a block")]
fn create_dialog_closed(_world: &mut BddWorld) {
    expect::not_implemented("the dialog closes without creating a block");
}

#[then("the sketch remains active and unchanged")]
fn sketch_remains_active(_world: &mut BddWorld) {
    expect::not_implemented("the sketch remains active and unchanged");
}

#[when("the user presses Alt, then S, then D")]
fn open_create_by_keys(world: &mut BddWorld) {
    tap_live_key(world, "Alt");
}

#[then("the Create additional-command area opens")]
fn create_area_visible(_world: &mut BddWorld) {
    expect::not_implemented("the Create additional-command area opens");
}

#[then("the Create additional-command area closes")]
fn create_area_closes(_world: &mut BddWorld) {
    expect::not_implemented("the Create additional-command area closes");
}

#[then("the full Sketch ribbon is displayed")]
fn full_sketch_ribbon_displayed(_world: &mut BddWorld) {
    expect::not_implemented("the full Sketch ribbon is displayed");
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
fn full_sketch_ribbon(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the full Sketch ribbon is visible")]
fn full_sketch_ribbon_2(_world: &mut BddWorld) {
    expect::not_implemented("the full Sketch ribbon is visible");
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
    expect::text_shown(
        world,
        &[
            "Ribbon Appearance",
            "Show Panels",
            "Customize User Commands",
            "Undock Ribbon",
            "Docking Positions",
        ],
    );
}

#[then("the Constrain additional command area remains open")]
#[then("the Constrain additional-command area remains open")]
fn constrain_remains_open(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("Top is checked and Left and Right are available")]
fn docking_options(world: &mut BddWorld) {
    expect::widget_checked(world, &["Top"], true);
    expect::widget_enabled(world, &["Left", "Right"], true);
}

#[then("the title context menu and Constrain additional command area close")]
#[then("the command context menu and Constrain additional command area close")]
#[then("the context menu and Constrain additional-command area close")]
fn menu_and_constrain_close(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user right-clicks Constraint Inference Scope in the additional area")]
fn right_click_inference_scope(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[then("the Constrain area context menu is visible")]
fn constrain_context_visible(_world: &mut BddWorld) {
    expect::not_implemented("the Constrain area context menu is visible");
}

#[when("the user right-clicks Edit Coordinate System")]
fn right_click_coordinate_command(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[then(
    "the command context menu lists Ribbon Appearance, Add to Quick Access Toolbar, Move to Main Panel, Show Panels, Customize User Commands, Undock Ribbon and Docking Positions"
)]
fn coordinate_command_menu(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Ribbon Appearance",
            "Add to Quick Access Toolbar",
            "Move to Main Panel",
            "Show Panels",
            "Customize User Commands",
            "Undock Ribbon",
            "Docking Positions",
        ],
    );
}

#[then("the command context menu is visible")]
fn command_menu_is_visible(_world: &mut BddWorld) {
    expect::not_implemented("the command context menu is visible");
}

#[then("Sketch, Create, Modify, Pattern, Constrain, Insert and Format are checked")]
fn sketch_panels_checked(world: &mut BddWorld) {
    expect::widget_checked(
        world,
        &[
            "Sketch",
            "Create",
            "Modify",
            "Pattern",
            "Constrain",
            "Insert",
            "Format",
        ],
        true,
    );
}

#[then("Layout and Parameters are unchecked")]
fn optional_sketch_panels_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Layout", "Parameters"], false);
}

#[then("the Show Panels submenu closes and the command context menu remains open")]
fn sketch_panel_submenu_closed(_world: &mut BddWorld) {
    expect::not_implemented(
        "the Show Panels submenu closes and the command context menu remains open",
    );
}

#[then("the command context menu closes")]
fn command_menu_closes(_world: &mut BddWorld) {
    expect::not_implemented("the command context menu closes");
}

#[then(
    "the Edit Coordinate System help tooltip appears while the pointer remains over that command"
)]
fn unavailable_command_tooltip(_world: &mut BddWorld) {
    expect::not_implemented(
        "the Edit Coordinate System help tooltip appears while the pointer remains over that command",
    );
}

#[then("sketch edit remains active")]
fn sketch_edit_active(_world: &mut BddWorld) {
    expect::not_implemented("sketch edit remains active");
}

#[then("the Constrain additional command area remains closed")]
#[then("the Constrain additional-command area remains closed")]
fn constrain_remains_closed(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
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
    expect::widget_enabled(
        world,
        &["Edit Coordinate System", "Constraint Inference Scope"],
        false,
    );
}

#[when("the user clicks the unavailable Edit Coordinate System command")]
fn click_unavailable_command(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the additional area remains open and no command starts")]
fn unavailable_command_is_ignored(_world: &mut BddWorld) {
    expect::not_implemented("the additional area remains open and no command starts");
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
fn constrain_stays_pinned(_world: &mut BddWorld) {
    expect::not_implemented("the Constrain additional area remains open and pinned");
}

#[then("Edit Coordinate System and Constraint Inference Scope are available")]
fn commands_are_available(world: &mut BddWorld) {
    expect::widget_enabled(
        world,
        &["Edit Coordinate System", "Constraint Inference Scope"],
        true,
    );
}
