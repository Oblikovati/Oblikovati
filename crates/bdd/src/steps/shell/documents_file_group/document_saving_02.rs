// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-saving` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the subfolder is highlighted without opening")]
fn dialog_navigation_folder_selected_without_opening(world: &mut BddWorld) {
    step_check(
        world,
        "document_saving",
        "dialog_navigation.folder_selected_without_opening.40",
    );
}

#[then("the file name field still displays the selected part file name")]
#[then("the file name field still displays the part file name")]
fn dialog_navigation_selected_name_retained(world: &mut BddWorld) {
    step_check(
        world,
        "document_saving",
        "dialog_navigation.selected_name_retained.41",
    );
}

#[when("the user clicks empty space in the file list")]
fn dialog_navigation_clear_list_selection(world: &mut BddWorld) {
    step_op(
        world,
        "document_saving",
        "dialog_navigation.clear_list_selection.42",
    );
}

#[then("no file or folder is highlighted")]
fn dialog_navigation_no_list_selection(world: &mut BddWorld) {
    step_check(
        world,
        "document_saving",
        "dialog_navigation.no_list_selection.43",
    );
}

#[given("the file list is displayed in Details view")]
#[then("the file list displays rows with name, modification date, type and size columns")]
fn dialog_navigation_details_columns(world: &mut BddWorld) {
    step_op(
        world,
        "document_saving",
        "dialog_navigation.details_columns.44",
    );
}

#[when("I activate the file-list view control")]
#[when("the user activates the file-list view control")]
fn dialog_navigation_activate_view(world: &mut BddWorld) {
    step_op(
        world,
        "document_saving",
        "dialog_navigation.activate_view.45",
    );
}

#[then("the file list displays thumbnail tiles with names and file information")]
fn dialog_navigation_tiles_shown(world: &mut BddWorld) {
    step_check(world, "document_saving", "dialog_navigation.tiles_shown.46");
}

#[then("the proposed file name and preview settings remain displayed")]
fn dialog_navigation_name_and_preview_remain(world: &mut BddWorld) {
    step_check(
        world,
        "document_saving",
        "dialog_navigation.name_and_preview_remain.47",
    );
}

#[when("I choose the Details view shortcut")]
#[when("the user chooses the Details view shortcut")]
fn dialog_navigation_choose_details_shortcut(world: &mut BddWorld) {
    step_op(
        world,
        "document_saving",
        "dialog_navigation.choose_details_shortcut.48",
    );
}

#[then("the proposed file name remains displayed")]
fn dialog_navigation_name_remains(world: &mut BddWorld) {
    step_check(
        world,
        "document_saving",
        "dialog_navigation.name_remains.49",
    );
}

#[when("I select the existing part file")]
#[when("the user selects the existing part file")]
#[when("the user selects `ExistingPart.opd`")]
fn dialog_navigation_select_existing_part(world: &mut BddWorld) {
    step_op(
        world,
        "document_saving",
        "dialog_navigation.select_existing_part.50",
    );
}

#[when("the user chooses Save")]
fn dialog_navigation_choose_save(world: &mut BddWorld) {
    step_op(world, "document_saving", "dialog_navigation.choose_save.51");
}

#[then("a confirmation identifies the existing file and asks whether to replace it")]
fn dialog_navigation_replace_asked(world: &mut BddWorld) {
    step_check(
        world,
        "document_saving",
        "dialog_navigation.replace_asked.52",
    );
}

#[then("Save As remains open with the existing file name displayed")]
fn dialog_navigation_save_as_remains(world: &mut BddWorld) {
    step_check(
        world,
        "document_saving",
        "dialog_navigation.save_as_remains.53",
    );
}

#[then("the new unsaved part remains active")]
fn dialog_navigation_new_unsaved_remains(world: &mut BddWorld) {
    step_check(
        world,
        "document_saving",
        "dialog_navigation.new_unsaved_remains.54",
    );
}

#[given(
    "a writable copy of `fixtures/cad/single-occurrence.oad` is staged in an isolated working folder"
)]
fn generated_part_save_stage_single_occurrence(world: &mut BddWorld) {
    step_op(
        world,
        "document_saving",
        "generated_part_save.stage_single_occurrence.55",
    );
}

#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-rect-8mm.opd` is staged in its `extrusion` subfolder so the component reference resolves"
)]
fn generated_part_save_stage_component_reference(world: &mut BddWorld) {
    step_op(
        world,
        "document_saving",
        "generated_part_save.stage_component_reference.56",
    );
}

#[given("the user opens the staged assembly")]
fn generated_part_save_open_staged_assembly(world: &mut BddWorld) {
    step_op(
        world,
        "document_saving",
        "generated_part_save.open_staged_assembly.57",
    );
}

