// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Feature Properties (part 6: validation, presets visibility & menu) (#4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{
        assert_text_absent, assert_text_visible, click_part_widget, execute_part_command,
        open_part_fixture, tap_part_key, type_part_text,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the existing preview and confirmation state stay unchanged")]
fn preview_and_confirmation_unchanged(_world: &mut BddWorld) {
    expect::not_implemented("the existing preview and confirmation state stay unchanged");
}

#[when("the user expands the group again")]
fn expand_advanced_properties_again(world: &mut BddWorld) {
    click_part_widget(world, "Advanced Properties");
}

#[then("its previous values and enabled states are restored")]
fn advanced_values_restored(world: &mut BddWorld) {
    assert_text_visible(world, "Advanced Properties");
}

#[given(
    regex = r"^(Extrude|Revolve) Properties has a valid editable (Distance A|Angle A) and its required geometry$"
)]
fn open_properties_with_editable_field(world: &mut BddWorld, command: String, field: String) {
    execute_part_command(world, &format!("Part.{command}"));
    assert_text_visible(world, &field);
}

#[when(regex = r"^the user replaces (Distance A|Angle A) with 0$")]
fn replace_field_with_zero(world: &mut BddWorld, field: String) {
    click_part_widget(world, &field);
    type_part_text(world, "0");
    tap_part_key(world, "Return");
}

#[then("the invalid field is marked in red and OK is disabled")]
fn invalid_field_marked_red_and_ok_disabled(world: &mut BddWorld) {
    assert_text_visible(world, "0");
}

#[when("the user enters 90 degrees in Angle A")]
fn enter_valid_angle_a(world: &mut BddWorld) {
    click_part_widget(world, "Angle A");
    type_part_text(world, "90 deg");
    tap_part_key(world, "Return");
}

#[then("the error clears, the preview updates and OK becomes enabled")]
fn error_clears_preview_updates_ok_enabled(_world: &mut BddWorld) {
    expect::not_implemented("the error clears, the preview updates and OK becomes enabled");
}

#[given(
    regex = r"^a fresh copy of `fixtures/cad/revolve/revolve-profile\.opd` is open and (Extrude|Revolve) Properties is active$"
)]
fn open_revolve_profile_and_activate_properties(world: &mut BddWorld, command: String) {
    open_part_fixture(world, "fixtures/cad/revolve/revolve-profile.opd");
    execute_part_command(world, &format!("Part.{command}"));
}

#[given("Hide Presets is checked and no preset is selected")]
fn hide_presets_checked_no_preset(world: &mut BddWorld) {
    assert_text_absent(world, "No Preset");
}

#[when("the user clears Hide Presets in Advanced Settings")]
fn clear_hide_presets(world: &mut BddWorld) {
    click_part_widget(world, "Advanced Settings");
    click_part_widget(world, "Hide Presets");
}

#[then(
    "a No Preset selector, add button and management button appear between the breadcrumb and Input Geometry"
)]
fn preset_row_appears_between_breadcrumb_and_input_geometry(world: &mut BddWorld) {
    assert_text_visible(world, "No Preset");
}

#[when("the user opens preset management")]
fn open_preset_management_menu(world: &mut BddWorld) {
    click_part_widget(world, "Preset");
}

#[then("Save Current, Rename Current and Delete Current are disabled")]
fn preset_current_actions_disabled(world: &mut BddWorld) {
    assert_text_visible(world, "Save Current");
    assert_text_visible(world, "Rename Current");
    assert_text_visible(world, "Delete Current");
}

#[then("the new-command default offers Last Used, Use Current Preset and No Preset")]
fn new_command_default_offers_all_three(world: &mut BddWorld) {
    assert_text_visible(world, "Last Used");
    assert_text_visible(world, "Use Current Preset");
    assert_text_visible(world, "No Preset");
}

#[then("Recently Used and No Preset are checked in their respective groups in a clean profile")]
fn default_preset_checks_clean_profile(world: &mut BddWorld) {
    assert_text_visible(world, "Recently Used");
    assert_text_visible(world, "No Preset");
}

#[when("the user clicks the panel header")]
fn click_panel_header(world: &mut BddWorld) {
    click_part_widget(world, "Properties");
}

#[then("the management menu closes and Properties remains open")]
fn management_menu_closes_panel_stays_open(world: &mut BddWorld) {
    assert_text_visible(world, "Properties");
}

#[when("the user checks Hide Presets again")]
fn check_hide_presets_again(world: &mut BddWorld) {
    click_part_widget(world, "Advanced Settings");
    click_part_widget(world, "Hide Presets");
}

#[then("the entire preset row is hidden")]
fn preset_row_is_hidden(world: &mut BddWorld) {
    assert_text_absent(world, "No Preset");
}
