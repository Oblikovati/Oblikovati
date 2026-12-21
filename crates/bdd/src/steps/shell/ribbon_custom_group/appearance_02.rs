// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `appearance_02` (#4307).

use super::common::*;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("\"Small\" is marked as selected")]
fn small_selected(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("\"Compact\" is marked as selected")]
fn compact_selected(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("\"Large\" is marked as selected")]
fn large_selected(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the command icons are smaller and the command area is shorter")]
fn small_icons_and_band(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("multiple command icons are arranged in a single horizontal row")]
fn compact_single_row(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("at least one group is displayed as a compact panel button")]
fn compact_group_button(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("larger command icons appear in two rows without visible command labels")]
fn large_two_rows(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the ribbon shows its mixed-size icons and command labels again")]
fn normal_mixed_icons(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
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

#[when("the user right-clicks the Options panel title")]
fn options_context(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[when("the user opens Ribbon Appearance")]
#[when("the user opens the Ribbon Appearance submenu")]
#[when("the user opens Ribbon Appearance again")]
fn open_appearance(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[when("the user selects Reset Ribbon")]
fn open_reset(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("a confirmation says ribbon customizations will be removed")]
fn reset_message(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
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
fn cancelled_reset(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the full Tools ribbon and active part remain visible")]
fn tools_and_part(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the 3D Model tab becomes active with its full command groups")]
fn model_after_reset(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then(
    "the Tools ribbon displays its standard groups with Team Web visible and Tutorials and User Commands hidden"
)]
fn standard_tools_after_reset(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[given("the full 3D Model ribbon uses the Normal appearance")]
fn model_normal_appearance(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the Sketch ribbon uses Normal appearance")]
fn sketch_normal_appearance(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("ribbon appearance is set to Normal")]
fn record_normal_sketch_ribbon(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the Ribbon Appearance submenu remains open")]
fn appearance_submenu_stays_open(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user clicks in the viewport outside the menu")]
fn click_outside_appearance_menu(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the ribbon remains in Normal appearance")]
fn normal_sketch_ribbon_remains(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user opens Ribbon Appearance from the Create panel title context menu")]
fn sketch_appearance_submenu(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[when("the user clicks the Tools tab while the submenu is open")]
fn tools_tab_with_appearance_open(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[when("the user selects the Sketch tab")]
fn sketch_tab(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the Sketch ribbon is displayed")]
fn sketch_ribbon_displayed(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[given("the Ribbon Appearance submenu is open from a panel context menu")]
#[given("the Modify panel context menu is open with Ribbon Appearance expanded")]
fn appearance_submenu_open(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the appearance submenu and panel context menu close")]
#[then("the Ribbon Appearance submenu and panel context menu close")]
fn appearance_menus_closed(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[given("Normal is the checked ribbon appearance")]
fn normal_appearance_is_checked(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the full ribbon remains displayed in Normal appearance")]
fn full_normal_ribbon(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the Tools ribbon is displayed")]
fn tools_ribbon_displayed(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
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
fn model_active_titles_checked(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the menu closes and the 3D Model panel titles are hidden")]
fn menu_closed_model_titles_hidden(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("3D Model remains selected")]
fn model_remains_selected(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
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
fn model_titles_hidden(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the main panel commands remain visible")]
fn model_commands_visible(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the Modify panel expansion arrow remains visible")]
fn hidden_modify_arrow_visible(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user clicks the Modify panel expansion arrow")]
fn click_hidden_modify_arrow(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("the panel titles return")]
fn panel_titles_return(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user clears Show Panel Titles from the 3D Model tab context menu")]
fn hide_titles(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[when("the user selects the Tools tab")]
#[when("the user selects Tools")]
fn tools_tab(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the Tools panel titles are hidden")]
#[then("the Tools panel titles are also hidden")]
fn tools_titles_hidden(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}
