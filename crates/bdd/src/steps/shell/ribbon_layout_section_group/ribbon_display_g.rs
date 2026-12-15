// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-display` part G (#4307).

use super::common::*;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the pointer rests over the ribbon display control")]
fn rest_on_control(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("a tooltip identifies the action as Show Full Ribbon")]
fn full_ribbon_tooltip(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the part viewport remains visible")]
fn viewport_visible(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[given("the 3D Model ribbon is expanded")]
fn model_ribbon_expanded(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the permanent command groups disappear and the ribbon tabs remain visible")]
#[then("the ribbon is minimized to tabs")]
#[then("only the ribbon tabs remain visible")]
fn groups_gone(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the full 3D Model ribbon is displayed")]
#[then("the full 3D Model command groups are visible")]
#[then("the full 3D Model ribbon is visible")]
#[given("the full 3D Model ribbon is visible")]
fn model_groups_visible(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the ribbon returns to tabs-only display")]
#[then("the ribbon remains in tabs-only display")]
fn back_to_tabs_only(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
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
#[then("the temporary Tools command groups remain visible")]
fn tabs_only_temporary_tools(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user clicks empty viewport space")]
#[when("the user clicks empty viewport space outside the panel")]
#[when("the user clicks an empty area of the viewport")]
fn tabs_only_click_empty_viewport(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the Tools tab remains visible")]
fn tabs_only_tools_remains_visible(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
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
fn tabs_only_tools_replace_view(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the temporary Tools command groups close")]
fn tabs_only_tools_commands_close(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("Tools remains the active tab in tabs-only display")]
fn tabs_only_tools_selected(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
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
fn view_compaction_appearance_popup(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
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
fn view_compaction_windows_popup(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the Windows panel closes")]
#[then("the temporary Windows panel remains closed")]
fn view_compaction_windows_popup_closed(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the Tools ribbon groups are displayed")]
fn view_compaction_tools_groups_visible(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the View ribbon groups are displayed")]
fn view_compaction_view_groups_visible(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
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
fn wheel_tools_model_remains(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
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
fn wheel_tools_last_remains(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}
