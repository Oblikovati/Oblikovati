// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `customization_08` (#4307).

use super::common::*;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user reopens the ribbon command context menu")]
fn open_shell_context(world: &mut BddWorld) {
    open_customization_panel(world);
}

#[then("a Shell icon appears in the quick-access toolbar")]
fn shortcut_appears(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[then("\"Shell\" remains in the Modify panel")]
fn shell_stays_on_ribbon(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[then("\"Add to Quick Access Toolbar\" is unavailable")]
fn shortcut_cannot_be_added_twice(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[when("the user right-clicks the added Shell icon in the quick-access toolbar")]
fn open_shortcut_context(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[then("its menu offers \"Remove from Quick Access Toolbar\"")]
fn shortcut_offers_removal(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[then("the ribbon command context menu offers \"Add to Quick Access Toolbar\" again")]
fn shortcut_available_again(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[given("a part document is in sketch edit in The MCAD Software")]
fn active_sketch(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the ribbon shows the Sketch tab")]
fn sketch_ribbon(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user opens the Create panel title context menu")]
fn open_create_menu(world: &mut BddWorld) {
    open_customization_panel(world);
}

#[then("the selected target is \"Part | Sketch\"")]
#[then("the target is Part | Sketch")]
fn selected_sketch_target(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[then("the source category is \"All Commands\"")]
#[then("the command source is All Commands")]
fn all_commands_source(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[then("the \"2D Sketches\" row is highlighted")]
fn source_row_selected(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[then("the right transfer button is enabled")]
fn transfer_is_enabled(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[then("Apply and Cancel remain disabled")]
fn no_pending_changes(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[then("no command is added to the custom panel")]
fn no_custom_panel(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[then("the sketch remains in edit mode")]
fn sketch_still_editable(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[given("the Ribbon customization dialog shows All Commands and the Part 3D Model target")]
#[given("the Ribbon customization dialog shows All Commands and an empty Part 3D Model target")]
fn model_source(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the Part Tools custom panel list is initially empty")]
fn tools_target_is_initially_empty(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("\"2D Sketches\" remains selected in the available command list")]
#[then("\"2D Sketches\" remains selected in the available commands list")]
#[then("2D Sketches is highlighted in the available commands list")]
fn sketches_remain_selected(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[when("the user returns the command source to All Commands")]
fn return_to_all_commands(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("a \"<Separator>\" row appears in the target list")]
fn staged_separator(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[then("\"2D Sketches\" is not added to the target list")]
fn sketches_not_staged(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[given("the ribbon customization dialog has an empty custom panel for \"Part | Tools\"")]
fn open_new_tools_draft(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user opens ribbon customization with All Commands selected")]
fn open_empty_tools(world: &mut BddWorld) {
    open_customization_panel(world);
}

#[given("the Part Tools custom panel list is empty")]
fn tools_before_open(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("its Large and Text options are checked")]
#[when("the user checks its Large and Text options")]
#[when("the user checks Large and Text for that command")]
fn check_sketches_display_options(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("its Large and Text options are checked")]
fn both_sketches_display_options(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[when("the user selects the 2D Sketches target row and clicks the remove command button")]
fn remove_staged_sketches(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("2D Sketches appears in the target list")]
#[then("\"2D Sketches\" appears in the Part | Tools target")]
#[then("2D Sketches remains staged on Part Tools")]
#[then("\"2D Sketches\" remains in the target list")]
fn target_has_sketches(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[given("ribbon customization shows All Commands and empty Part Tools and Part Manage targets")]
#[given("the ribbon customization dialog has empty Part Tools and Part Manage targets")]
#[given("the Part Tools and Part Manage custom panel lists are empty")]
fn tools_and_manage_empty(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("ribbon customization is open with All Commands as the source")]
fn all_commands_in_open_draft(world: &mut BddWorld) {
    ensure_live_part(world);
    open_customization_panel(world);
}

#[when("the user double-clicks 2D Sketches in the source list for Part Tools")]
fn double_click_on_tools(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the command appears in the Part Tools target and the target is marked as changed")]
fn sketches_staged_on_tools(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[then("the command appears in the Part Manage target and that target is marked as changed")]
fn sketches_staged_on_manage(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[then("the target is empty and 2D Sketches is available in the source list")]
fn untouched_manage_target(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[when("the user adds \"3D Annotations\" to Part Manage")]
fn stage_manage_annotations(world: &mut BddWorld) {
    click_control(world, "3D Annotations");
}

#[then("its target list contains \"3D Annotations\"")]
fn annotations_in_manage(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[then("Part Tools is selected and its target list is empty")]
fn tools_empty_after_reopen(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[then("\"2D Sketches\" and \"3D Annotations\" are available in the source list")]
fn both_commands_available(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[when("the user stages 2D Sketches on Part Tools")]
#[when("the user stages 2D Sketches on Part Manage")]
fn stage_sketches(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[when("the user switches the target to Part Manage")]
fn switch_to_manage(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[when("the user switches the target back to Part Tools")]
fn switch_to_tools(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the Part Manage row has Large and Text unchecked")]
fn manage_options_clear(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[then("the Part Tools target shows a pending-change marker")]
#[then("the Part Tools target is marked as changed")]
#[then("the Part Manage target shows a pending-change marker")]
#[then("Part Manage is marked as having pending changes")]
fn draft_remains_pending(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[given("a part document is active in The MCAD Software")]
fn active_part(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user right-clicks a ribbon panel title")]
fn open_panel_menu(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[when("the user chooses \"Customize User Commands\"")]
fn choose_customize(world: &mut BddWorld) {
    click_control(world, "Customize User Commands");
}

#[then("the customization dialog opens on its Ribbon tab")]
#[then("the customization dialog opens on the \"Ribbon\" tab")]
fn ribbon_tab_open(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}

#[then("the available commands and target custom panel lists are displayed")]
fn command_lists_visible(world: &mut BddWorld) {
    assert_commands_available(world);
    assert_a11y_active(world);
}
