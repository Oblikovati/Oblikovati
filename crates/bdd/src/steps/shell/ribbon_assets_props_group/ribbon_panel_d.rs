// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_panel_d` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I select Create Block from that area")]
fn choose_create_block(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the dialog offers geometry and insert-point selectors")]
fn create_dialog_selectors(_world: &mut BddWorld) {
    expect::not_implemented("the dialog offers geometry and insert-point selectors");
}

#[then("the block name and description fields are visible")]
fn create_dialog_fields(_world: &mut BddWorld) {
    expect::not_implemented("the block name and description fields are visible");
}

#[then("the sketch remains active and unchanged")]
fn sketch_remains_active(_world: &mut BddWorld) {
    expect::not_implemented("the sketch remains active and unchanged");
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

#[then("Top is checked and Left and Right are available")]
fn docking_options(world: &mut BddWorld) {
    expect::widget_checked(world, &["Top"], true);
    expect::widget_enabled(world, &["Left", "Right"], true);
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

#[given("the MCAD Software has an active part containing an existing sketch")]
fn part_with_existing_sketch(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}
