// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `customization_09` (#4307).

use crate::{
    steps::shell::helpers::{set_kv, step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[then("the target is \"Part | 3D Model\"")]
#[then("the target tab is \"Part | 3D Model\"")]
fn model_target(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "model_target");
}
#[given(
    "the ribbon customization dialog is open with an empty custom panel for \"Part | 3D Model\""
)]
#[given("the ribbon customization dialog has an empty custom panel for \"Part | 3D Model\"")]
fn empty_model_customization(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "empty_model_customization");
}
#[when("the user selects \"2D Sketches\" in the available commands")]
#[when("the user selects \"2D Sketches\" in the available list")]
fn select_available_sketches(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "select_available_sketches");
}
#[then("\"2D Sketches\" appears in the custom panel list")]
#[then("\"2D Sketches\" remains in the Part Tools custom panel list")]
#[then("\"2D Sketches\" appears in the target list")]
fn sketches_in_target(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "sketches_in_target");
}
#[then("the target tab selector indicates a pending change")]
fn target_has_pending_change(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "target_has_pending_change");
}
#[then("\"OK\", \"Cancel\", and \"Apply\" are available")]
fn editing_actions_are_available(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "editing_actions_are_available");
}
#[given("the ribbon customization dialog displays all commands")]
fn customization_all_commands(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "customization_all_commands");
}
#[when("the user chooses \"Sketch Tab\" as the command category")]
#[when("the user selects \"Sketch Tab\" as the command category")]
#[when("the user changes the command source to Sketch Tab")]
#[given("the command category is \"Sketch Tab\"")]
fn select_sketch_category(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "select_sketch_category");
}
#[then("the available list displays sketch commands including \"Circle (Center Point)\"")]
fn sketch_category_commands(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "sketch_category_commands");
}
#[then("the selected target remains \"Part | 3D Model\"")]
fn target_still_model(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "target_still_model");
}
#[given("a part is active in the MCAD Software with the Tools ribbon visible")]
#[given("a part is active in the MCAD Software with the full Tools ribbon visible")]
fn part_with_tools(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "part_with_tools");
}
#[given("the Ribbon customization dialog has an initially empty Part Tools custom panel")]
#[given("the Ribbon customization dialog shows All Commands and an empty Part Tools target")]
#[given("the ribbon customization dialog has an empty Part Tools custom panel")]
#[given("the Ribbon customization dialog shows an empty Part Tools custom panel")]
#[given("ribbon customization shows an initially empty Part Tools target")]
#[given("the ribbon customization dialog shows an empty Part Tools custom panel")]
#[given("ribbon customization shows All Commands and an initially empty Part Tools target")]
#[given("ribbon customization shows All Commands and an empty Part Tools target")]
#[given("the Ribbon customization dialog shows an initially empty Part Tools target")]
#[given("the Ribbon customization dialog shows All Commands for an empty Part Tools custom panel")]
fn empty_tools_customization(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "empty_tools_customization");
}
#[when("the user stages \"2D Sketches\" in the custom panel")]
#[when("the user adds \"2D Sketches\" to the custom panel without applying")]
#[when("the user adds \"2D Sketches\" to the custom panel")]
fn stage_sketch_command(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "stage_sketch_command");
}
#[when("the user selects the \"Keyboard\" customization tab")]
fn select_keyboard_customization(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "select_keyboard_customization");
}
#[then("the keyboard command list is displayed")]
fn keyboard_command_list_is_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "keyboard_command_list_is_visible");
}
#[then("\"Apply\" and \"Cancel\" remain available")]
fn customization_edits_remain_available(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_custom",
        "customization_edits_remain_available",
    );
}
#[when("the user returns to the \"Ribbon\" customization tab")]
fn return_to_ribbon_customization(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "return_to_ribbon_customization");
}
#[then("the target indicates a pending change")]
#[then("the target still indicates a pending change")]
#[then("the target is marked as changed")]
#[then("the target shows a pending-change marker")]
#[then("the target retains its pending-change marker")]
fn tools_pending(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "tools_pending");
}
#[then("the customization dialog closes")]
fn customization_closed(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "customization_closed");
}
#[then("no User Commands panel is displayed on the Tools ribbon")]
#[then("no User Commands panel appears on the Tools ribbon")]
#[then("no User Commands panel is visible on the Tools ribbon")]
#[then("no custom panel appears on the Tools ribbon")]
#[then("the \"User Commands\" panel is no longer visible on the active ribbon")]
fn no_user_commands(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "no_user_commands");
}
#[when("the user reopens ribbon customization from Tools")]
#[when("the user reopens customization from the Tools ribbon")]
#[when("the user reopens Ribbon customization")]
fn reopen_tools_customization(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "reopen_tools_customization");
}
#[then("the Part Tools custom panel list is empty")]
#[then("the Part Tools custom panel list remains empty")]
#[then("the Part Tools target list is empty")]
#[then("the custom panel list is empty")]
#[then("the Part Tools target remains empty")]
#[then("the target list is empty")]
#[then("its custom panel list is empty")]
fn empty_tools_target(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "empty_tools_target");
}
#[then("\"2D Sketches\" is available in the All Commands list")]
fn sketches_in_all_commands(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "sketches_in_all_commands");
}
#[given("\"2D Sketches\" is available in the source list")]
#[then("\"2D Sketches\" is available in the source list again")]
fn sketches_in_available_commands(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "sketches_in_available_commands");
}
#[when("the user double-clicks \"2D Sketches\" in the source list")]
#[when("the user double-clicks \"2D Sketches\" in the available list")]
#[when("the user double-clicks \"2D Sketches\" in the custom panel list")]
fn double_click_sketches(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "double_click_sketches");
}
#[then("\"2D Sketches\" moves to the custom panel list")]
fn double_click_moved_sketches(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "double_click_moved_sketches");
}
#[given("the ribbon customization dialog is open in The MCAD Software")]
#[given("the ribbon customization dialog is open in the MCAD Software")]
fn customization_open_for_file(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "customization_open_for_file");
}
#[when("the user clicks \"Export\"")]
fn export_customization(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "export_customization");
}
#[when("the user clicks \"Import\"")]
fn import_customization(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "import_customization");
}
#[then(expr = "a {string} file dialog opens")]
fn settings_dialog_open(world: &mut BddWorld, title: String) {
    set_kv(world, "ribbon_custom.settings_dialog_open.title", title);
    step_check(world, "ribbon_custom", "settings_dialog_open");
}
#[then("the file type is \"XML Files (*.xml)\"")]
fn xml_file_type(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "xml_file_type");
}
#[then(expr = "the dialog offers {string} and \"Cancel\"")]
fn settings_dialog_buttons(world: &mut BddWorld, accept: String) {
    set_kv(
        world,
        "ribbon_custom.settings_dialog_buttons.accept",
        accept,
    );
    step_check(world, "ribbon_custom", "settings_dialog_buttons");
}
#[then("the file dialog closes")]
fn settings_dialog_closed(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "settings_dialog_closed");
}
#[then("the ribbon customization dialog remains open")]
#[then("the customization dialog remains open")]
fn customization_remains_open(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "customization_remains_open");
}
#[then("the target no longer indicates a pending change")]
#[then("the target is not marked as changed")]
#[then("the target has no pending-change marker")]
#[then("the target selector has no pending-change marker")]
#[then("the Part Tools target has no pending-change marker")]
#[then("no pending-change marker is shown")]
fn tools_not_pending(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "tools_not_pending");
}
#[then("the dialog offers OK, Cancel, and Apply")]
fn pending_dialog_actions(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "pending_dialog_actions");
}
#[when("the user clicks the title-bar close control")]
fn close_customization_title(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "close_customization_title");
}
#[then("\"2D Sketches\" is available in the source list")]
fn available_again(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "available_again");
}
#[then("both commands are selected in the available list")]
fn available_rows_selected(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "available_rows_selected");
}
#[then("the custom panel list contains \"2D Sketches\" followed by \"3D Annotations\"")]
fn target_rows_in_order(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "target_rows_in_order");
}
#[then("neither command remains in the available list")]
fn both_rows_in_target(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "both_rows_in_target");
}
#[when("the user clicks the left transfer button")]
#[when("the user clicks the remove command button")]
fn transfer_to_source(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "transfer_to_source");
}
