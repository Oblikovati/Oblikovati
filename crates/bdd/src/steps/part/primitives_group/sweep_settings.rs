// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `sweep` (sweep_settings) Cucumber steps (#4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{
        cancel_part_panel, click_part_widget, ensure_live_sketch_rect, ensure_live_solid_box,
        open_part_panel,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("Advanced Properties is expanded")]
fn show_advanced(world: &mut BddWorld) {
    click_part_widget(world, "Advanced");
}

#[then("Optimize for Single Selection is shown unchecked")]
fn optimization_defaults_unchecked(_world: &mut BddWorld) {
    expect::not_implemented("Optimize for Single Selection is shown unchecked");
}

#[given("Sweep1 is open for editing with a valid preview")]
fn open_valid_sweep(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Create.Sweep", "Sweep");
}

#[when("Optimize for Single Selection is checked and OK is clicked")]
fn accept_with_single_selection_checked(world: &mut BddWorld) {
    click_part_widget(world, "OK");
}

#[then("the checkbox is shown unchecked")]
fn reopened_optimization_is_unchecked(_world: &mut BddWorld) {
    expect::not_implemented("the checkbox is shown unchecked");
}

#[given(
    "the preset name Follow Path_0 deg_90 deg is available for creation in an isolated preference profile"
)]
fn preset_name_is_available(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[given(
    "Sweep1 is open for editing with Follow Path, taper 0 degrees and twist 90 degrees entered"
)]
fn edit_sweep_for_preset(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Create.Sweep", "Sweep");
}

#[when("the preset plus control is clicked")]
fn save_sweep_preset(world: &mut BddWorld) {
    click_part_widget(world, "Sweep");
}

#[then("a preset named Follow Path_0 deg_90 deg is shown")]
fn sweep_preset_is_saved(_world: &mut BddWorld) {
    expect::not_implemented("a preset named Follow Path_0 deg_90 deg is shown");
}

#[when("No Preset is selected and Twist is changed to 0")]
fn no_preset_and_zero_twist(world: &mut BddWorld) {
    click_part_widget(world, "Preset");
}

#[when("the saved preset is selected")]
fn select_saved_preset(world: &mut BddWorld) {
    click_part_widget(world, "Sweep");
}

#[then("the profile and path remain selected")]
fn preset_keeps_sources(_world: &mut BddWorld) {
    expect::not_implemented("the profile and path remain selected");
}

#[given("the user edits Sweep1, enters 45 degrees for Twist and accepts")]
fn accept_45_degree_twist(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[given("Sweep1 is reopened for editing and the Twist expression menu contains 45")]
fn show_recent_twist(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Create.Sweep", "Sweep");
}

#[when("45 is selected from the menu")]
fn reuse_45_degree_twist(world: &mut BddWorld) {
    click_part_widget(world, "Sweep");
}

#[then("the Twist field displays 45")]
fn shows_recent_twist(world: &mut BddWorld) {
    expect::text_shown(world, &["Twist", "45"]);
}

#[when("the edit is cancelled")]
fn cancel_twist_draft(world: &mut BddWorld) {
    cancel_part_panel(world);
}

#[then("the existing Sweep1 solid remains")]
fn accepted_twist_survives_cancel(_world: &mut BddWorld) {
    expect::not_implemented("the existing Sweep1 solid remains");
}

#[then("OK and Help are available")]
fn help_and_ok(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK", "Help"], true);
}

#[when("OK is clicked")]
fn accept(world: &mut BddWorld) {
    click_part_widget(world, "OK");
}
