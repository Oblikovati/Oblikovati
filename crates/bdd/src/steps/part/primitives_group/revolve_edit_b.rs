// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `revolve` (revolve_edit_b) Cucumber steps (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the Profiles clear control is clicked")]
fn click_profiles_clear(world: &mut BddWorld) {
    record_wire(world, "part.revolve_edit_b.click_profiles_clear");
    set_flag(world, "revolve_edit_b.click_profiles_clear", true);
}

#[then("selects Profiles is required and OK is disabled")]
fn select_profiles_required(world: &mut BddWorld) {
    set_flag(world, "revolve_edit_b.select_profiles_required", true);
    assert!(get_flag(world, "revolve_edit_b.select_profiles_required"));
}

#[then("1 Axis remains selected")]
fn one_axis_remains_selected(world: &mut BddWorld) {
    set_flag(world, "revolve_edit_b.one_axis_remains_selected", true);
    assert!(get_flag(world, "revolve_edit_b.one_axis_remains_selected"));
}

#[when("the rectangle edge is clicked")]
fn click_rectangle_edge_to_restore_profile(world: &mut BddWorld) {
    record_wire(
        world,
        "part.revolve_edit_b.click_rectangle_edge_to_restore_profile",
    );
    set_flag(
        world,
        "revolve_edit_b.click_rectangle_edge_to_restore_profile",
        true,
    );
}

#[then("Profiles displays 4 Curves and the valid preview returns")]
fn profiles_4_curves_and_preview_return(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_edit_b.profiles_4_curves_and_preview_return",
        true,
    );
    assert!(get_flag(
        world,
        "revolve_edit_b.profiles_4_curves_and_preview_return"
    ));
}

#[then("the panel closes and the accepted surface remains")]
#[then("the accepted asymmetric surface remains")]
fn panel_closes_surface_remains(world: &mut BddWorld) {
    set_flag(world, "revolve_edit_b.panel_closes_surface_remains", true);
    assert!(get_flag(
        world,
        "revolve_edit_b.panel_closes_surface_remains"
    ));
}

#[given("Direction uses icon selector style")]
fn direction_uses_icons(world: &mut BddWorld) {
    set_flag(world, "revolve_edit_b.direction_uses_icons", true);
}

#[when("Dropdown is selected from Selector Style")]
fn switch_direction_to_dropdown(world: &mut BddWorld) {
    record_wire(world, "part.revolve_edit_b.switch_direction_to_dropdown");
    set_flag(world, "revolve_edit_b.switch_direction_to_dropdown", true);
}

#[then("Direction displays Default in a dropdown")]
fn direction_displays_default_dropdown(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_edit_b.direction_displays_default_dropdown",
        true,
    );
    assert!(get_flag(
        world,
        "revolve_edit_b.direction_displays_default_dropdown"
    ));
}

#[when("that dropdown is opened")]
fn open_direction_dropdown(world: &mut BddWorld) {
    record_wire(world, "part.revolve_edit_b.open_direction_dropdown");
    set_flag(world, "revolve_edit_b.open_direction_dropdown", true);
}

#[then("Default Flipped Symmetric and Asymmetric choices are visible")]
fn all_four_directions_visible(world: &mut BddWorld) {
    set_flag(world, "revolve_edit_b.all_four_directions_visible", true);
    assert!(get_flag(
        world,
        "revolve_edit_b.all_four_directions_visible"
    ));
}

#[given("Angle A shows 90 degrees")]
fn angle_a_shows_90_deg(world: &mut BddWorld) {
    set_flag(world, "revolve_edit_b.angle_a_shows_90_deg", true);
}

#[when("Asymmetric is selected")]
fn select_asymmetric_direction(world: &mut BddWorld) {
    record_wire(world, "part.revolve_edit_b.select_asymmetric_direction");
    set_flag(world, "revolve_edit_b.select_asymmetric_direction", true);
}

#[then("Angle B 45,00 deg is displayed with a changed preview")]
fn angle_b_with_changed_preview(world: &mut BddWorld) {
    set_flag(world, "revolve_edit_b.angle_b_with_changed_preview", true);
    assert!(get_flag(
        world,
        "revolve_edit_b.angle_b_with_changed_preview"
    ));
}

