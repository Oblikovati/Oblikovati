// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-display` part G (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the pointer rests over the ribbon display control")]
fn rest_on_control(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("a tooltip identifies the action as Show Full Ribbon")]
fn full_ribbon_tooltip(_world: &mut BddWorld) {
    expect::not_implemented("a tooltip identifies the action as Show Full Ribbon");
}

#[then("the part viewport remains visible")]
fn viewport_visible(_world: &mut BddWorld) {
    expect::not_implemented("the part viewport remains visible");
}

#[given("the 3D Model ribbon is expanded")]
fn model_ribbon_expanded(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the permanent command groups disappear and the ribbon tabs remain visible")]
fn groups_gone(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the full 3D Model command groups are visible")]
fn model_groups_visible_2(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the ribbon returns to tabs-only display")]
fn back_to_tabs_only(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("the ribbon is in tabs-only display with View active")]
fn tabs_only_view_in_tabs_only(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("a part is active in the MCAD Software with the full View ribbon displayed")]
fn view_compaction_part_on_view(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the narrow window shows Appearance and Windows as compact panel buttons")]
fn view_compaction_narrow_view_panels(world: &mut BddWorld) {
    ensure_live_part(world);
    tap_live_key(world, "Escape");
}

#[given("the narrow window shows Windows as a compact panel button")]
fn view_compaction_narrow_windows_panel(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[given("the 3D Model tab is the first visible command tab and is active")]
fn wheel_tools_model_is_first(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user scrolls down over that tab")]
fn wheel_tools_wheel_down_on_last(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the last visible command tab remains active")]
fn wheel_tools_last_remains(_world: &mut BddWorld) {
    expect::not_implemented("the last visible command tab remains active");
}
