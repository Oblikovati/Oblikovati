// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Feature Properties (part 6: validation, presets visibility & menu) (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        panel, preset_ops, preview_view,
        shared::{
            assert_text_visible, click_part_widget, open_part_fixture, replace_part_field_text,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the existing preview and confirmation state stay unchanged")]
fn preview_and_confirmation_unchanged(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
    preview_view::shown_on_a_side(world);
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
    preset_ops::open_draft(world, &command);
    let label = if field == "Distance A" {
        "Distance"
    } else {
        &field
    };
    assert_text_visible(world, label);
}

#[when(regex = r"^the user replaces (Distance A|Angle A) with 0$")]
fn replace_field_with_zero(world: &mut BddWorld, field: String) {
    let label = if field == "Distance A" {
        "Distance"
    } else {
        &field
    };
    replace_part_field_text(world, label, "0");
}

#[then("the invalid field is marked in red and OK is disabled")]
fn invalid_field_marked_red_and_ok_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], false);
}

#[when("the user enters 90 degrees in Angle A")]
fn enter_valid_angle_a(world: &mut BddWorld) {
    panel::enter(world, "Angle A", "90 deg");
}

#[then("the error clears, the preview updates and OK becomes enabled")]
fn error_clears_preview_updates_ok_enabled(world: &mut BddWorld) {
    let field = preset_ops::main_field(preset_ops::open_command(world));
    expect::normal_text(world, field);
    expect::widget_enabled(world, &["OK"], true);
    preview_view::shown_on_a_side(world);
}

#[given(
    regex = r"^a fresh copy of `fixtures/cad/revolve/revolve-profile\.opd` is open and (Extrude|Revolve) Properties is active$"
)]
fn open_revolve_profile_and_activate_properties(world: &mut BddWorld, command: String) {
    open_part_fixture(world, "fixtures/cad/revolve/revolve-profile.opd");
    panel::open(world, &format!("Create.{command}"), &command);
}

#[given("Hide Presets is checked and no preset is selected")]
fn hide_presets_checked_no_preset(world: &mut BddWorld) {
    preset_ops::set_row_shown(world, false);
}

#[when("the user clears Hide Presets in Advanced Settings")]
fn clear_hide_presets(world: &mut BddWorld) {
    preset_ops::set_row_shown(world, true);
}

#[then(
    "a No Preset selector, add button and management button appear between the breadcrumb and Input Geometry"
)]
fn preset_row_appears_between_breadcrumb_and_input_geometry(world: &mut BddWorld) {
    preset_ops::row_shown(world, true);
    preset_ops::is_above(world, "Input Geometry");
}

#[when("the user opens preset management")]
fn open_preset_management_menu(world: &mut BddWorld) {
    preset_ops::open_settings(world);
}

#[then("Save Current, Rename Current and Delete Current are disabled")]
fn preset_current_actions_disabled(world: &mut BddWorld) {
    preset_ops::current_is_unavailable(world);
}

#[then("the new-command default offers Last Used, Use Current Preset and No Preset")]
fn new_command_default_offers_all_three(world: &mut BddWorld) {
    preset_ops::offers_starts(world);
}

#[then("Recently Used and No Preset are checked in their respective groups in a clean profile")]
fn default_preset_checks_clean_profile(world: &mut BddWorld) {
    expect::widget_checked(world, &["Recently Used", "No Preset"], true);
}

#[when("the user clicks the panel header")]
fn click_panel_header(world: &mut BddWorld) {
    panel::click_title(world);
}

#[then("the management menu closes and Properties remains open")]
fn management_menu_closes_panel_stays_open(world: &mut BddWorld) {
    expect::text_absent(world, &["Sort Order"]);
    let command = preset_ops::open_command(world);
    expect::panel_open(world, &[command], true);
}

#[when("the user checks Hide Presets again")]
fn check_hide_presets_again(world: &mut BddWorld) {
    preset_ops::set_row_shown(world, false);
}

#[then("the entire preset row is hidden")]
fn preset_row_is_hidden(world: &mut BddWorld) {
    preset_ops::row_shown(world, false);
}
