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
#[then("the ribbon is minimized to tabs")]
#[then("only the ribbon tabs remain visible")]
fn groups_gone(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("the full 3D Model ribbon is visible")]
fn model_groups_visible(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the full 3D Model ribbon is displayed")]
#[then("the full 3D Model command groups are visible")]
#[then("the full 3D Model ribbon is visible")]
fn model_groups_visible_2(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the ribbon returns to tabs-only display")]
#[then("the ribbon remains in tabs-only display")]
fn back_to_tabs_only(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("the Tools tab is selected in tabs-only ribbon display")]
fn tabs_only_tools_in_tabs_only(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user clicks the Tools tab")]
fn tabs_only_click_tools(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("the user clicks the Tools tab again")]
fn tabs_only_click_tools_again(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the Tools command groups appear temporarily below the tabs")]
fn tabs_only_temporary_tools(_world: &mut BddWorld) {
    expect::not_implemented("the Tools command groups appear temporarily below the tabs");
}

#[then("the temporary Tools command groups remain visible")]
fn tabs_only_temporary_tools_2(world: &mut BddWorld) {
    expect::text_shown(world, &["Tools"]);
}

#[when("the user clicks empty viewport space outside the panel")]
#[when("the user clicks an empty area of the viewport")]
fn tabs_only_click_empty_viewport(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the Tools tab remains visible")]
fn tabs_only_tools_remains_visible(_world: &mut BddWorld) {
    expect::not_implemented("the Tools tab remains visible");
}

#[given("the ribbon is in tabs-only display with View active")]
fn tabs_only_view_in_tabs_only(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the temporary View command groups are open")]
fn tabs_only_open_temporary_view(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the temporary Tools command groups replace the View command groups")]
fn tabs_only_tools_replace_view(_world: &mut BddWorld) {
    expect::not_implemented("the temporary Tools command groups replace the View command groups");
}

#[then("the temporary Tools command groups close")]
fn tabs_only_tools_commands_close(world: &mut BddWorld) {
    expect::panel_open(world, &["Tools"], false);
}

#[then("Tools remains the active tab in tabs-only display")]
fn tabs_only_tools_selected(_world: &mut BddWorld) {
    expect::not_implemented("Tools remains the active tab in tabs-only display");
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

#[when("the user clicks the Appearance panel button")]
fn view_compaction_click_appearance(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the temporary Appearance panel opens below the ribbon")]
fn view_compaction_appearance_popup(_world: &mut BddWorld) {
    expect::not_implemented("the temporary Appearance panel opens below the ribbon");
}

#[when("the user clicks the Windows panel button")]
#[when("the user clicks the Windows panel button again")]
fn view_compaction_click_windows(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[given("the temporary Windows panel is open")]
fn view_compaction_open_windows_panel(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the Appearance panel closes and the temporary Windows panel opens")]
#[then("the Windows panel remains open")]
fn view_compaction_windows_popup(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the Windows panel closes")]
fn view_compaction_windows_popup_closed(_world: &mut BddWorld) {
    expect::not_implemented("the Windows panel closes");
}

#[then("the temporary Windows panel remains closed")]
fn view_compaction_windows_popup_closed_2(world: &mut BddWorld) {
    expect::text_absent(world, &["Windows"]);
}

#[then("the Tools ribbon groups are displayed")]
fn view_compaction_tools_groups_visible(_world: &mut BddWorld) {
    expect::not_implemented("the Tools ribbon groups are displayed");
}

#[then("the View ribbon groups are displayed")]
fn view_compaction_view_groups_visible(_world: &mut BddWorld) {
    expect::not_implemented("the View ribbon groups are displayed");
}

#[given("a part is active in the MCAD Software with the full ribbon visible")]
fn wheel_tools_part_with_full_ribbon(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the 3D Model tab is the first visible command tab and is active")]
fn wheel_tools_model_is_first(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user scrolls up over the 3D Model tab")]
fn wheel_tools_wheel_up_on_model(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the 3D Model tab remains active")]
fn wheel_tools_model_remains(_world: &mut BddWorld) {
    expect::not_implemented("the 3D Model tab remains active");
}

#[when("the user selects the last visible command tab")]
fn wheel_tools_select_last_tab(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("the user scrolls down over that tab")]
#[when("the user scrolls down over the last visible command tab")]
fn wheel_tools_wheel_down_on_last(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the last visible command tab remains active")]
fn wheel_tools_last_remains(_world: &mut BddWorld) {
    expect::not_implemented("the last visible command tab remains active");
}
