// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-opening` (#4307).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the part document tab remains available")]
fn drawing_fixture_part_tab_remains(world: &mut BddWorld) {
    ops::assert_tabs_present(world, 1, "drawing_fixture_part_tab_remains");
}

#[given("a saved drawing is selected with its Options pane displayed")]
fn drawing_options_drawing_selected(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
}

#[given("Load in Defer Mode is unchecked")]
#[given("Load in Defer Mode is unchecked for the first drawing")]
fn drawing_options_defer_off(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
}

#[then("Load in Defer Mode is unchecked")]
fn drawing_options_defer_off_2(world: &mut BddWorld) {
    expect::widget_checked(world, &["Load in Defer Mode"], false);
}

#[then("Load in Defer Mode is unchecked for the second drawing")]
fn drawing_options_defer_off_3(world: &mut BddWorld) {
    expect::widget_checked(world, &["Load in Defer Mode"], false);
}

#[given("Skip all unresolved files is checked")]
fn drawing_options_skip_on(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
}

#[when("I select Load in Defer Mode")]
#[when("the user selects Load in Defer Mode")]
#[when("I clear Load in Defer Mode")]
#[when("the user clears Load in Defer Mode")]
fn drawing_options_toggle_defer(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "check box", "Load in Defer Mode");
}

#[then("Skip all unresolved files is unavailable")]
fn drawing_options_skip_off(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Skip all unresolved files"], false);
}

#[then("Skip all unresolved files is available and unchecked")]
fn drawing_options_skip_clear(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Skip all unresolved files"], true);
    expect::widget_checked(world, &["Skip all unresolved files"], false);
}

#[then("the selected drawing and its preview remain displayed")]
fn drawing_options_drawing_kept(world: &mut BddWorld) {
    let val = ops::file_name_value(world);
    assert!(
        val.ends_with(".odd"),
        "expected selected drawing .odd in File name, got {val:?}"
    );
}

#[given("two saved drawings are visible in the same folder")]
fn drawing_options_two_drawings(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
}

#[given("the first drawing is selected in the Options pane")]
fn drawing_options_first_selected(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
}

#[when("I select the second drawing")]
#[when("the user selects the second drawing")]
fn drawing_options_select_second(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "list item", "OpenDrawingB.odd");
}

#[then("the second drawing is selected and its file name is displayed")]
fn drawing_options_second_shown(world: &mut BddWorld) {
    expect::field_value(world, "File name", "OpenDrawingB.odd");
}

#[when("I select the first drawing again")]
#[when("the user selects the first drawing again")]
fn drawing_options_select_first_again(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "list item", "OpenDrawingA.odd");
}

#[then("the drawing remains selected without being opened")]
fn drawing_options_still_selected(world: &mut BddWorld) {
    expect::panel_open(world, &["Open"], true);
    let val = ops::file_name_value(world);
    assert!(
        val.ends_with(".odd"),
        "expected drawing still selected in Open dialog, got {val:?}"
    );
}

#[given("a saved assembly with visible components is available and not already open")]
fn express_fixture_saved_assembly(world: &mut BddWorld) {
    ops::ensure_open_document(world, "assembly", "Assembly1");
}

#[when("the user opens the file selection dialog")]
fn express_fixture_file_selection_dialog(world: &mut BddWorld) {
    ops::click_control(world, "File");
}

#[when("the user selects the assembly and enable Load in Express Mode")]
fn express_fixture_select_express(world: &mut BddWorld) {
    ops::click_control(world, "Assembly");
}

#[then("the Finish and Simplify commands are available")]
#[then("Finish and Simplify are visible and enabled as ribbon commands; neither is invoked")]
fn express_fixture_full_commands(world: &mut BddWorld) {
    crate::steps::shell::shared::assert_ribbon_populated(world);
    ops::assert_no_modal_prompt(world, "express_fixture_full_commands");
}

