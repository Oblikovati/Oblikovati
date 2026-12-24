// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion preset default and removal steps (#4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{
        accept_part_panel, cancel_part_panel, click_part_widget, ensure_live_sketch_rect,
        ensure_live_solid_box, open_part_panel,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the rectangular sketch profile is selected for Extrude")]
fn given_prepare_profile_for_default(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[given("the user saves a Extrude preset with Distance A set to 8 mm")]
fn given_save_eight_millimetre_default(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Extrude", "Extrude");
}

#[given("the user accepts Extrude with Distance A set to 12 mm")]
fn given_accept_twelve_millimetre_last_use(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Extrude", "Extrude");
}

#[given("the user reopens Extrude, reveals the preset row and selects the saved preset")]
fn given_reselect_saved_default(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Extrude", "Extrude");
}

#[when(
    regex = r"^the user chooses (No Preset|Last Used|Use Current Preset) as the new-command default$"
)]
fn when_choose_extrude_default(world: &mut BddWorld, default: String) {
    click_part_widget(world, &default);
}

#[when("the user cancels the uncommitted command draft")]
fn when_cancel_preset_draft(world: &mut BddWorld) {
    cancel_part_panel(world);
}

#[when("the user opens Extrude for a new feature")]
fn when_open_new_extrude(world: &mut BddWorld) {
    open_part_panel(world, "Part.Extrude", "Extrude");
}

#[then("the panel starts with the command's built-in settings")]
fn then_starts_with_builtin_distance(_world: &mut BddWorld) {
    expect::not_implemented("the panel starts with the command's built-in settings");
}

#[then("the panel starts with the last-used command settings")]
fn then_starts_with_last_used_distance(_world: &mut BddWorld) {
    expect::not_implemented("the panel starts with the last-used command settings");
}

#[then("the panel starts with the chosen named preset's settings")]
fn then_starts_with_named_distance(_world: &mut BddWorld) {
    expect::not_implemented("the panel starts with the chosen named preset's settings");
}

#[given(
    "the user saves two uniquely named presets and selects the first in the command's Properties panel"
)]
fn given_save_two_presets(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Extrude", "Extrude");
}

#[when("the user chooses Delete Current and confirms removal if prompted")]
fn when_remove_first_preset(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("that name is absent from the preset list")]
fn then_first_preset_is_absent(_world: &mut BddWorld) {
    expect::not_implemented("that name is absent from the preset list");
}

#[then("other presets remain available")]
fn then_second_preset_keeps_its_settings(_world: &mut BddWorld) {
    expect::not_implemented("other presets remain available");
}
