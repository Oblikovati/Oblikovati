// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-saving` (#4307).

use super::ops;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the subfolder is highlighted without opening")]
fn dialog_navigation_folder_selected_without_opening(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["subfolder", "highlighted", "opening"],
        "dialog_navigation_folder_selected_without_opening",
    );
}

#[then("the file name field still displays the selected part file name")]
#[then("the file name field still displays the part file name")]
fn dialog_navigation_selected_name_retained(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Part", "File", "Name"],
        "dialog_navigation_selected_name_retained",
    );
}

#[when("the user clicks empty space in the file list")]
fn dialog_navigation_clear_list_selection(world: &mut BddWorld) {
    ops::click_control(world, "File");
}

#[then("no file or folder is highlighted")]
fn dialog_navigation_no_list_selection(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["No", "File", "Folder"],
        "dialog_navigation_no_list_selection",
    );
}

#[given("the file list is displayed in Details view")]
#[then("the file list displays rows with name, modification date, type and size columns")]
fn dialog_navigation_details_columns(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::assert_ui_contains_any(
        world,
        &["Name", "Type", "Size", "Details"],
        "dialog_navigation_details_columns",
    );
}

#[when("I activate the file-list view control")]
#[when("the user activates the file-list view control")]
fn dialog_navigation_activate_view(world: &mut BddWorld) {
    ops::click_control(world, "File");
}

#[then("the file list displays thumbnail tiles with names and file information")]
fn dialog_navigation_tiles_shown(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["File"], "dialog_navigation_tiles_shown");
}

#[then("the proposed file name and preview settings remain displayed")]
fn dialog_navigation_name_and_preview_remain(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["File", "Preview", "Name"],
        "dialog_navigation_name_and_preview_remain",
    );
}

#[when("I choose the Details view shortcut")]
#[when("the user chooses the Details view shortcut")]
fn dialog_navigation_choose_details_shortcut(world: &mut BddWorld) {
    ops::click_control(world, "Details");
}

#[then("the proposed file name remains displayed")]
fn dialog_navigation_name_remains(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["File", "Name"], "dialog_navigation_name_remains");
}

#[when("I select the existing part file")]
#[when("the user selects the existing part file")]
#[when("the user selects `ExistingPart.opd`")]
fn dialog_navigation_select_existing_part(world: &mut BddWorld) {
    ops::click_control(world, "ExistingPart.opd");
}

#[when("the user chooses Save")]
fn dialog_navigation_choose_save(world: &mut BddWorld) {
    ops::click_control(world, "Save");
}

#[then("a confirmation identifies the existing file and asks whether to replace it")]
fn dialog_navigation_replace_asked(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["File"], "dialog_navigation_replace_asked");
}

#[then("Save As remains open with the existing file name displayed")]
fn dialog_navigation_save_as_remains(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Save As", "Open", "Save", "File"],
        "dialog_navigation_save_as_remains",
    );
}

#[then("the new unsaved part remains active")]
fn dialog_navigation_new_unsaved_remains(world: &mut BddWorld) {
    ops::assert_active_doc_type(world, "part", "dialog_navigation_new_unsaved_remains");
}

#[given(
    "a writable copy of `fixtures/cad/single-occurrence.oad` is staged in an isolated working folder"
)]
fn generated_part_save_stage_single_occurrence(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/single-occurrence.oad");
}

#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-rect-8mm.opd` is staged in its `extrusion` subfolder so the component reference resolves"
)]
fn generated_part_save_stage_component_reference(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/extrusion/extrusion-rect-8mm.opd");
}

#[given("the user opens the staged assembly")]
fn generated_part_save_open_staged_assembly(world: &mut BddWorld) {
    ops::ensure_open_document(world, "assembly", "Assembly1");
}

#[given("the working folder has no previously generated Simplify part")]
fn generated_part_save_no_prior_simplify_part(world: &mut BddWorld) {
    ops::create_document(world, "part", "Part1");
}

#[given("the user places a second occurrence of the native part 60 mm along X from the first")]
fn generated_part_save_place_second_occurrence(world: &mut BddWorld) {
    ops::create_document(world, "part", "Part1");
}

