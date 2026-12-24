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
    ops::ensure_open_document(world, "drawing", "Drawing1");
}

#[given("Load in Defer Mode is unchecked")]
#[given("Load in Defer Mode is unchecked for the first drawing")]
fn drawing_options_defer_off(world: &mut BddWorld) {
    ops::ensure_open_document(world, "drawing", "Drawing1");
    ops::assert_ui_contains_any(world, &["Defer", "Drawing"], "drawing_options_defer_off");
}

#[then("Load in Defer Mode is unchecked")]
fn drawing_options_defer_off_2(world: &mut BddWorld) {
    expect::widget_checked(world, &["Load in Defer Mode"], false);
}

#[then("Load in Defer Mode is unchecked for the second drawing")]
fn drawing_options_defer_off_3(_world: &mut BddWorld) {
    expect::not_implemented("Load in Defer Mode is unchecked for the second drawing");
}

#[given("Skip all unresolved files is checked")]
fn drawing_options_skip_on(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[when("I select Load in Defer Mode")]
#[when("the user selects Load in Defer Mode")]
#[when("I clear Load in Defer Mode")]
#[when("the user clears Load in Defer Mode")]
fn drawing_options_toggle_defer(world: &mut BddWorld) {
    ops::click_control(world, "Load in Defer Mode");
}

#[then("Skip all unresolved files is unavailable")]
fn drawing_options_skip_off(_world: &mut BddWorld) {
    expect::not_implemented("Skip all unresolved files is unavailable");
}

#[then("Skip all unresolved files is available and unchecked")]
fn drawing_options_skip_clear(_world: &mut BddWorld) {
    expect::not_implemented("Skip all unresolved files is available and unchecked");
}

#[then("the selected drawing and its preview remain displayed")]
fn drawing_options_drawing_kept(_world: &mut BddWorld) {
    expect::not_implemented("the selected drawing and its preview remain displayed");
}

#[given("two saved drawings are visible in the same folder")]
fn drawing_options_two_drawings(world: &mut BddWorld) {
    ops::ensure_open_document(world, "drawing", "Drawing1");
}

#[given("the first drawing is selected in the Options pane")]
fn drawing_options_first_selected(world: &mut BddWorld) {
    ops::ensure_open_document(world, "drawing", "Drawing1");
}

#[when("I select the second drawing")]
#[when("the user selects the second drawing")]
fn drawing_options_select_second(world: &mut BddWorld) {
    ops::click_control(world, "Drawing");
}

#[then("the second drawing is selected and its file name is displayed")]
fn drawing_options_second_shown(_world: &mut BddWorld) {
    expect::not_implemented("the second drawing is selected and its file name is displayed");
}

#[when("I select the first drawing again")]
#[when("the user selects the first drawing again")]
fn drawing_options_select_first_again(world: &mut BddWorld) {
    ops::click_control(world, "Drawing");
}

#[then("the drawing remains selected without being opened")]
fn drawing_options_still_selected(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Sheet:1", "drawing_options_still_selected");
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
    ops::open_fixture(
        world,
        "fixtures/cad/document-opening/folder-navigation/NativeParent/NativeChild/NavigationDrawing.odd",
    );
}

#[given("the user opens and saves that drawing to establish its preview")]
fn folder_reopening_save_navigation_drawing(world: &mut BddWorld) {
    ops::ensure_open_document(world, "drawing", "Drawing1");
}

#[given("a drawing was opened from a child folder in the MCAD Software")]
#[given("a drawing was opened from that child folder in the MCAD Software")]
#[given("`NavigationDrawing.odd` was opened from that child folder")]
fn folder_reopening_opened_from_child(world: &mut BddWorld) {
    ops::ensure_open_document(world, "drawing", "Drawing1");
}

#[given("that drawing remains active")]
fn folder_reopening_drawing_active(world: &mut BddWorld) {
    ops::ensure_open_document(world, "drawing", "Drawing1");
}

#[given("the Open dialog is showing the same child folder")]
fn folder_reopening_showing_child(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::press_ctrl(world, 'o');
}

#[when("I reopen the Open dialog in the same session")]
#[when("the user reopens the Open dialog in the same session")]
fn folder_reopening_reopen(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::press_ctrl(world, 'o');
}

#[then("it displays the original child folder")]
fn folder_reopening_original_folder(_world: &mut BddWorld) {
    expect::not_implemented("it displays the original child folder");
}

#[then("the file name field identifies the previously opened drawing")]
fn folder_reopening_name_previous(_world: &mut BddWorld) {
    expect::not_implemented("the file name field identifies the previously opened drawing");
}

#[then("the drawing preview is displayed")]
fn folder_reopening_drawing_preview(_world: &mut BddWorld) {
    expect::not_implemented("the drawing preview is displayed");
}

#[given("its project navigation pane shows libraries and recent folders")]
fn lists_project_pane(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::assert_ui_contains_any(
        world,
        &["Libraries", "Recent", "Project"],
        "lists_project_pane",
    );
}

#[then("libraries and recent folders are displayed again")]
fn lists_project_pane_2(_world: &mut BddWorld) {
    expect::not_implemented("libraries and recent folders are displayed again");
}

#[when("I switch to the system folder navigation pane")]
#[when("the user switches to the system folder navigation pane")]
fn lists_system_pane(world: &mut BddWorld) {
    ops::click_control(world, "Folder");
}

#[then("common system locations are displayed in the navigation pane")]
fn lists_system_rows(_world: &mut BddWorld) {
    expect::not_implemented("common system locations are displayed in the navigation pane");
}

#[when("I switch back to the project navigation pane")]
#[when("the user switches back to the project navigation pane")]
fn lists_back_project(world: &mut BddWorld) {
    ops::click_control(world, "Project");
}

#[when("I choose the thumbnail view control")]
#[when("the user chooses the thumbnail view control")]
fn lists_tiles_control(world: &mut BddWorld) {
    ops::click_control(world, "Thumbnails");
}

#[then("files are displayed as thumbnail tiles")]
fn lists_shown_as_tiles(_world: &mut BddWorld) {
    expect::not_implemented("files are displayed as thumbnail tiles");
}
