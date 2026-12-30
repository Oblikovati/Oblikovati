// SPDX-License-Identifier: GPL-2.0-only
//! Save, change, and rename a preset, and show or hide the row of presets (#4305, #4424).

use crate::{
    steps::{
        expect,
        part::{
            panel,
            preset_ops::{self, main_field, open_command, open_draft},
            shared::open_part_fixture,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const NEW_NAME: &str = "Rib plate";

#[given("for Revolve the long Y=0 sketch edge is the selected axis")]
fn given_axis_setup_applies_to_revolve(world: &mut BddWorld) {
    if open_command(world) == "Revolve" {
        expect::field_value(world, "Axis", "1/1");
    }
}

#[when("the user saves the draft using the preset row add button and gives it a unique name")]
fn when_save_new_preset(world: &mut BddWorld) {
    preset_ops::save_new(world);
}

#[then("the named preset is selectable from the preset list")]
fn then_select_original_preset(world: &mut BddWorld) {
    let name = world.part.presets[0].clone();
    preset_ops::select_none(world);
    preset_ops::select(world, &name);
}

/// A value of the main field that is not the first one.
fn changed_value(world: &BddWorld) -> (&'static str, &'static str) {
    let command = open_command(world);
    let value = ["120 deg", "8 mm"][usize::from(command == "Extrude")];
    (main_field(command), value)
}

#[when("the user changes the main value and chooses Save Current")]
fn when_save_edited_distance(world: &mut BddWorld) {
    let (field, value) = changed_value(world);
    panel::reveal(world, field);
    panel::enter(world, field, value);
    preset_ops::settings_row(world, "Save Current Preset");
}

#[when("the user reselects the saved preset")]
fn when_reselect_updated_preset(world: &mut BddWorld) {
    let (field, _) = changed_value(world);
    preset_ops::select_none(world);
    let other = ["30 deg", "3 mm"][usize::from(field == "Distance")];
    panel::enter(world, field, other);
    let name = world.part.presets[0].clone();
    preset_ops::select(world, &name);
}

#[then("the saved value is restored into the panel")]
fn then_assert_saved_value(world: &mut BddWorld) {
    let (field, value) = changed_value(world);
    panel::field_holds(world, field, value);
}

#[when("the user chooses Rename Current and enters a different name")]
fn when_rename_current_preset(world: &mut BddWorld) {
    preset_ops::rename(world, NEW_NAME);
}

#[then("the list uses the new name for the same stored settings")]
fn then_check_renamed_preset(world: &mut BddWorld) {
    let before = world.part.presets[0].clone();
    preset_ops::not_listed(world, &before);
    let (field, value) = changed_value(world);
    preset_ops::select_none(world);
    preset_ops::select(world, NEW_NAME);
    panel::field_holds(world, field, value);
}

#[given("Extrusion with Hide Presets checked")]
fn given_preset_row_initially_hidden(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/revolve/revolve-profile.opd");
    open_draft(world, "Extrude");
    preset_ops::set_row_shown(world, false);
}

#[when("Hide Presets is unchecked from the panel menu")]
fn when_reveal_presets(world: &mut BddWorld) {
    preset_ops::set_row_shown(world, true);
}

#[then("the No Preset row, plus and gear controls appear")]
fn then_assert_preset_controls(world: &mut BddWorld) {
    preset_ops::row_shown(world, true);
}

#[when("the preset gear menu is inspected and dismissed")]
fn when_inspect_preset_settings(world: &mut BddWorld) {
    preset_ops::open_settings(world);
    preset_ops::offers_orders(world);
    preset_ops::offers_starts(world);
    preset_ops::dismiss_settings(world);
}

#[then("the menu offers sort-order and new-command-default choices")]
fn then_preset_menu_choices(world: &mut BddWorld) {
    preset_ops::offers_orders(world);
    preset_ops::offers_starts(world);
}

#[when("the user dismisses the menu without changing a choice")]
fn when_dismiss_preset_settings(world: &mut BddWorld) {
    preset_ops::dismiss_settings(world);
}

#[then("the feature Properties panel remains open")]
fn then_preset_panel_stays_open(world: &mut BddWorld) {
    expect::panel_open(world, &["Extrude"], true);
}

#[given(
    "a fresh copy of `fixtures/cad/revolve/revolve-profile.opd` is open in a disposable application profile"
)]
fn given_open_disposable_profile(world: &mut BddWorld) {
    // Each run of the application has its own folder for the settings of the user.
    open_part_fixture(world, "fixtures/cad/revolve/revolve-profile.opd");
}

#[given(
    "the user opens Extrude with the rectangular sketch profile selected and the preset row visible"
)]
#[given("Extrude is open with the rectangular profile selected, a valid draft and presets visible")]
fn given_open_extrude_with_presets(world: &mut BddWorld) {
    open_draft(world, "Extrude");
    preset_ops::set_row_shown(world, true);
}

#[when("the user opens Preset Settings")]
fn when_open_published_preset_menu(world: &mut BddWorld) {
    preset_ops::open_settings(world);
}

#[when("Hide Presets is restored")]
fn when_restore_hidden(world: &mut BddWorld) {
    preset_ops::set_row_shown(world, false);
}

#[then("the preset row disappears")]
fn then_preset_row_disappears(world: &mut BddWorld) {
    preset_ops::row_shown(world, false);
}
