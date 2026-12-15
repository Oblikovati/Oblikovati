// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-opening` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the part document tab remains available")]
fn drawing_fixture_part_tab_remains(world: &mut BddWorld) {
    step_check(
        world,
        "document_opening",
        "drawing_fixture.part_tab_remains.41",
    );
}

#[given("a saved drawing is selected with its Options pane displayed")]
fn drawing_options_drawing_selected(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "drawing_options.drawing_selected.42",
    );
}

#[given("Load in Defer Mode is unchecked")]
#[given("Load in Defer Mode is unchecked for the first drawing")]
#[then("Load in Defer Mode is unchecked")]
#[then("Load in Defer Mode is unchecked for the second drawing")]
fn drawing_options_defer_off(world: &mut BddWorld) {
    step_op(world, "document_opening", "drawing_options.defer_off.43");
}

#[given("Skip all unresolved files is checked")]
fn drawing_options_skip_on(world: &mut BddWorld) {
    step_op(world, "document_opening", "drawing_options.skip_on.44");
}

#[when("I select Load in Defer Mode")]
#[when("the user selects Load in Defer Mode")]
#[when("I clear Load in Defer Mode")]
#[when("the user clears Load in Defer Mode")]
fn drawing_options_toggle_defer(world: &mut BddWorld) {
    step_op(world, "document_opening", "drawing_options.toggle_defer.45");
}

#[then("Skip all unresolved files is unavailable")]
fn drawing_options_skip_off(world: &mut BddWorld) {
    step_check(world, "document_opening", "drawing_options.skip_off.46");
}

#[then("Skip all unresolved files is available and unchecked")]
fn drawing_options_skip_clear(world: &mut BddWorld) {
    step_check(world, "document_opening", "drawing_options.skip_clear.47");
}

#[then("the selected drawing and its preview remain displayed")]
fn drawing_options_drawing_kept(world: &mut BddWorld) {
    step_check(world, "document_opening", "drawing_options.drawing_kept.48");
}

#[given("two saved drawings are visible in the same folder")]
fn drawing_options_two_drawings(world: &mut BddWorld) {
    step_op(world, "document_opening", "drawing_options.two_drawings.49");
}

#[given("the first drawing is selected in the Options pane")]
fn drawing_options_first_selected(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "drawing_options.first_selected.50",
    );
}

#[when("I select the second drawing")]
#[when("the user selects the second drawing")]
fn drawing_options_select_second(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "drawing_options.select_second.51",
    );
}

#[then("the second drawing is selected and its file name is displayed")]
fn drawing_options_second_shown(world: &mut BddWorld) {
    step_check(world, "document_opening", "drawing_options.second_shown.52");
}

#[when("I select the first drawing again")]
#[when("the user selects the first drawing again")]
fn drawing_options_select_first_again(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "drawing_options.select_first_again.53",
    );
}

#[then("the drawing remains selected without being opened")]
fn drawing_options_still_selected(world: &mut BddWorld) {
    step_check(
        world,
        "document_opening",
        "drawing_options.still_selected.54",
    );
}

#[given("a saved assembly with visible components is available and not already open")]
fn express_fixture_saved_assembly(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "express_fixture.saved_assembly.55",
    );
}

#[when("the user opens the file selection dialog")]
fn express_fixture_file_selection_dialog(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "express_fixture.file_selection_dialog.56",
    );
}

#[when("the user selects the assembly and enable Load in Express Mode")]
fn express_fixture_select_express(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "express_fixture.select_express.57",
    );
}

#[then("the assembly opens in a new active document tab")]
fn express_fixture_assembly_opens(world: &mut BddWorld) {
    step_check(
        world,
        "document_opening",
        "express_fixture.assembly_opens.58",
    );
}

#[then("its component geometry is visible in the viewport")]
fn express_fixture_component_visible(world: &mut BddWorld) {
    step_check(
        world,
        "document_opening",
        "express_fixture.component_visible.59",
    );
}

#[then("the assembly browser lists its components")]
fn express_fixture_assembly_components(world: &mut BddWorld) {
    step_check(
        world,
        "document_opening",
        "express_fixture.assembly_components.60",
    );
}

#[then("the assembly ribbon offers Load Full")]
fn express_fixture_offers_load_full(world: &mut BddWorld) {
    step_check(
        world,
        "document_opening",
        "express_fixture.offers_load_full.61",
    );
}

