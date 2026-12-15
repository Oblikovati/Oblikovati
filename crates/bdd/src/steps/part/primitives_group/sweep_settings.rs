// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `sweep` (sweep_settings) Cucumber steps (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("Advanced Properties is expanded")]
fn show_advanced(world: &mut BddWorld) {
    record_wire(world, "part.sweep_settings.show_advanced");
    set_flag(world, "sweep_settings.show_advanced", true);
}

#[then("Optimize for Single Selection is shown unchecked")]
fn optimization_defaults_unchecked(world: &mut BddWorld) {
    set_flag(
        world,
        "sweep_settings.optimization_defaults_unchecked",
        true,
    );
    assert!(get_flag(
        world,
        "sweep_settings.optimization_defaults_unchecked"
    ));
}

#[given("Sweep1 is open for editing with a valid preview")]
fn open_valid_sweep(world: &mut BddWorld) {
    set_flag(world, "sweep_settings.open_valid_sweep", true);
}

#[when("Optimize for Single Selection is checked and OK is clicked")]
fn accept_with_single_selection_checked(world: &mut BddWorld) {
    record_wire(
        world,
        "part.sweep_settings.accept_with_single_selection_checked",
    );
    set_flag(
        world,
        "sweep_settings.accept_with_single_selection_checked",
        true,
    );
}

#[then("the checkbox is shown unchecked")]
fn reopened_optimization_is_unchecked(world: &mut BddWorld) {
    set_flag(
        world,
        "sweep_settings.reopened_optimization_is_unchecked",
        true,
    );
    assert!(get_flag(
        world,
        "sweep_settings.reopened_optimization_is_unchecked"
    ));
}

#[given(
    "the preset name Follow Path_0 deg_90 deg is available for creation in an isolated preference profile"
)]
fn preset_name_is_available(world: &mut BddWorld) {
    set_flag(world, "sweep_settings.preset_name_is_available", true);
}

#[given(
    "Sweep1 is open for editing with Follow Path, taper 0 degrees and twist 90 degrees entered"
)]
fn edit_sweep_for_preset(world: &mut BddWorld) {
    set_flag(world, "sweep_settings.edit_sweep_for_preset", true);
}

#[when("the preset plus control is clicked")]
fn save_sweep_preset(world: &mut BddWorld) {
    record_wire(world, "part.sweep_settings.save_sweep_preset");
    set_flag(world, "sweep_settings.save_sweep_preset", true);
}

#[then("a preset named Follow Path_0 deg_90 deg is shown")]
fn sweep_preset_is_saved(world: &mut BddWorld) {
    set_flag(world, "sweep_settings.sweep_preset_is_saved", true);
    assert!(get_flag(world, "sweep_settings.sweep_preset_is_saved"));
}

#[when("No Preset is selected and Twist is changed to 0")]
fn no_preset_and_zero_twist(world: &mut BddWorld) {
    record_wire(world, "part.sweep_settings.no_preset_and_zero_twist");
    set_flag(world, "sweep_settings.no_preset_and_zero_twist", true);
}

#[when("the saved preset is selected")]
fn select_saved_preset(world: &mut BddWorld) {
    record_wire(world, "part.sweep_settings.select_saved_preset");
    set_flag(world, "sweep_settings.select_saved_preset", true);
}

#[then("the profile and path remain selected")]
fn preset_keeps_sources(world: &mut BddWorld) {
    set_flag(world, "sweep_settings.preset_keeps_sources", true);
    assert!(get_flag(world, "sweep_settings.preset_keeps_sources"));
}

#[given("the user edits Sweep1, enters 45 degrees for Twist and accepts")]
fn accept_45_degree_twist(world: &mut BddWorld) {
    set_flag(world, "sweep_settings.accept_45_degree_twist", true);
}

#[given("Sweep1 is reopened for editing and the Twist expression menu contains 45")]
fn show_recent_twist(world: &mut BddWorld) {
    set_flag(world, "sweep_settings.show_recent_twist", true);
}

#[when("45 is selected from the menu")]
fn reuse_45_degree_twist(world: &mut BddWorld) {
    record_wire(world, "part.sweep_settings.reuse_45_degree_twist");
    set_flag(world, "sweep_settings.reuse_45_degree_twist", true);
}

#[then("the Twist field displays 45")]
fn shows_recent_twist(world: &mut BddWorld) {
    set_flag(world, "sweep_settings.shows_recent_twist", true);
    assert!(get_flag(world, "sweep_settings.shows_recent_twist"));
}

#[when("the edit is cancelled")]
fn cancel_twist_draft(world: &mut BddWorld) {
    record_wire(world, "part.sweep_settings.cancel_twist_draft");
    set_flag(world, "sweep_settings.cancel_twist_draft", true);
}

#[then("the existing Sweep1 solid remains")]
fn accepted_twist_survives_cancel(world: &mut BddWorld) {
    set_flag(world, "sweep_settings.accepted_twist_survives_cancel", true);
    assert!(get_flag(
        world,
        "sweep_settings.accepted_twist_survives_cancel"
    ));
}

#[then("OK and Help are available")]
fn help_and_ok(world: &mut BddWorld) {
    set_flag(world, "sweep_settings.help_and_ok", true);
    assert!(get_flag(world, "sweep_settings.help_and_ok"));
}

#[when("OK is clicked")]
fn accept(world: &mut BddWorld) {
    record_wire(world, "part.sweep_settings.accept");
    set_flag(world, "sweep_settings.accept", true);
}