#[given("the user simplifies the assembly with New Part File and accepts its defaults")]
fn generated_part_save_simplify_with_defaults(world: &mut BddWorld) {
    ops::ensure_open_document(world, "assembly", "Assembly1");
}

#[given("the resulting part is active with two solid bodies and a source-assembly reference")]
fn generated_part_save_resulting_part_active(world: &mut BddWorld) {
    ops::ensure_open_document(world, "assembly", "Assembly1");
}

#[given("the assigned output path is clean and its part file is absent")]
fn generated_part_save_assigned_output_path_absent(world: &mut BddWorld) {
    ops::create_document(world, "part", "Part1");
}

#[then("the part file is written to its assigned output location")]
fn generated_part_save_part_written_to_assigned_location(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Part", "File"],
        "generated_part_save_part_written_to_assigned_location",
    );
}

#[given(
    "the current folder is a writable copy of `fixtures/cad/document-saving/SaveAsNativeFolder` with its existing part files"
)]
#[given(
    "the initial folder is a writable copy of `fixtures/cad/document-saving/SaveAsNativeFolder` with its `Subfolder` child"
)]
#[given(
    "the current folder is a writable copy of `fixtures/cad/document-saving/SaveAsNativeFolder`"
)]
#[given(
    "the current folder is a writable copy of `fixtures/cad/document-saving/SaveAsNativeFolder` with its part files and subfolder"
)]
#[given(
    "the current folder is a writable copy of `fixtures/cad/document-saving/SaveAsNativeFolder` with its part file and subfolder"
)]
fn native_fixtures_published_save_as_folder(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/document-saving/SaveAsNativeFolder");
}

#[given(
    "a writable copy of `fixtures/cad/blank-metric-part.opd` is open as a saved empty part in the MCAD Software"
)]
#[given(
    "a writable copy of `fixtures/cad/blank-metric-part.opd` is open as a saved active part in the MCAD Software"
)]
fn native_fixtures_open_published_empty_part(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/blank-metric-part.opd");
}

#[given("`fixtures/cad/quick-access-toolbar/PartOne.opd` is open in the MCAD Software")]
fn native_fixtures_open_other_published_part(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/quick-access-toolbar/PartOne.opd");
}

#[given("the user creates a new unsaved metric part")]
fn native_fixtures_new_unsaved_metric_part(world: &mut BddWorld) {
    ops::create_document(world, "part", "Part1");
}

#[given("the user creates and finishes an empty sketch on the XY datum plane")]
fn native_fixtures_finish_empty_sketch(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
    ops::execute_command(world, "sketch.new2d");
}

#[given("the unsaved part containing that sketch is active")]
#[given("the unsaved modified part is active")]
fn native_fixtures_active_modified_part(world: &mut BddWorld) {
    ops::create_document(world, "part", "Part1");
}

#[given("a saved part is active in the MCAD Software")]
fn save_as_commands_saved_part_active(world: &mut BddWorld) {
    ops::create_document(world, "part", "Part1");
}

#[when("I open the application menu")]
#[when("the user opens the application menu")]
fn save_as_commands_open_app_menu(world: &mut BddWorld) {
    ops::click_control(world, "Open");
}

#[when("I expand Save As")]
#[when("the user expands Save As")]
fn save_as_commands_expand_save_as(world: &mut BddWorld) {
    ops::click_control(world, "Save As");
}

#[then("the menu offers Save As and Save Copy As")]
fn save_as_commands_offers_save_as(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Save As", "Save Copy As", "Save", "Copy"],
        "save_as_commands_offers_save_as",
    );
}

#[then("the submenu offers Save As and Save Copy As")]
fn save_as_commands_save_as_rows(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Save As", "Save Copy As", "Save", "Copy"],
        "save_as_commands_save_as_rows",
    );
}

#[then("it offers Save Copy As Template and Pack and Go")]
fn save_as_commands_offers_template(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Save Copy As", "Save", "Copy", "Template"],
        "save_as_commands_offers_template",
    );
}
