// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `customization_11` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[when("the user selects \"Part | Annotate\" as the target")]
fn select_annotate_target(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "select_annotate_target");
}
#[when("the user adds \"2D Sketches\" to the custom panel list")]
fn add_sketches_to_current_target(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "add_sketches_to_current_target");
}
#[then("\"2D Sketches\" is still in its custom panel list")]
#[then("\"2D Sketches\" remains in the Part Tools target list")]
fn target_retains_sketches(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "target_retains_sketches");
}
#[then("the target selector indicates a pending change")]
fn current_target_pending(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "current_target_pending");
}
#[then("the target selector no longer indicates a pending change")]
#[then("the target selector does not indicate a pending change")]
fn current_target_clean(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "current_target_clean");
}
#[when("the user clicks \"OK\"")]
fn apply_and_close(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "apply_and_close");
}
#[when("the user selects \"<Separator>\" in the available list")]
fn click_source_separator(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "click_source_separator");
}
#[when("the user double-clicks \"<Separator>\" in the available commands list")]
#[when("the user double-clicks \"<Separator>\" in the available commands list again")]
fn double_click_source_separator(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "double_click_source_separator");
}
#[then("the custom panel list contains one separator")]
#[then("the Part Tools custom panel list contains one separator")]
#[then("one separator row remains in the custom panel list")]
fn single_separator(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "single_separator");
}
#[then("the custom panel list contains two separator rows")]
fn two_separators(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "two_separators");
}
#[then("\"<Separator>\" remains in the available commands list")]
#[then("the separator remains available in the source list")]
fn reusable_separator(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "reusable_separator");
}
#[when("the user double-clicks the first separator row in the custom panel list")]
#[when("the user double-clicks the separator in the custom panel list")]
fn double_click_first_target_separator(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_custom",
        "double_click_first_target_separator",
    );
}
#[when("the user double-clicks \"2D Sketches\" and then \"3D Annotations\" in the available list")]
fn double_click_source_pair(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "double_click_source_pair");
}
#[given("ribbon customization is open on the Ribbon tab with Part | Tools selected")]
fn open_tools_target(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "open_tools_target");
}
#[given("the Part | Tools custom panel list is empty")]
fn part_tools_is_empty(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "part_tools_is_empty");
}
#[then(
    "the visible part targets include Tools, Manage, View, Environments, Collaborate and the final available command tab"
)]
#[then(
    "the visible part targets include Tools, Manage, View, Environments, Collaborate and Fusion"
)]
fn primary_part_targets(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "primary_part_targets");
}
#[then(
    "they also include 3D Sketch, Construction, Edit Base Solid, Repair, Route, Render, Analysis, 3D Print, Freeform, Hidden Tab and BIM Content"
)]
fn secondary_part_targets(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "secondary_part_targets");
}
#[then("the visible assembly targets include Mold Layout, Core/Cavity, Mold Assembly and Assemble")]
fn assembly_targets(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "assembly_targets");
}
#[then("Part | Tools remains the selected target")]
fn tools_remains_selected(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "tools_remains_selected");
}
#[when("the user closes the selector with Escape")]
fn escape_target_selector(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "escape_target_selector");
}
#[then("the selector closes without changing the target or custom panel list")]
fn tools_target_unchanged(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "tools_target_unchanged");
}
#[then("the dialog closes and the part remains active")]
fn original_part_remains_active(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "original_part_remains_active");
}
#[given("the Part Manage target is empty")]
fn manage_is_empty(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "manage_is_empty");
}
#[when("the user opens the custom panel target selector")]
#[when("the user opens the target selector")]
#[when("the user opens the target tab selector")]
#[when("the user clicks the target selector")]
#[when("the user clicks the target selector again")]
fn open_target_selector(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "open_target_selector");
}
#[then("the target list is not open")]
#[then("the target list closes")]
fn target_menu_closed(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "target_menu_closed");
}
#[then("the target list opens with Part Tools selected")]
fn menu_shows_tools(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "menu_shows_tools");
}
#[then("the ribbon customization target is \"Part | Tools\"")]
fn target_is_tools(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "target_is_tools");
}
#[when("the user presses Down and Enter to select Part Manage")]
fn select_manage_by_keyboard(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "select_manage_by_keyboard");
}
#[when("the user presses Down to highlight Part Manage")]
fn highlight_manage(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "highlight_manage");
}
#[when("the user presses Up and Enter to select Part Tools")]
fn select_tools_by_keyboard(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "select_tools_by_keyboard");
}
#[then("the Part Manage custom panel list is empty")]
fn manage_target_is_empty(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "manage_target_is_empty");
}
#[then("Apply and Cancel are enabled")]
fn pending_actions_enabled(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "pending_actions_enabled");
}
#[then("the Part Tools target has a pending-change marker")]
fn tools_pending(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "tools_pending");
}
#[given("the source category is All Commands")]
#[given("the command category is \"All Commands\"")]
#[given("All Commands is selected")]
fn all_commands(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "all_commands");
}
#[then("the target has a pending-change marker")]
fn target_remains_pending(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "target_remains_pending");
}
#[then("Apply and cancels are enabled")]
#[then("Apply and cancels remain enabled")]
#[then("Apply and cancels are available")]
#[then("Apply and cancels are available in the customization dialog")]
fn edits_enabled(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "edits_enabled");
}
#[then("Apply and cancels are disabled")]
#[then("Apply and cancels remain disabled")]
fn edits_disabled(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "edits_disabled");
}
#[when("the user clicks Apply")]
#[when("the user clicks \"Apply\"")]
fn apply(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "apply");
}
#[when("the user closes customization")]
#[when("the user closes customization without editing any commands")]
fn close(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "close");
}
#[when("the user reopens ribbon customization")]
fn reopen_from_ribbon(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "reopen_from_ribbon");
}
#[when("the user closes and reopens Ribbon customization")]
fn close_and_reopen(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "close_and_reopen");
}
#[given(
    "the ribbon customization dialog has a staged \"2D Sketches\" addition to the initially empty \"Part | 3D Model\" custom panel"
)]
fn staged_on_model(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "staged_on_model");
}
#[then("no custom panel appears in the visible ribbon")]
fn no_panel(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "no_panel");
}
#[then("the \"Part | 3D Model\" custom panel list is empty")]
fn model_panel_empty(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "model_panel_empty");
}
#[given("the Part Tools and Part Manage custom panel lists are initially empty")]
#[given("the Part | Tools and Part | Manage custom targets are empty")]
fn empty_tools_and_manage(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "empty_tools_and_manage");
}
#[given("the Ribbon customization dialog shows the Part Tools target and All Commands")]
#[given("the Ribbon customization dialog shows Part Tools and All Commands")]
fn tools_all_commands(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "tools_all_commands");
}
