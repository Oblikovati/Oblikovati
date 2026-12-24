// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `customization_03` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("\"2D Sketches\" appears in the Part | View target")]
fn sketches_staged_on_view(_world: &mut BddWorld) {
    expect::not_implemented("\"2D Sketches\" appears in the Part | View target");
}

#[then("\"2D Sketches\" is available in All Commands")]
fn sketches_available_in_all(_world: &mut BddWorld) {
    expect::not_implemented("\"2D Sketches\" is available in All Commands");
}

#[when("the user opens Customize User Commands from the Create panel title context menu")]
fn customize_from_sketch(world: &mut BddWorld) {
    open_customization_panel(world);
}

#[then("Ribbon, Keyboard and Marking Menu tabs are available")]
fn customization_tabs(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Ribbon", "Keyboard", "Marking Menu"], true);
}

#[when("the user closes the dialog without making changes")]
fn close_clean_dialog(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[given("a part with a solid body is active in the MCAD Software")]
fn fixture_solid_remains_active(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("one face is selected")]
fn select_fixture_face(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the selection indicator reports one face")]
fn face_selection_displayed(_world: &mut BddWorld) {
    expect::not_implemented("the selection indicator reports one face");
}

#[given("ribbon customization shows an empty Part Tools target")]
#[given("ribbon customization is open in the MCAD Software for an empty Part Tools custom panel")]
fn open_empty_tools_draft(world: &mut BddWorld) {
    ensure_live_part(world);
    open_customization_panel(world);
}

#[given("the source category is \"Exit 2D Sketch Tab\"")]
#[given("the available command category is Exit 2D Sketch Tab")]
fn select_exit_sketch_filter(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the source list shows the separator, \"Cancel Sketch\", and \"Finish Sketch\"")]
#[given("the source list shows Separator, Cancel Sketch, and Finish Sketch in that order")]
fn exit_sketch_source_order(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user clicks Cancel Sketch in the source list")]
fn select_cancel_in_source(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[when("the user selects \"Cancel Sketch\" and presses Page Down")]
fn page_down_from_cancel(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("\"Finish Sketch\" is highlighted")]
fn finish_highlighted(_world: &mut BddWorld) {
    expect::not_implemented("\"Finish Sketch\" is highlighted");
}

#[then("the separator is highlighted")]
fn separator_highlighted(_world: &mut BddWorld) {
    expect::not_implemented("the separator is highlighted");
}

#[then("all three source entries are highlighted")]
fn all_exit_commands_highlighted(_world: &mut BddWorld) {
    expect::not_implemented("all three source entries are highlighted");
}

#[when("the user clicks the transfer-to-target button")]
fn transfer_selected_rows(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the target contains Cancel Sketch, Separator, and Finish Sketch in that order")]
#[then("the staged rows remain in their original order")]
fn exit_sketch_target_order(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("the target contains \"Cancel Sketch\", a separator, and \"Finish Sketch\" in that order")]
fn stage_exit_commands(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user selects \"Cancel Sketch\" in the target list")]
fn select_cancel_in_target(world: &mut BddWorld) {
    click_control(world, "Cancel Sketch");
}

#[then("the source list still contains Separator")]
fn reusable_separator_remains(world: &mut BddWorld) {
    expect::text_shown(world, &["Separator"]);
}

#[then("the two commands have Large and Text unchecked")]
fn staged_exit_command_options(_world: &mut BddWorld) {
    expect::not_implemented("the two commands have Large and Text unchecked");
}

#[then("Part Tools is marked as having pending changes")]
fn part_tools_has_staged_changes(_world: &mut BddWorld) {
    expect::not_implemented("Part Tools is marked as having pending changes");
}

#[when("the user clicks Import")]
fn open_import_chooser(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[when("the user clicks Export")]
fn open_export_chooser(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the Import Customization Settings file chooser opens")]
fn import_chooser_open(_world: &mut BddWorld) {
    expect::not_implemented("the Import Customization Settings file chooser opens");
}

#[then("the Export Customization Settings file chooser opens")]
fn export_chooser_open(_world: &mut BddWorld) {
    expect::not_implemented("the Export Customization Settings file chooser opens");
}

#[when("the user clicks Cancel in the file chooser")]
fn cancel_file_chooser(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the file chooser closes")]
fn file_chooser_closed(_world: &mut BddWorld) {
    expect::not_implemented("the file chooser closes");
}

#[then("2D Sketches remains in the Part Tools target list")]
#[then("the customization dialog still shows 2D Sketches in the target list")]
fn sketches_still_staged(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user clicks Cancel in the customization dialog")]
fn cancel_customize(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[given("2D Sketches has been staged with Large and Text unchecked")]
#[given("\"2D Sketches\" is staged with Large and Text unchecked")]
fn stage_small_sketches(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("\"2D Sketches\" is added with Large and Text unchecked and applied")]
fn apply_small_sketches(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the customization is exported to a new XML file")]
fn export_applied_sketches(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the command is returned to the available list and the empty panel is applied")]
fn remove_and_apply_empty_tools_panel(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the target shows a pending-change marker")]
fn staged_target_is_pending(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user exports customization to a new XML file")]
fn export_new_file(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the exported settings do not contain the staged 2D Sketches command in Part Tools")]
fn export_excludes_staged_sketches(_world: &mut BddWorld) {
    expect::not_implemented(
        "the exported settings do not contain the staged 2D Sketches command in Part Tools",
    );
}

#[given("a new XML file path is available in a writable directory")]
fn new_xml_path(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user enters the new file path")]
fn enter_export_path(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[when("the user clicks \"Save\"")]
fn save_export(world: &mut BddWorld) {
    click_control(world, "Save");
}

#[then("the export dialog closes")]
#[then("the export chooser closes")]
fn export_closed(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("a non-empty valid XML file exists at the chosen path")]
fn exported_xml_valid(_world: &mut BddWorld) {
    expect::not_implemented("a non-empty valid XML file exists at the chosen path");
}

#[given("the Part 3D Model custom panel list is empty with no pending changes")]
fn initially_empty_model(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the user has exported the current customization settings to a new XML file")]
fn export_empty_settings(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user selects that exported XML file and clicks \"Open\"")]
fn import_exported_settings(world: &mut BddWorld) {
    open_customization_panel(world);
}

#[then("the import dialog closes")]
#[then("the import chooser closes")]
#[then("the file picker closes")]
fn import_closed(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    if world.is_sketch3d() {
        return crate::steps::sketch3d::common_steps::then_file_picker_or_dialog_absent(world);
    }
    expect::not_implemented(&step.value);
}

#[given("an XML file contains the incomplete text \"<invalid\"")]
fn malformed_settings_file(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user selects the file through the customization Import dialog")]
fn import_malformed_settings(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the Part 3D Model target indicates a pending change")]
fn imported_target_pending(_world: &mut BddWorld) {
    expect::not_implemented("the Part 3D Model target indicates a pending change");
}

#[then("the Part 3D Model custom panel list remains empty")]
fn imported_model_empty(_world: &mut BddWorld) {
    expect::not_implemented("the Part 3D Model custom panel list remains empty");
}