#[given("the working folder has no previously generated Simplify part")]
fn generated_part_save_no_prior_simplify_part(world: &mut BddWorld) {
    step_op(
        world,
        "document_saving",
        "generated_part_save.no_prior_simplify_part.58",
    );
}

#[given("the user places a second occurrence of the native part 60 mm along X from the first")]
fn generated_part_save_place_second_occurrence(world: &mut BddWorld) {
    step_op(
        world,
        "document_saving",
        "generated_part_save.place_second_occurrence.59",
    );
}

#[given("the user simplifies the assembly with New Part File and accepts its defaults")]
fn generated_part_save_simplify_with_defaults(world: &mut BddWorld) {
    step_op(
        world,
        "document_saving",
        "generated_part_save.simplify_with_defaults.60",
    );
}

#[given("the resulting part is active with two solid bodies and a source-assembly reference")]
fn generated_part_save_resulting_part_active(world: &mut BddWorld) {
    step_op(
        world,
        "document_saving",
        "generated_part_save.resulting_part_active.61",
    );
}

#[given("the assigned output path is clean and its part file is absent")]
fn generated_part_save_assigned_output_path_absent(world: &mut BddWorld) {
    step_op(
        world,
        "document_saving",
        "generated_part_save.assigned_output_path_absent.62",
    );
}

#[then("the part file is written to its assigned output location")]
fn generated_part_save_part_written_to_assigned_location(world: &mut BddWorld) {
    step_check(
        world,
        "document_saving",
        "generated_part_save.part_written_to_assigned_location.63",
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
    step_op(
        world,
        "document_saving",
        "native_fixtures.published_save_as_folder.64",
    );
}

#[given(
    "a writable copy of `fixtures/cad/blank-metric-part.opd` is open as a saved empty part in the MCAD Software"
)]
#[given(
    "a writable copy of `fixtures/cad/blank-metric-part.opd` is open as a saved active part in the MCAD Software"
)]
fn native_fixtures_open_published_empty_part(world: &mut BddWorld) {
    step_op(
        world,
        "document_saving",
        "native_fixtures.open_published_empty_part.65",
    );
}

#[given("`fixtures/cad/quick-access-toolbar/PartOne.opd` is open in the MCAD Software")]
fn native_fixtures_open_other_published_part(world: &mut BddWorld) {
    step_op(
        world,
        "document_saving",
        "native_fixtures.open_other_published_part.66",
    );
}

#[given("the user creates a new unsaved metric part")]
fn native_fixtures_new_unsaved_metric_part(world: &mut BddWorld) {
    step_op(
        world,
        "document_saving",
        "native_fixtures.new_unsaved_metric_part.67",
    );
}

#[given("the user creates and finishes an empty sketch on the XY datum plane")]
fn native_fixtures_finish_empty_sketch(world: &mut BddWorld) {
    step_op(
        world,
        "document_saving",
        "native_fixtures.finish_empty_sketch.68",
    );
}

#[given("the unsaved part containing that sketch is active")]
#[given("the unsaved modified part is active")]
fn native_fixtures_active_modified_part(world: &mut BddWorld) {
    step_op(
        world,
        "document_saving",
        "native_fixtures.active_modified_part.69",
    );
}

#[given("a saved part is active in the MCAD Software")]
fn save_as_commands_saved_part_active(world: &mut BddWorld) {
    step_op(
        world,
        "document_saving",
        "save_as_commands.saved_part_active.70",
    );
}

#[when("I open the application menu")]
#[when("the user opens the application menu")]
fn save_as_commands_open_app_menu(world: &mut BddWorld) {
    step_op(
        world,
        "document_saving",
        "save_as_commands.open_app_menu.71",
    );
}

#[when("I expand Save As")]
#[when("the user expands Save As")]
fn save_as_commands_expand_save_as(world: &mut BddWorld) {
    step_op(
        world,
        "document_saving",
        "save_as_commands.expand_save_as.72",
    );
}

#[then("the menu offers Save As and Save Copy As")]
fn save_as_commands_offers_save_as(world: &mut BddWorld) {
    step_check(
        world,
        "document_saving",
        "save_as_commands.offers_save_as.73",
    );
}

#[then("the submenu offers Save As and Save Copy As")]
fn save_as_commands_save_as_rows(world: &mut BddWorld) {
    step_check(world, "document_saving", "save_as_commands.save_as_rows.74");
}

#[then("it offers Save Copy As Template and Pack and Go")]
fn save_as_commands_offers_template(world: &mut BddWorld) {
    step_check(
        world,
        "document_saving",
        "save_as_commands.offers_template.75",
    );
}