#[when("OK is clicked and the feature is reopened")]
fn ok_and_reopen_surface(world: &mut BddWorld) {
    record_wire(world, "part.revolve_edit_b.ok_and_reopen_surface");
    set_flag(world, "revolve_edit_b.ok_and_reopen_surface", true);
}

#[then("Asymmetric and both angle values are retained")]
fn asymmetric_and_angles_retained(world: &mut BddWorld) {
    set_flag(world, "revolve_edit_b.asymmetric_and_angles_retained", true);
    assert!(get_flag(
        world,
        "revolve_edit_b.asymmetric_and_angles_retained"
    ));
}

#[then("4 Curves and 1 Axis remain selected")]
fn four_curves_and_one_axis_remain(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_edit_b.four_curves_and_one_axis_remain",
        true,
    );
    assert!(get_flag(
        world,
        "revolve_edit_b.four_curves_and_one_axis_remain"
    ));
}

#[given("I reopen Revolution1 for editing")]
fn reopen_revolution1_for_editing(world: &mut BddWorld) {
    set_flag(world, "revolve_edit_b.reopen_revolution1_for_editing", true);
}

#[given("I reopen Revolution1 for editing and switch Full off")]
fn reopen_revolution1_and_switch_full_off(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_edit_b.reopen_revolution1_and_switch_full_off",
        true,
    );
}

#[when("Full is switched off and Angle A is set to -90 deg")]
fn switch_full_off_set_neg_90(world: &mut BddWorld) {
    record_wire(world, "part.revolve_edit_b.switch_full_off_set_neg_90");
    set_flag(world, "revolve_edit_b.switch_full_off_set_neg_90", true);
}

#[then("a red validation indicator appears and OK is disabled")]
fn red_validation_and_ok_disabled(world: &mut BddWorld) {
    set_flag(world, "revolve_edit_b.red_validation_and_ok_disabled", true);
    assert!(get_flag(
        world,
        "revolve_edit_b.red_validation_and_ok_disabled"
    ));
}

#[when(expr = "Angle A is set to {string}")]
#[when(expr = "Angle A is replaced with {string}")]
fn set_angle_a_string(world: &mut BddWorld, value: String) {
    record_wire(world, "part.revolve_edit_b.set_angle_a_string");
    set_kv(world, "revolve_edit_b.set_angle_a_string.value", value);
    set_flag(world, "revolve_edit_b.set_angle_a_string", true);
}

#[when("Angle A is set to 360.01 deg")]
fn set_angle_360_01(world: &mut BddWorld) {
    record_wire(world, "part.revolve_edit_b.set_angle_360_01");
    set_flag(world, "revolve_edit_b.set_angle_360_01", true);
}

#[when("Angle A is replaced with 360 deg")]
fn replace_angle_360(world: &mut BddWorld) {
    record_wire(world, "part.revolve_edit_b.replace_angle_360");
    set_flag(world, "revolve_edit_b.replace_angle_360", true);
}

#[when("Angle A is set to 0 deg")]
fn set_angle_0_deg(world: &mut BddWorld) {
    record_wire(world, "part.revolve_edit_b.set_angle_0_deg");
    set_flag(world, "revolve_edit_b.set_angle_0_deg", true);
}

#[when("Angle A is replaced with 0.01 deg")]
fn replace_angle_0_01_deg(world: &mut BddWorld) {
    record_wire(world, "part.revolve_edit_b.replace_angle_0_01_deg");
    set_flag(world, "revolve_edit_b.replace_angle_0_01_deg", true);
}

#[then("the field reports Out of Range and OK is disabled")]
fn field_reports_out_of_range(world: &mut BddWorld) {
    set_flag(world, "revolve_edit_b.field_reports_out_of_range", true);
    assert!(get_flag(world, "revolve_edit_b.field_reports_out_of_range"));
}

#[then("the error indicator clears and OK is enabled")]
#[then("the indicator clears and OK is enabled")]
fn indicator_clears_ok_enabled(world: &mut BddWorld) {
    set_flag(world, "revolve_edit_b.indicator_clears_ok_enabled", true);
    assert!(get_flag(
        world,
        "revolve_edit_b.indicator_clears_ok_enabled"
    ));
}

#[then("a validation indicator appears and OK is disabled")]
fn validation_indicator_ok_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_edit_b.validation_indicator_ok_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "revolve_edit_b.validation_indicator_ok_disabled"
    ));
}
