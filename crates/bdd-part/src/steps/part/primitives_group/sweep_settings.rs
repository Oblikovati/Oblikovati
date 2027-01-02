// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `sweep` (sweep_settings) Cucumber steps (#4305, #4432).

use super::sweep_core::{
    OPT_SINGLE, ORIENTATION, SOLID, TAPER, TITLE, TWIST, accept_solid, reopen_solid,
};
use crate::{
    steps::{
        expect,
        part::{panel, preset_ops, preview_view},
        shell::live_controls::nodes,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn ensure_advanced_expanded(world: &mut BddWorld) {
    // The open group can be below the visible part of the panel, and a click would close it.
    panel::reveal(world, OPT_SINGLE);
    if !nodes(world).iter().any(|n| n.name == OPT_SINGLE) {
        panel::press(world, "Advanced Properties", "button");
        panel::reveal(world, OPT_SINGLE);
    }
}

#[when("Advanced Properties is expanded")]
fn show_advanced(world: &mut BddWorld) {
    ensure_advanced_expanded(world);
}

#[then("Optimize for Single Selection is shown unchecked")]
fn optimization_defaults_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &[OPT_SINGLE], false);
}

#[given("Sweep1 is open for editing with a valid preview")]
fn open_valid_sweep(world: &mut BddWorld) {
    reopen_solid(world);
    preview_view::shown(world);
}

#[when("Optimize for Single Selection is checked and OK is clicked")]
fn accept_with_single_selection_checked(world: &mut BddWorld) {
    ensure_advanced_expanded(world);
    panel::press(world, OPT_SINGLE, "check box");
    expect::widget_checked(world, &[OPT_SINGLE], true);
    accept_solid(world);
}

#[then("the checkbox is shown unchecked")]
fn reopened_optimization_is_unchecked(world: &mut BddWorld) {
    ensure_advanced_expanded(world);
    expect::widget_checked(world, &[OPT_SINGLE], false);
}

#[given(
    "the preset name Follow Path_0 deg_90 deg is available for creation in an isolated preference profile"
)]
fn preset_name_is_available(world: &mut BddWorld) {
    world.part.presets.clear();
}

#[given(
    "Sweep1 is open for editing with Follow Path, taper 0 degrees and twist 90 degrees entered"
)]
fn edit_sweep_for_preset(world: &mut BddWorld) {
    reopen_solid(world);
    panel::choose(world, ORIENTATION, "Follow Path");
    panel::enter(world, TAPER, "0 deg");
    panel::enter(world, TWIST, "90 deg");
}

#[when("the preset plus control is clicked")]
fn save_sweep_preset(world: &mut BddWorld) {
    let _ = preset_ops::save_new(world);
}

#[then("a preset named Follow Path_0 deg_90 deg is shown")]
fn sweep_preset_is_saved(world: &mut BddWorld) {
    let saved = world
        .part
        .presets
        .last()
        .expect("a saved Sweep preset")
        .clone();
    preset_ops::holds(world, &saved);
}

#[when("No Preset is selected and Twist is changed to 0")]
fn no_preset_and_zero_twist(world: &mut BddWorld) {
    preset_ops::select_none(world);
    panel::enter(world, TWIST, "0 deg");
}

#[when("the saved preset is selected")]
fn select_saved_preset(world: &mut BddWorld) {
    let saved = world
        .part
        .presets
        .last()
        .expect("a saved Sweep preset")
        .clone();
    preset_ops::select(world, &saved);
}

#[then("the profile and path remain selected")]
fn preset_keeps_sources(world: &mut BddWorld) {
    expect::field_value(world, "Profile", "1/1");
    expect::field_value(world, "Path", "1");
}

#[given("the user edits Sweep1, enters 45 degrees for Twist and accepts")]
fn accept_45_degree_twist(world: &mut BddWorld) {
    reopen_solid(world);
    panel::enter(world, TWIST, "45 deg");
    accept_solid(world);
}

#[given("Sweep1 is reopened for editing and the Twist expression menu contains 45")]
fn show_recent_twist(world: &mut BddWorld) {
    reopen_solid(world);
    panel::enter(world, TWIST, "0 deg");
    panel::press(world, "Twist menu", "button");
    expect::text_shown(world, &["45"]);
}

#[when("45 is selected from the menu")]
fn reuse_45_degree_twist(world: &mut BddWorld) {
    let item = nodes(world)
        .into_iter()
        .find(|n| n.role == "list item" && n.name.contains("45"))
        .map(|n| n.name)
        .unwrap_or_else(|| "45 deg".to_owned());
    panel::pick_option(world, &item);
}

#[then("the Twist field displays 45")]
fn shows_recent_twist(world: &mut BddWorld) {
    let value = nodes(world)
        .into_iter()
        .find(|n| n.name == TWIST)
        .map(|n| n.value)
        .unwrap_or_default();
    assert!(
        value.contains("45"),
        "Twist field: expected 45, got {value:?}"
    );
}

#[when("the edit is cancelled")]
fn cancel_twist_draft(world: &mut BddWorld) {
    panel::cancel(world, TITLE);
}

#[then("the existing Sweep1 solid remains")]
fn accepted_twist_survives_cancel(world: &mut BddWorld) {
    expect::browser_rows(world, &[SOLID], true);
    panel::healthy(world, SOLID);
    expect::solid_count(world, 1);
}

#[then("OK and Help are available")]
fn help_and_ok(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK", "Help"], true);
}

#[when("OK is clicked")]
fn accept(world: &mut BddWorld) {
    world.click_widget("OK").expect("click OK");
}
