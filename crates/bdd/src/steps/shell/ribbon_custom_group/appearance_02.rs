// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `appearance_02` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[then("\"Small\" is marked as selected")]
fn small_selected(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "small_selected");
}
#[then("\"Compact\" is marked as selected")]
fn compact_selected(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "compact_selected");
}
#[then("\"Large\" is marked as selected")]
fn large_selected(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "large_selected");
}
#[then("the command icons are smaller and the command area is shorter")]
fn small_icons_and_band(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "small_icons_and_band");
}
#[then("multiple command icons are arranged in a single horizontal row")]
fn compact_single_row(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "compact_single_row");
}
#[then("at least one group is displayed as a compact panel button")]
fn compact_group_button(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "compact_group_button");
}
#[then("larger command icons appear in two rows without visible command labels")]
fn large_two_rows(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "large_two_rows");
}
#[then("the ribbon shows its mixed-size icons and command labels again")]
fn normal_mixed_icons(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "normal_mixed_icons");
}
#[given("a part is active in the MCAD Software with the full Tools ribbon selected")]
fn part_with_tools(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "part_with_tools");
}
#[given(
    "`fixtures/cad/workspace-layout-native.opd` is open and active with the full Tools ribbon visible in the MCAD Software"
)]
#[given(
    "`fixtures/cad/workspace-layout-native.opd` is open and active with the full Tools ribbon selected in the MCAD Software"
)]
fn saved_part_with_tools(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "saved_part_with_tools");
}
#[when("the user right-clicks the Options panel title")]
fn options_context(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "options_context");
}
#[when("the user opens Ribbon Appearance")]
#[when("the user opens the Ribbon Appearance submenu")]
#[when("the user opens Ribbon Appearance again")]
fn open_appearance(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "open_appearance");
}
#[when("the user selects Reset Ribbon")]
fn open_reset(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "open_reset");
}
#[then("a confirmation says ribbon customizations will be removed")]
fn reset_message(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "reset_message");
}
#[when("the user selects No")]
fn cancel_reset(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "cancel_reset");
}
#[when("the user selects Yes")]
fn confirm_reset(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "confirm_reset");
}
#[then("the confirmation closes without resetting the ribbon")]
fn cancelled_reset(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "cancelled_reset");
}
#[then("the full Tools ribbon and active part remain visible")]
fn tools_and_part(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "tools_and_part");
}
#[then("the 3D Model tab becomes active with its full command groups")]
fn model_after_reset(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "model_after_reset");
}
#[then(
    "the Tools ribbon displays its standard groups with Team Web visible and Tutorials and User Commands hidden"
)]
fn standard_tools_after_reset(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "standard_tools_after_reset");
}
#[given("the full 3D Model ribbon uses the Normal appearance")]
fn model_normal_appearance(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "model_normal_appearance");
}
#[given("the Sketch ribbon uses Normal appearance")]
fn sketch_normal_appearance(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "sketch_normal_appearance");
}
#[given("ribbon appearance is set to Normal")]
fn record_normal_sketch_ribbon(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "record_normal_sketch_ribbon");
}
#[then("the Ribbon Appearance submenu remains open")]
fn appearance_submenu_stays_open(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "appearance_submenu_stays_open");
}
#[when("the user clicks in the viewport outside the menu")]
fn click_outside_appearance_menu(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "click_outside_appearance_menu");
}
#[then("the ribbon remains in Normal appearance")]
fn normal_sketch_ribbon_remains(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "normal_sketch_ribbon_remains");
}
#[when("the user opens Ribbon Appearance from the Create panel title context menu")]
fn sketch_appearance_submenu(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "sketch_appearance_submenu");
}
#[when("the user clicks the Tools tab while the submenu is open")]
fn tools_tab_with_appearance_open(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "tools_tab_with_appearance_open");
}
#[when("the user selects the Sketch tab")]
fn sketch_tab(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "sketch_tab");
}
#[then("the Sketch ribbon is displayed")]
fn sketch_ribbon_displayed(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "sketch_ribbon_displayed");
}
#[given("the Ribbon Appearance submenu is open from a panel context menu")]
#[given("the Modify panel context menu is open with Ribbon Appearance expanded")]
fn appearance_submenu_open(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "appearance_submenu_open");
}
#[then("the appearance submenu and panel context menu close")]
#[then("the Ribbon Appearance submenu and panel context menu close")]
fn appearance_menus_closed(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "appearance_menus_closed");
}
#[given("Normal is the checked ribbon appearance")]
fn normal_appearance_is_checked(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "normal_appearance_is_checked");
}
#[then("the full ribbon remains displayed in Normal appearance")]
fn full_normal_ribbon(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "full_normal_ribbon");
}
#[then("the Tools ribbon is displayed")]
fn tools_ribbon_displayed(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "tools_ribbon_displayed");
}
#[given("the full 3D Model ribbon shows panel titles")]
#[given("panel titles are visible")]
fn model_titles_shown(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "model_titles_shown");
}
#[when("the user opens the inactive Sketch tab context menu")]
fn inactive_sketch_context(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "inactive_sketch_context");
}
#[then("3D Model remains selected and Show Panel Titles is checked")]
fn model_active_titles_checked(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "model_active_titles_checked");
}
#[then("the menu closes and the 3D Model panel titles are hidden")]
fn menu_closed_model_titles_hidden(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_appearance",
        "menu_closed_model_titles_hidden",
    );
}
#[then("3D Model remains selected")]
fn model_remains_selected(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "model_remains_selected");
}
#[when("the user opens the 3D Model tab context menu")]
fn model_tab_menu(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "model_tab_menu");
}
#[when("the user clears Show Panel Titles")]
#[when("the user selects Show Panel Titles")]
fn change_title_setting(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "change_title_setting");
}
#[then("the ribbon panel titles are hidden")]
fn model_titles_hidden(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "model_titles_hidden");
}
#[then("the main panel commands remain visible")]
fn model_commands_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "model_commands_visible");
}
#[then("the Modify panel expansion arrow remains visible")]
fn hidden_modify_arrow_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "hidden_modify_arrow_visible");
}
#[when("the user clicks the Modify panel expansion arrow")]
fn click_hidden_modify_arrow(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "click_hidden_modify_arrow");
}
#[then("the panel titles return")]
fn panel_titles_return(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "panel_titles_return");
}
#[when("the user clears Show Panel Titles from the 3D Model tab context menu")]
fn hide_titles(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "hide_titles");
}
#[when("the user selects the Tools tab")]
#[when("the user selects Tools")]
fn tools_tab(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "tools_tab");
}
#[then("the Tools panel titles are hidden")]
#[then("the Tools panel titles are also hidden")]
fn tools_titles_hidden(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "tools_titles_hidden");
}