#[when("the user chooses Load Full")]
fn express_fixture_load_full(world: &mut BddWorld) {
    step_op(world, "document_opening", "express_fixture.load_full.62");
}

#[then("the assembly remains active with its component geometry displayed")]
fn express_fixture_still_visible(world: &mut BddWorld) {
    step_check(
        world,
        "document_opening",
        "express_fixture.still_visible.63",
    );
}

#[then("Load Full is no longer displayed in the ribbon")]
fn express_fixture_no_load_full(world: &mut BddWorld) {
    step_check(world, "document_opening", "express_fixture.no_load_full.64");
}

#[then("the Finish and Simplify commands are available")]
#[then("Finish and Simplify are visible and enabled as ribbon commands; neither is invoked")]
fn express_fixture_full_commands(world: &mut BddWorld) {
    step_check(
        world,
        "document_opening",
        "express_fixture.full_commands.65",
    );
}

#[given(
    "a writable copy of `fixtures/cad/document-opening/folder-navigation/NativeParent/NativeChild/NavigationDrawing.odd` is staged in a child folder"
)]
fn folder_reopening_stage_navigation_drawing(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "folder_reopening.stage_navigation_drawing.66",
    );
}

#[given("the user opens and saves that drawing to establish its preview")]
fn folder_reopening_save_navigation_drawing(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "folder_reopening.save_navigation_drawing.67",
    );
}

#[given("a drawing was opened from a child folder in the MCAD Software")]
#[given("a drawing was opened from that child folder in the MCAD Software")]
#[given("`NavigationDrawing.odd` was opened from that child folder")]
fn folder_reopening_opened_from_child(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "folder_reopening.opened_from_child.68",
    );
}

#[given("that drawing remains active")]
fn folder_reopening_drawing_active(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "folder_reopening.drawing_active.69",
    );
}

#[given("the Open dialog is showing the same child folder")]
fn folder_reopening_showing_child(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "folder_reopening.showing_child.70",
    );
}

#[when("I reopen the Open dialog in the same session")]
#[when("the user reopens the Open dialog in the same session")]
fn folder_reopening_reopen(world: &mut BddWorld) {
    step_op(world, "document_opening", "folder_reopening.reopen.71");
}

#[then("it displays the original child folder")]
fn folder_reopening_original_folder(world: &mut BddWorld) {
    step_check(
        world,
        "document_opening",
        "folder_reopening.original_folder.72",
    );
}

#[then("the file name field identifies the previously opened drawing")]
fn folder_reopening_name_previous(world: &mut BddWorld) {
    step_check(
        world,
        "document_opening",
        "folder_reopening.name_previous.73",
    );
}

#[then("the drawing preview is displayed")]
fn folder_reopening_drawing_preview(world: &mut BddWorld) {
    step_check(
        world,
        "document_opening",
        "folder_reopening.drawing_preview.74",
    );
}

#[given("its project navigation pane shows libraries and recent folders")]
#[then("libraries and recent folders are displayed again")]
fn lists_project_pane(world: &mut BddWorld) {
    step_op(world, "document_opening", "lists.project_pane.75");
}

#[when("I switch to the system folder navigation pane")]
#[when("the user switches to the system folder navigation pane")]
fn lists_system_pane(world: &mut BddWorld) {
    step_op(world, "document_opening", "lists.system_pane.76");
}

#[then("common system locations are displayed in the navigation pane")]
fn lists_system_rows(world: &mut BddWorld) {
    step_check(world, "document_opening", "lists.system_rows.77");
}

#[when("I switch back to the project navigation pane")]
#[when("the user switches back to the project navigation pane")]
fn lists_back_project(world: &mut BddWorld) {
    step_op(world, "document_opening", "lists.back_project.78");
}

#[when("I choose the thumbnail view control")]
#[when("the user chooses the thumbnail view control")]
fn lists_tiles_control(world: &mut BddWorld) {
    step_op(world, "document_opening", "lists.tiles_control.79");
}

#[then("files are displayed as thumbnail tiles")]
fn lists_shown_as_tiles(world: &mut BddWorld) {
    step_check(world, "document_opening", "lists.shown_as_tiles.80");
}