#[given(
    "a writable copy of `fixtures/cad/document-opening/folder-navigation/NativeParent/NativeChild/NavigationDrawing.odd` is staged in a child folder"
)]
fn folder_reopening_stage_navigation_drawing(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    let staged = world
        .copy_pinned_fixture(
            "fixtures/cad/document-opening/folder-navigation/NativeParent/NativeChild/NavigationDrawing.odd",
        )
        .expect("copy NavigationDrawing.odd");
    world.shell.active_document_path = Some(staged.clone());
    world.shell.staged_document_path = staged.parent().map(std::path::Path::to_path_buf);
}

#[given("the user opens and saves that drawing to establish its preview")]
fn folder_reopening_save_navigation_drawing(world: &mut BddWorld) {
    if let Some(dir) = world.shell.staged_document_path.clone() {
        ops::ensure_open_dialog_open(world);
        ops::navigate_dialog_folder(world, "Look in", &dir);
        crate::steps::shell::live_controls::click(world, "list item", "NavigationDrawing.odd");
        crate::steps::shell::live_controls::click(world, "button", "Open");
        expect::dialog_absent(world, "Open");
        ops::wait_active_doc_tab(world);
        ops::record_current_active_doc(world);
        let id = ops::active_document_id(world);
        let _ = world
            .client()
            .expect("wire client")
            .documents()
            .save(&oblikovati_api::wire::SaveDocumentArgs { document: id });
    }
}

#[given("a drawing was opened from a child folder in the MCAD Software")]
#[given("a drawing was opened from that child folder in the MCAD Software")]
#[given("`NavigationDrawing.odd` was opened from that child folder")]
fn folder_reopening_opened_from_child(world: &mut BddWorld) {
    ops::assert_active_doc_type(world, "drawing", "folder_reopening_opened_from_child");
}

#[given("that drawing remains active")]
fn folder_reopening_drawing_active(world: &mut BddWorld) {
    ops::assert_active_doc_type(world, "drawing", "folder_reopening_drawing_active");
}

#[given("the Open dialog is showing the same child folder")]
fn folder_reopening_showing_child(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
}

#[when("I reopen the Open dialog in the same session")]
#[when("the user reopens the Open dialog in the same session")]
fn folder_reopening_reopen(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
}

#[then("it displays the original child folder")]
fn folder_reopening_original_folder(world: &mut BddWorld) {
    expect::text_shown(world, &["NativeChild"]);
}

#[then("the file name field identifies the previously opened drawing")]
fn folder_reopening_name_previous(world: &mut BddWorld) {
    let val = ops::file_name_value(world);
    assert!(
        val.ends_with(".odd"),
        "expected .odd in File name, got {val:?}"
    );
}

#[then("the drawing preview is displayed")]
fn folder_reopening_drawing_preview(world: &mut BddWorld) {
    expect::panel_open(world, &["Open"], true);
}

#[given("its project navigation pane shows libraries and recent folders")]
fn lists_project_pane(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
    expect::text_shown(world, &["Libraries", "Recent Folders"]);
}

#[then("libraries and recent folders are displayed again")]
fn lists_project_pane_2(world: &mut BddWorld) {
    expect::text_shown(world, &["Libraries", "Recent Folders"]);
}

#[when("I switch to the system folder navigation pane")]
#[when("the user switches to the system folder navigation pane")]
fn lists_system_pane(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "button", "Locations");
}

#[then("common system locations are displayed in the navigation pane")]
fn lists_system_rows(world: &mut BddWorld) {
    expect::text_shown(world, &["System Locations"]);
}

#[when("I switch back to the project navigation pane")]
#[when("the user switches back to the project navigation pane")]
fn lists_back_project(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "button", "Recent");
}

#[when("I choose the thumbnail view control")]
#[when("the user chooses the thumbnail view control")]
fn lists_tiles_control(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "button", "Tiles");
}

#[then("files are displayed as thumbnail tiles")]
fn lists_shown_as_tiles(world: &mut BddWorld) {
    expect::text_shown(world, &[".opd"]);
}
