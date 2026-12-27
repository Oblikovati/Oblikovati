// SPDX-License-Identifier: GPL-2.0-only
//! The preset that a new Extrude or Revolve starts with, and the removal of a preset (#4305, #4424).

use crate::{
    steps::part::{
        panel,
        preset_ops::{self, main_field, open_command, open_draft},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(regex = r"^the rectangular sketch profile is selected for (Extrude|Revolve)$")]
fn given_prepare_profile_for_default(world: &mut BddWorld, command: String) {
    open_draft(world, &command);
    preset_ops::set_row_shown(world, true);
}

#[given(
    regex = r"^the user saves a (Extrude|Revolve) preset with (?:Distance A|Angle A) set to (\d+) (mm|deg)(?:rees)?$"
)]
fn given_save_preset_with_value(world: &mut BddWorld, command: String, size: String, unit: String) {
    panel::enter(world, main_field(&command), &format!("{size} {unit}"));
    preset_ops::save_new(world);
}

#[given(
    regex = r"^the user accepts (Extrude|Revolve) with (?:Distance A|Angle A) set to (\d+) (mm|deg)(?:rees)?$"
)]
fn given_accept_with_value(world: &mut BddWorld, command: String, size: String, unit: String) {
    panel::enter(world, main_field(&command), &format!("{size} {unit}"));
    panel::accept(world, &command);
}

#[given(
    regex = r"^the user reopens (Extrude|Revolve), reveals the preset row and selects the saved preset$"
)]
fn given_reselect_saved_default(world: &mut BddWorld, command: String) {
    panel::open(world, &format!("Create.{command}"), &command);
    preset_ops::set_row_shown(world, true);
    let name = world.part.presets[0].clone();
    preset_ops::select(world, &name);
}

#[when(
    regex = r"^the user chooses (No Preset|Last Used|Use Current Preset) as the new-command default$"
)]
fn when_choose_default(world: &mut BddWorld, default: String) {
    preset_ops::settings_row(world, &default);
}

#[when("the user cancels the uncommitted command draft")]
fn when_cancel_preset_draft(world: &mut BddWorld) {
    panel::cancel_open(world);
}

#[when(regex = r"^the user opens (Extrude|Revolve) for a new feature$")]
fn when_open_new_feature(world: &mut BddWorld, command: String) {
    panel::open(world, &format!("Create.{command}"), &command);
}

/// The main value of the new panel, for the command that is open.
fn starts_with(world: &mut BddWorld, [length, angle]: [&str; 2]) {
    let command = open_command(world);
    let value = [angle, length][usize::from(command == "Extrude")];
    panel::field_holds(world, main_field(command), value);
}

#[then("the panel starts with the command's built-in settings")]
fn then_starts_with_builtin_value(world: &mut BddWorld) {
    starts_with(world, ["10 mm", "360 deg"]);
    preset_ops::holds_none(world);
}

#[then("the panel starts with the last-used command settings")]
fn then_starts_with_last_used_value(world: &mut BddWorld) {
    starts_with(world, ["12 mm", "180 deg"]);
    preset_ops::holds_none(world);
}

#[then("the panel starts with the chosen named preset's settings")]
fn then_starts_with_named_value(world: &mut BddWorld) {
    starts_with(world, ["8 mm", "90 deg"]);
    let name = world.part.presets[0].clone();
    preset_ops::holds(world, &name);
}

#[given(
    "the user saves two uniquely named presets and selects the first in the command's Properties panel"
)]
fn given_save_two_presets(world: &mut BddWorld) {
    let first = preset_ops::save_new(world);
    let second = preset_ops::save_new(world);
    assert_ne!(first, second, "each preset has its own name");
    preset_ops::select(world, &first);
}

#[when("the user chooses Delete Current and confirms removal if prompted")]
fn when_remove_first_preset(world: &mut BddWorld) {
    preset_ops::settings_row(world, "Delete Current Preset");
}

#[then("that name is absent from the preset list")]
fn then_first_preset_is_absent(world: &mut BddWorld) {
    preset_ops::holds_none(world);
    // The second name is the first one with a number, thus the rows must be compared in full.
    let first = world.part.presets[0].clone();
    preset_ops::not_listed(world, &first);
}

#[then("other presets remain available")]
fn then_second_preset_keeps_its_settings(world: &mut BddWorld) {
    let second = world.part.presets[1].clone();
    preset_ops::select(world, &second);
}
