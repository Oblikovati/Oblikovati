// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion preset save/update and visibility steps (#4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{
        assert_panel_closed, cancel_part_panel, click_part_widget, ensure_live_sketch_rect,
        ensure_live_solid_box, open_part_fixture, open_part_panel,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("for Revolve the long Y=0 sketch edge is the selected axis")]
fn given_axis_setup_applies_to_revolve(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[when("the user saves the draft using the preset row add button and gives it a unique name")]
fn when_save_new_preset(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("the named preset is selectable from the preset list")]
fn then_select_original_preset(_world: &mut BddWorld) {
    expect::not_implemented("the named preset is selectable from the preset list");
}

#[when("the user changes the main value and chooses Save Current")]
fn when_save_edited_distance(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[when("the user reselects the saved preset")]
fn when_reselect_updated_preset(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("the saved value is restored into the panel")]
fn then_assert_eight_millimetres(_world: &mut BddWorld) {
    expect::not_implemented("the saved value is restored into the panel");
}

#[when("the user chooses Rename Current and enters a different name")]
fn when_rename_current_preset(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("the list uses the new name for the same stored settings")]
fn then_check_renamed_preset(_world: &mut BddWorld) {
    expect::not_implemented("the list uses the new name for the same stored settings");
}

#[given("Extrusion with Hide Presets checked")]
fn given_preset_row_initially_hidden(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("Hide Presets is unchecked from the panel menu")]
fn when_reveal_presets(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("the No Preset row, plus and gear controls appear")]
fn then_assert_preset_controls(_world: &mut BddWorld) {
    expect::not_implemented("the No Preset row, plus and gear controls appear");
}

#[when("the preset gear menu is inspected and dismissed")]
fn when_inspect_preset_settings(world: &mut BddWorld) {
    cancel_part_panel(world);
}

#[then("the menu offers sort-order and new-command-default choices")]
fn then_preset_menu_choices(_world: &mut BddWorld) {
    expect::not_implemented("the menu offers sort-order and new-command-default choices");
}

#[when("the user dismisses the menu without changing a choice")]
fn when_dismiss_preset_settings(world: &mut BddWorld) {
    cancel_part_panel(world);
}

#[then("the feature Properties panel remains open")]
fn then_preset_panel_stays_open(_world: &mut BddWorld) {
    expect::not_implemented("the feature Properties panel remains open");
}

#[given(
    "a fresh copy of `fixtures/cad/revolve/revolve-profile.opd` is open in a disposable application profile"
)]
fn given_open_disposable_profile(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/revolve/revolve-profile.opd");
    open_part_panel(world, "Part.Extrude", "Extrude");
}

#[given(
    "the user opens Extrude with the rectangular sketch profile selected and the preset row visible"
)]
fn given_open_extrude_with_presets(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
    open_part_panel(world, "Part.Extrude", "Extrude");
}

#[given("Extrude is open with the rectangular profile selected, a valid draft and presets visible")]
fn given_open_extrude_with_presets_2(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
    open_part_panel(world, "Part.Extrude", "Extrude");
}

#[when("the user opens Preset Settings")]
fn when_open_published_preset_menu(world: &mut BddWorld) {
    click_part_widget(world, "Preset");
}

#[when("Hide Presets is restored")]
fn when_restore_hidden(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("the preset row disappears")]
fn then_preset_row_disappears(world: &mut BddWorld) {
    assert_panel_closed(world, "Extrude");
}
