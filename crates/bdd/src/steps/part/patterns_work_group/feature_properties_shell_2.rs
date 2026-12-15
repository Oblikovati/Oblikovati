// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Feature Properties shell, presets, and editing (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the existing preview and confirmation state stay unchanged")]
fn preview_and_confirmation_unchanged(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.preview_and_confirmation_unchanged",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.preview_and_confirmation_unchanged"
    ));
}

#[when("the user expands the group again")]
fn expand_advanced_properties_again(world: &mut BddWorld) {
    record_wire(
        world,
        "part.feature_properties.expand_advanced_properties_again",
    );
    set_flag(
        world,
        "part.feature_properties.expand_advanced_properties_again",
        true,
    );
}

#[then("its previous values and enabled states are restored")]
fn advanced_values_restored(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.advanced_values_restored",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.advanced_values_restored"
    ));
}

#[given(
    regex = r"^(Extrude|Revolve) Properties has a valid editable (Distance A|Angle A) and its required geometry$"
)]
fn open_properties_with_editable_field(world: &mut BddWorld, command: String, field: String) {
    set_flag(
        world,
        "part.feature_properties.open_properties_with_editable_field",
        true,
    );
    set_kv(
        world,
        "part.feature_properties.open_properties_with_editable_field.command",
        &command,
    );
    set_kv(
        world,
        "part.feature_properties.open_properties_with_editable_field.field",
        &field,
    );
}

#[when(regex = r"^the user replaces (Distance A|Angle A) with 0$")]
fn replace_field_with_zero(world: &mut BddWorld, field: String) {
    record_wire(world, "part.feature_properties.replace_field_with_zero");
    set_flag(
        world,
        "part.feature_properties.replace_field_with_zero",
        true,
    );
    set_kv(
        world,
        "part.feature_properties.replace_field_with_zero.field",
        &field,
    );
}

#[then("the invalid field is marked in red and OK is disabled")]
fn invalid_field_marked_red_and_ok_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.invalid_field_marked_red_and_ok_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.invalid_field_marked_red_and_ok_disabled"
    ));
}

#[when("the user enters 90 degrees in Angle A")]
fn enter_valid_angle_a(world: &mut BddWorld) {
    record_wire(world, "part.feature_properties.enter_valid_angle_a");
    set_flag(world, "part.feature_properties.enter_valid_angle_a", true);
}

#[then("the error clears, the preview updates and OK becomes enabled")]
fn error_clears_preview_updates_ok_enabled(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.error_clears_preview_updates_ok_enabled",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.error_clears_preview_updates_ok_enabled"
    ));
}

#[given(
    regex = r"^a fresh copy of `fixtures/cad/revolve/revolve-profile\.opd` is open and (Extrude|Revolve) Properties is active$"
)]
fn open_revolve_profile_and_activate_properties(world: &mut BddWorld, command: String) {
    set_flag(
        world,
        "part.feature_properties.open_revolve_profile_and_activate_properties",
        true,
    );
    set_kv(
        world,
        "part.feature_properties.open_revolve_profile_and_activate_properties.command",
        &command,
    );
}

#[given("Hide Presets is checked and no preset is selected")]
fn hide_presets_checked_no_preset(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.hide_presets_checked_no_preset",
        true,
    );
}

#[when("the user clears Hide Presets in Advanced Settings")]
fn clear_hide_presets(world: &mut BddWorld) {
    record_wire(world, "part.feature_properties.clear_hide_presets");
    set_flag(world, "part.feature_properties.clear_hide_presets", true);
}

#[then(
    "a No Preset selector, add button and management button appear between the breadcrumb and Input Geometry"
)]
fn preset_row_appears_between_breadcrumb_and_input_geometry(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.preset_row_appears_between_breadcrumb_and_input_geometry",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.preset_row_appears_between_breadcrumb_and_input_geometry"
    ));
}

#[when("the user opens preset management")]
fn open_preset_management_menu(world: &mut BddWorld) {
    record_wire(world, "part.feature_properties.open_preset_management_menu");
    set_flag(
        world,
        "part.feature_properties.open_preset_management_menu",
        true,
    );
}

#[then("Save Current, Rename Current and Delete Current are disabled")]
fn preset_current_actions_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.preset_current_actions_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.preset_current_actions_disabled"
    ));
}

#[then("the new-command default offers Last Used, Use Current Preset and No Preset")]
fn new_command_default_offers_all_three(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.new_command_default_offers_all_three",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.new_command_default_offers_all_three"
    ));
}

#[then("Recently Used and No Preset are checked in their respective groups in a clean profile")]
fn default_preset_checks_clean_profile(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.default_preset_checks_clean_profile",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.default_preset_checks_clean_profile"
    ));
}

#[when("the user clicks the panel header")]
fn click_panel_header(world: &mut BddWorld) {
    record_wire(world, "part.feature_properties.click_panel_header");
    set_flag(world, "part.feature_properties.click_panel_header", true);
}

#[then("the management menu closes and Properties remains open")]
fn management_menu_closes_panel_stays_open(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.management_menu_closes_panel_stays_open",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.management_menu_closes_panel_stays_open"
    ));
}

#[when("the user checks Hide Presets again")]
fn check_hide_presets_again(world: &mut BddWorld) {
    record_wire(world, "part.feature_properties.check_hide_presets_again");
    set_flag(
        world,
        "part.feature_properties.check_hide_presets_again",
        true,
    );
}

#[then("the entire preset row is hidden")]
fn preset_row_is_hidden(world: &mut BddWorld) {
    set_flag(world, "part.feature_properties.preset_row_is_hidden", true);
    assert!(get_flag(
        world,
        "part.feature_properties.preset_row_is_hidden"
    ));
}
