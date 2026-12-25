// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `appearance_02` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the ribbon shows its mixed-size icons and command labels again")]
fn normal_mixed_icons(_world: &mut BddWorld) {
    expect::not_implemented("the ribbon shows its mixed-size icons and command labels again");
}

#[given("a part is active in the MCAD Software with the full Tools ribbon selected")]
fn part_with_tools(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given(
    "`fixtures/cad/workspace-layout-native.opd` is open and active with the full Tools ribbon visible in the MCAD Software"
)]
#[given(
    "`fixtures/cad/workspace-layout-native.opd` is open and active with the full Tools ribbon selected in the MCAD Software"
)]
fn saved_part_with_tools(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/workspace-layout-native.opd");
}

#[when("the user selects Reset Ribbon")]
fn open_reset(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("a confirmation says ribbon customizations will be removed")]
fn reset_message(_world: &mut BddWorld) {
    expect::not_implemented("a confirmation says ribbon customizations will be removed");
}

#[when("the user selects No")]
fn cancel_reset(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[when("the user selects Yes")]
fn confirm_reset(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the confirmation closes without resetting the ribbon")]
fn cancelled_reset(_world: &mut BddWorld) {
    expect::not_implemented("the confirmation closes without resetting the ribbon");
}

#[then("the full Tools ribbon and active part remain visible")]
fn tools_and_part(_world: &mut BddWorld) {
    expect::not_implemented("the full Tools ribbon and active part remain visible");
}

#[then("the 3D Model tab becomes active with its full command groups")]
fn model_after_reset(_world: &mut BddWorld) {
    expect::not_implemented("the 3D Model tab becomes active with its full command groups");
}

#[then(
    "the Tools ribbon displays its standard groups with Team Web visible and Tutorials and User Commands hidden"
)]
fn standard_tools_after_reset(_world: &mut BddWorld) {
    expect::not_implemented(
        "the Tools ribbon displays its standard groups with Team Web visible and Tutorials and User Commands hidden",
    );
}

#[when("the user clicks the Tools tab while the submenu is open")]
fn tools_tab_with_appearance_open(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the Sketch ribbon is displayed")]
fn sketch_ribbon_displayed(_world: &mut BddWorld) {
    expect::not_implemented("the Sketch ribbon is displayed");
}

#[then("the Tools ribbon is displayed")]
fn tools_ribbon_displayed(_world: &mut BddWorld) {
    expect::not_implemented("the Tools ribbon is displayed");
}

#[given("the full 3D Model ribbon shows panel titles")]
#[given("panel titles are visible")]
fn model_titles_shown(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user opens the inactive Sketch tab context menu")]
fn inactive_sketch_context(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("3D Model remains selected and Show Panel Titles is checked")]
fn model_active_titles_checked(_world: &mut BddWorld) {
    expect::not_implemented("3D Model remains selected and Show Panel Titles is checked");
}

#[then("the menu closes and the 3D Model panel titles are hidden")]
fn menu_closed_model_titles_hidden(_world: &mut BddWorld) {
    expect::not_implemented("the menu closes and the 3D Model panel titles are hidden");
}

#[then("3D Model remains selected")]
fn model_remains_selected(_world: &mut BddWorld) {
    expect::not_implemented("3D Model remains selected");
}

#[when("the user opens the 3D Model tab context menu")]
fn model_tab_menu(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[when("the user clears Show Panel Titles")]
#[when("the user selects Show Panel Titles")]
fn change_title_setting(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the ribbon panel titles are hidden")]
fn model_titles_hidden(_world: &mut BddWorld) {
    expect::not_implemented("the ribbon panel titles are hidden");
}

#[then("the main panel commands remain visible")]
fn model_commands_visible(_world: &mut BddWorld) {
    expect::not_implemented("the main panel commands remain visible");
}

#[then("the Modify panel expansion arrow remains visible")]
fn hidden_modify_arrow_visible(_world: &mut BddWorld) {
    expect::not_implemented("the Modify panel expansion arrow remains visible");
}

#[when("the user clicks the Modify panel expansion arrow")]
fn click_hidden_modify_arrow(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("the panel titles return")]
fn panel_titles_return(_world: &mut BddWorld) {
    expect::not_implemented("the panel titles return");
}

#[when("the user clears Show Panel Titles from the 3D Model tab context menu")]
fn hide_titles(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[when("the user selects Tools")]
fn tools_tab(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the Tools panel titles are hidden")]
#[then("the Tools panel titles are also hidden")]
fn tools_titles_hidden(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}
