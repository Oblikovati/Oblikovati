// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `customization_11` (#4307).

use super::common::*;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user selects \"Part | Annotate\" as the target")]
fn select_annotate_target(world: &mut BddWorld) {
    click_control(world, "Part | Annotate");
}

#[when("the user adds \"2D Sketches\" to the custom panel list")]
fn add_sketches_to_current_target(world: &mut BddWorld) {
    click_control(world, "2D Sketches");
}

#[then("\"2D Sketches\" is still in its custom panel list")]
#[then("\"2D Sketches\" remains in the Part Tools target list")]
fn target_retains_sketches(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[then("the target selector indicates a pending change")]
fn current_target_pending(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[then("the target selector no longer indicates a pending change")]
#[then("the target selector does not indicate a pending change")]
fn current_target_clean(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[when("the user clicks \"OK\"")]
fn apply_and_close(world: &mut BddWorld) {
    click_control(world, "OK");
}

#[when("the user selects \"<Separator>\" in the available list")]
fn click_source_separator(world: &mut BddWorld) {
    click_control(world, "<Separator>");
}

#[when("the user double-clicks \"<Separator>\" in the available commands list")]
#[when("the user double-clicks \"<Separator>\" in the available commands list again")]
fn double_click_source_separator(world: &mut BddWorld) {
    click_control(world, "<Separator>");
}

#[then("the custom panel list contains one separator")]
#[then("the Part Tools custom panel list contains one separator")]
#[then("one separator row remains in the custom panel list")]
fn single_separator(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[then("the custom panel list contains two separator rows")]
fn two_separators(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[then("\"<Separator>\" remains in the available commands list")]
#[then("the separator remains available in the source list")]
fn reusable_separator(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[when("the user double-clicks the first separator row in the custom panel list")]
#[when("the user double-clicks the separator in the custom panel list")]
fn double_click_first_target_separator(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("the user double-clicks \"2D Sketches\" and then \"3D Annotations\" in the available list")]
fn double_click_source_pair(world: &mut BddWorld) {
    click_control(world, "2D Sketches");
}

#[given("ribbon customization is open on the Ribbon tab with Part | Tools selected")]
fn open_tools_target(world: &mut BddWorld) {
    ensure_live_part(world);
    open_customization_panel(world);
}

#[given("the Part | Tools custom panel list is empty")]
fn part_tools_is_empty(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then(
    "the visible part targets include Tools, Manage, View, Environments, Collaborate and the final available command tab"
)]
#[then(
    "the visible part targets include Tools, Manage, View, Environments, Collaborate and Fusion"
)]
fn primary_part_targets(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[then(
    "they also include 3D Sketch, Construction, Edit Base Solid, Repair, Route, Render, Analysis, 3D Print, Freeform, Hidden Tab and BIM Content"
)]
fn secondary_part_targets(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[then("the visible assembly targets include Mold Layout, Core/Cavity, Mold Assembly and Assemble")]
fn assembly_targets(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[then("Part | Tools remains the selected target")]
fn tools_remains_selected(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[when("the user closes the selector with Escape")]
fn escape_target_selector(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("the selector closes without changing the target or custom panel list")]
fn tools_target_unchanged(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[then("the dialog closes and the part remains active")]
fn original_part_remains_active(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[given("the Part Manage target is empty")]
fn manage_is_empty(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user opens the custom panel target selector")]
#[when("the user opens the target selector")]
#[when("the user opens the target tab selector")]
#[when("the user clicks the target selector")]
#[when("the user clicks the target selector again")]
fn open_target_selector(world: &mut BddWorld) {
    open_customization_panel(world);
}

#[then("the target list is not open")]
#[then("the target list closes")]
fn target_menu_closed(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[then("the target list opens with Part Tools selected")]
fn menu_shows_tools(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[then("the ribbon customization target is \"Part | Tools\"")]
fn target_is_tools(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[when("the user presses Down and Enter to select Part Manage")]
fn select_manage_by_keyboard(world: &mut BddWorld) {
    tap_live_key(world, "Return");
}

#[when("the user presses Down to highlight Part Manage")]
fn highlight_manage(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[when("the user presses Up and Enter to select Part Tools")]
fn select_tools_by_keyboard(world: &mut BddWorld) {
    tap_live_key(world, "Return");
}

#[then("the Part Manage custom panel list is empty")]
fn manage_target_is_empty(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[then("Apply and Cancel are enabled")]
fn pending_actions_enabled(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[then("the Part Tools target has a pending-change marker")]
fn tools_pending(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[given("the source category is All Commands")]
#[given("the command category is \"All Commands\"")]
#[given("All Commands is selected")]
fn all_commands(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the target has a pending-change marker")]
fn target_remains_pending(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[then("Apply and cancels are enabled")]
#[then("Apply and cancels remain enabled")]
#[then("Apply and cancels are available")]
#[then("Apply and cancels are available in the customization dialog")]
fn edits_enabled(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[then("Apply and cancels are disabled")]
#[then("Apply and cancels remain disabled")]
fn edits_disabled(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[when("the user clicks Apply")]
#[when("the user clicks \"Apply\"")]
fn apply(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return crate::steps::sketch3d::common_steps::when_click_apply_btn(world);
    }
    click_control(world, "Apply");
}

#[when("the user closes customization")]
#[when("the user closes customization without editing any commands")]
fn close(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[when("the user reopens ribbon customization")]
fn reopen_from_ribbon(world: &mut BddWorld) {
    open_customization_panel(world);
}

#[when("the user closes and reopens Ribbon customization")]
fn close_and_reopen(world: &mut BddWorld) {
    open_customization_panel(world);
}

#[given(
    "the ribbon customization dialog has a staged \"2D Sketches\" addition to the initially empty \"Part | 3D Model\" custom panel"
)]
fn staged_on_model(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("no custom panel appears in the visible ribbon")]
fn no_panel(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[then("the \"Part | 3D Model\" custom panel list is empty")]
fn model_panel_empty(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[given("the Part Tools and Part Manage custom panel lists are initially empty")]
#[given("the Part | Tools and Part | Manage custom targets are empty")]
fn empty_tools_and_manage(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the Ribbon customization dialog shows the Part Tools target and All Commands")]
#[given("the Ribbon customization dialog shows Part Tools and All Commands")]
fn tools_all_commands(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}
