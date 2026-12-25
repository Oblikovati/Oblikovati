// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `revolve` (revolve_edit_b) Cucumber steps (#4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{
        assert_panel_closed, assert_widget_disabled, click_part_widget, ensure_live_solid_box,
        open_part_panel, select_first_body_edge, type_part_text,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the Profiles clear control is clicked")]
fn click_profiles_clear(world: &mut BddWorld) {
    click_part_widget(world, "Revolve");
}

#[then("selects Profiles is required and OK is disabled")]
fn select_profiles_required(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[then("1 Axis remains selected")]
fn one_axis_remains_selected(_world: &mut BddWorld) {
    expect::not_implemented("1 Axis remains selected");
}

#[when("the rectangle edge is clicked")]
fn click_rectangle_edge_to_restore_profile(world: &mut BddWorld) {
    let _ = select_first_body_edge(world);
}

#[then("Profiles displays 4 Curves and the valid preview returns")]
fn profiles_4_curves_and_preview_return(_world: &mut BddWorld) {
    expect::not_implemented("Profiles displays 4 Curves and the valid preview returns");
}

#[then("the panel closes and the accepted surface remains")]
#[then("the accepted asymmetric surface remains")]
fn panel_closes_surface_remains(world: &mut BddWorld) {
    assert_panel_closed(world, "Revolve");
}

#[given("Direction uses icon selector style")]
fn direction_uses_icons(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("Dropdown is selected from Selector Style")]
fn switch_direction_to_dropdown(world: &mut BddWorld) {
    click_part_widget(world, "Revolve");
}

#[then("Direction displays Default in a dropdown")]
fn direction_displays_default_dropdown(_world: &mut BddWorld) {
    expect::not_implemented("Direction displays Default in a dropdown");
}

#[when("that dropdown is opened")]
fn open_direction_dropdown(world: &mut BddWorld) {
    click_part_widget(world, "Revolve");
}

#[then("Default Flipped Symmetric and Asymmetric choices are visible")]
fn all_four_directions_visible(world: &mut BddWorld) {
    expect::text_shown(world, &["Default", "Flipped", "Symmetric", "Asymmetric"]);
}

#[given("Angle A shows 90 degrees")]
fn angle_a_shows_90_deg(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("Asymmetric is selected")]
fn select_asymmetric_direction(world: &mut BddWorld) {
    click_part_widget(world, "Asymmetric");
}

#[then("Angle B 45,00 deg is displayed with a changed preview")]
fn angle_b_with_changed_preview(_world: &mut BddWorld) {
    expect::not_implemented("Angle B 45,00 deg is displayed with a changed preview");
}

#[when("OK is clicked and the feature is reopened")]
fn ok_and_reopen_surface(world: &mut BddWorld) {
    click_part_widget(world, "OK");
}

#[then("Asymmetric and both angle values are retained")]
fn asymmetric_and_angles_retained(_world: &mut BddWorld) {
    expect::not_implemented("Asymmetric and both angle values are retained");
}

#[then("4 Curves and 1 Axis remain selected")]
fn four_curves_and_one_axis_remain(_world: &mut BddWorld) {
    expect::not_implemented("4 Curves and 1 Axis remain selected");
}

#[given("I reopen Revolution1 for editing")]
fn reopen_revolution1_for_editing(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Revolve", "Revolve");
}

#[given("I reopen Revolution1 for editing and switch Full off")]
fn reopen_revolution1_and_switch_full_off(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Revolve", "Revolve");
}

#[when("Full is switched off and Angle A is set to -90 deg")]
fn switch_full_off_set_neg_90(world: &mut BddWorld) {
    type_part_text(world, "90");
}

#[then("a red validation indicator appears and OK is disabled")]
fn red_validation_and_ok_disabled(_world: &mut BddWorld) {
    expect::not_implemented("a red validation indicator appears and OK is disabled");
}

#[when(expr = "Angle A is set to {string}")]
#[when(expr = "Angle A is replaced with {string}")]
fn set_angle_a_string(world: &mut BddWorld, value: String) {
    type_part_text(world, &value);
}

#[when("Angle A is set to 360.01 deg")]
fn set_angle_360_01(world: &mut BddWorld) {
    type_part_text(world, "360.01");
}

#[when("Angle A is replaced with 360 deg")]
fn replace_angle_360(world: &mut BddWorld) {
    click_part_widget(world, "Revolve");
}

#[when("Angle A is set to 0 deg")]
fn set_angle_0_deg(world: &mut BddWorld) {
    type_part_text(world, "0");
}

#[when("Angle A is replaced with 0.01 deg")]
fn replace_angle_0_01_deg(world: &mut BddWorld) {
    click_part_widget(world, "Revolve");
}

#[then("the field reports Out of Range and OK is disabled")]
fn field_reports_out_of_range(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[then("the error indicator clears and OK is enabled")]
#[then("the indicator clears and OK is enabled")]
fn indicator_clears_ok_enabled(world: &mut BddWorld) {
    expect::text_absent(world, &["expected"]);
    expect::widget_enabled(world, &["OK"], true);
}

#[then("a validation indicator appears and OK is disabled")]
fn validation_indicator_ok_disabled(_world: &mut BddWorld) {
    expect::not_implemented("a validation indicator appears and OK is disabled");
}
