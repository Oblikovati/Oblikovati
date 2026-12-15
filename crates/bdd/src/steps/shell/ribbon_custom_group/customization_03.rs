// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `customization_03` (#4307).

use crate::{
    steps::shell::helpers::{close_dialog, step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[then("\"2D Sketches\" appears in the Part | View target")]
fn sketches_staged_on_view(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "sketches_staged_on_view");
}
#[then("\"2D Sketches\" is available in All Commands")]
fn sketches_available_in_all(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "sketches_available_in_all");
}
#[when("the user opens Customize User Commands from the Create panel title context menu")]
fn customize_from_sketch(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "customize_from_sketch");
}
#[then("Ribbon, Keyboard and Marking Menu tabs are available")]
fn customization_tabs(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "customization_tabs");
}
#[when("the user closes the dialog without making changes")]
fn close_clean_dialog(world: &mut BddWorld) {
    close_dialog(world);
}
#[given("a part with a solid body is active in the MCAD Software")]
fn fixture_solid_remains_active(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "fixture_solid_remains_active");
}
#[given("one face is selected")]
fn select_fixture_face(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "select_fixture_face");
}
#[then("the selection indicator reports one face")]
fn face_selection_displayed(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "face_selection_displayed");
}
#[given("ribbon customization shows an empty Part Tools target")]
#[given("ribbon customization is open in the MCAD Software for an empty Part Tools custom panel")]
fn open_empty_tools_draft(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "open_empty_tools_draft");
}
#[given("the source category is \"Exit 2D Sketch Tab\"")]
#[given("the available command category is Exit 2D Sketch Tab")]
fn select_exit_sketch_filter(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "select_exit_sketch_filter");
}
#[given("the source list shows the separator, \"Cancel Sketch\", and \"Finish Sketch\"")]
#[given("the source list shows Separator, Cancel Sketch, and Finish Sketch in that order")]
fn exit_sketch_source_order(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "exit_sketch_source_order");
}
#[when("the user clicks Cancel Sketch in the source list")]
fn select_cancel_in_source(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "select_cancel_in_source");
}
#[when("the user selects \"Cancel Sketch\" and presses Page Down")]
fn page_down_from_cancel(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "page_down_from_cancel");
}
#[then("\"Finish Sketch\" is highlighted")]
fn finish_highlighted(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "finish_highlighted");
}
#[then("the separator is highlighted")]
fn separator_highlighted(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "separator_highlighted");
}
#[then("all three source entries are highlighted")]
fn all_exit_commands_highlighted(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "all_exit_commands_highlighted");
}
#[when("the user clicks the transfer-to-target button")]
fn transfer_selected_rows(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "transfer_selected_rows");
}
#[then("the target contains Cancel Sketch, Separator, and Finish Sketch in that order")]
#[then("the staged rows remain in their original order")]
fn exit_sketch_target_order(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "exit_sketch_target_order");
}
#[given("the target contains \"Cancel Sketch\", a separator, and \"Finish Sketch\" in that order")]
fn stage_exit_commands(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "stage_exit_commands");
}
#[when("the user selects \"Cancel Sketch\" in the target list")]
fn select_cancel_in_target(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "select_cancel_in_target");
}
#[then("the source list still contains Separator")]
fn reusable_separator_remains(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "reusable_separator_remains");
}
#[then("the two commands have Large and Text unchecked")]
fn staged_exit_command_options(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "staged_exit_command_options");
}
#[then("Part Tools is marked as having pending changes")]
fn part_tools_has_staged_changes(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "part_tools_has_staged_changes");
}
#[when("the user clicks Import")]
fn open_import_chooser(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "open_import_chooser");
}
#[when("the user clicks Export")]
fn open_export_chooser(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "open_export_chooser");
}
#[then("the Import Customization Settings file chooser opens")]
fn import_chooser_open(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "import_chooser_open");
}
#[then("the Export Customization Settings file chooser opens")]
fn export_chooser_open(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "export_chooser_open");
}
#[when("the user clicks Cancel in the file chooser")]
fn cancel_file_chooser(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "cancel_file_chooser");
}
#[then("the file chooser closes")]
fn file_chooser_closed(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "file_chooser_closed");
}
#[then("2D Sketches remains in the Part Tools target list")]
#[then("the customization dialog still shows 2D Sketches in the target list")]
fn sketches_still_staged(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "sketches_still_staged");
}
#[when("the user clicks Cancel in the customization dialog")]
fn cancel_customize(world: &mut BddWorld) {
    close_dialog(world);
}
#[given("2D Sketches has been staged with Large and Text unchecked")]
#[given("\"2D Sketches\" is staged with Large and Text unchecked")]
fn stage_small_sketches(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "stage_small_sketches");
}
#[given("\"2D Sketches\" is added with Large and Text unchecked and applied")]
fn apply_small_sketches(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "apply_small_sketches");
}
#[given("the customization is exported to a new XML file")]
fn export_applied_sketches(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "export_applied_sketches");
}
#[given("the command is returned to the available list and the empty panel is applied")]
fn remove_and_apply_empty_tools_panel(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "remove_and_apply_empty_tools_panel");
}
#[given("the target shows a pending-change marker")]
fn staged_target_is_pending(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "staged_target_is_pending");
}
#[when("the user exports customization to a new XML file")]
fn export_new_file(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "export_new_file");
}
#[then("the exported settings do not contain the staged 2D Sketches command in Part Tools")]
fn export_excludes_staged_sketches(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "export_excludes_staged_sketches");
}
#[given("a new XML file path is available in a writable directory")]
fn new_xml_path(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "new_xml_path");
}
#[when("the user enters the new file path")]
fn enter_export_path(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "enter_export_path");
}
#[when("the user clicks \"Save\"")]
fn save_export(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "save_export");
}
#[then("the export dialog closes")]
#[then("the export chooser closes")]
fn export_closed(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "export_closed");
}
#[then("a non-empty valid XML file exists at the chosen path")]
fn exported_xml_valid(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "exported_xml_valid");
}
#[given("the Part 3D Model custom panel list is empty with no pending changes")]
fn initially_empty_model(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "initially_empty_model");
}
#[given("the user has exported the current customization settings to a new XML file")]
fn export_empty_settings(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "export_empty_settings");
}
#[when("the user selects that exported XML file and clicks \"Open\"")]
fn import_exported_settings(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "import_exported_settings");
}
#[then("the import dialog closes")]
#[then("the import chooser closes")]
#[then("the file picker closes")]
fn import_closed(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "import_closed");
}
#[given("an XML file contains the incomplete text \"<invalid\"")]
fn malformed_settings_file(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "malformed_settings_file");
}
#[when("the user selects the file through the customization Import dialog")]
fn import_malformed_settings(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "import_malformed_settings");
}
#[then("the Part 3D Model target indicates a pending change")]
fn imported_target_pending(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "imported_target_pending");
}
#[then("the Part 3D Model custom panel list remains empty")]
fn imported_model_empty(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "imported_model_empty");
}
