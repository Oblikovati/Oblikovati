// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `revolve` (revolve_edit_b) Cucumber steps (#4305, #4425).

use super::revolve_core::{
    ANGLE, DIRECTION, SOLID, SURFACE, accept, angle_refused, keep_preview, preview_changed, reopen,
    select_profile,
};
use crate::{
    steps::{expect, part::panel, shell::live_controls::nodes},
    world::BddWorld,
};
use cucumber::{gherkin::Step, given, then, when};

#[when("the Profiles clear control is clicked")]
fn click_profiles_clear(world: &mut BddWorld) {
    panel::clear(world, "Profile");
}

#[then("selects Profiles is required and OK is disabled")]
fn select_profiles_required(world: &mut BddWorld) {
    expect::field_value(world, "Profile", "0/1");
    expect::widget_enabled(world, &["OK"], false);
}

#[then("1 Axis remains selected")]
fn one_axis_remains_selected(world: &mut BddWorld) {
    expect::field_value(world, "Axis", "1/1");
}

#[when("the rectangle edge is clicked")]
fn click_rectangle_edge_to_restore_profile(world: &mut BddWorld) {
    select_profile(world);
}

#[then("Profiles displays 4 Curves and the valid preview returns")]
fn profiles_4_curves_and_preview_return(world: &mut BddWorld) {
    expect::field_value(world, "Profile", "1/1");
    crate::steps::part::preview_view::shown_on_a_side(world);
}

#[then("the panel closes and the accepted surface remains")]
#[then("the accepted asymmetric surface remains")]
fn panel_closes_surface_remains(world: &mut BddWorld) {
    expect::dialog_open(world, false);
    expect::browser_rows(world, &["Surface Bodies(1)"], true);
    panel::healthy(world, SURFACE);
}

#[given("Direction uses icon selector style")]
fn direction_uses_icons(world: &mut BddWorld) {
    expect::radio_chosen(world, "Default");
}

#[when("Dropdown is selected from Selector Style")]
fn switch_direction_to_dropdown(world: &mut BddWorld) {
    panel::press(world, "Direction menu", "button");
    panel::press(world, "Dropdown", "list item");
    panel::has_style(world, DIRECTION, "Dropdown");
}

#[then("Direction displays Default in a dropdown")]
fn direction_displays_default_dropdown(world: &mut BddWorld) {
    panel::field_holds(world, DIRECTION, "Default");
}

#[when("that dropdown is opened")]
fn open_direction_dropdown(world: &mut BddWorld) {
    panel::press(world, DIRECTION, "list item");
}

#[then("Default Flipped Symmetric and Asymmetric choices are visible")]
fn all_four_directions_visible(world: &mut BddWorld) {
    expect::text_shown(world, &["Default", "Flipped", "Symmetric", "Asymmetric"]);
}

#[given("Angle A shows 90 degrees")]
fn angle_a_shows_90_deg(world: &mut BddWorld) {
    panel::field_holds(world, ANGLE, "90 deg");
    keep_preview(world);
}

#[when("Asymmetric is selected")]
fn select_asymmetric_direction(world: &mut BddWorld) {
    panel::choose(world, DIRECTION, "Asymmetric");
}

#[then("Angle B 45,00 deg is displayed with a changed preview")]
fn angle_b_with_changed_preview(world: &mut BddWorld) {
    panel::field_holds(world, "Angle B", "45 deg");
    preview_changed(world);
}

#[when("OK is clicked and the feature is reopened")]
fn ok_and_reopen_surface(world: &mut BddWorld) {
    accept(world, SURFACE);
    reopen(world, SURFACE);
}

#[then("Asymmetric and both angle values are retained")]
fn asymmetric_and_angles_retained(world: &mut BddWorld) {
    panel::field_holds(world, DIRECTION, "Asymmetric");
    panel::field_holds(world, ANGLE, "90 deg");
    panel::field_holds(world, "Angle B", "45 deg");
}

#[then("4 Curves and 1 Axis remain selected")]
fn four_curves_and_one_axis_remain(world: &mut BddWorld) {
    expect::field_value(world, "Profile", "1/1");
    expect::field_value(world, "Axis", "1/1");
}

/// The application has no separate switch for a full turn: the user types another angle.
#[given("I reopen Revolution1 for editing")]
#[given("I reopen Revolution1 for editing and switch Full off")]
fn reopen_revolution1_for_editing(world: &mut BddWorld) {
    reopen(world, SOLID);
    panel::field_holds(world, ANGLE, "360 deg");
}

#[when("Full is switched off and Angle A is set to -90 deg")]
fn switch_full_off_set_neg_90(world: &mut BddWorld) {
    panel::enter(world, ANGLE, "-90 deg");
}

#[when("Angle A is set to 360.01 deg")]
#[when("Angle A is replaced with 360 deg")]
#[when("Angle A is set to 0 deg")]
#[when("Angle A is replaced with 0.01 deg")]
fn set_angle_a(world: &mut BddWorld, step: &Step) {
    let value = step.value.rsplit_once(" to ");
    let value = value.or_else(|| step.value.rsplit_once(" with "));
    let (_, angle) = value.expect("a step with an angle at its end");
    panel::enter(world, ANGLE, angle);
}

#[then("a red validation indicator appears and OK is disabled")]
#[then("the field reports Out of Range and OK is disabled")]
fn field_reports_out_of_range(world: &mut BddWorld) {
    angle_refused(world);
}

/// A step of Revolve and of Hole.
#[then("a validation indicator appears and OK is disabled")]
fn a_reason_shows_and_ok_is_disabled(world: &mut BddWorld) {
    if nodes(world).iter().any(|node| node.name == ANGLE) {
        return angle_refused(world);
    }
    // The other fields give their reason as "<field>: expected <shape>, got <value>".
    expect::text_shown(world, &["expected", "got"]);
    expect::widget_enabled(world, &["OK"], false);
}

#[then("the error indicator clears and OK is enabled")]
#[then("the indicator clears and OK is enabled")]
fn indicator_clears_ok_enabled(world: &mut BddWorld) {
    expect::text_absent(world, &["Out of Range"]);
    expect::widget_enabled(world, &["OK"], true);
}
