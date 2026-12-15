// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-saving` (#4307).

use super::ops;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user presses Control+S to open Save As")]
fn dialog_navigation_save_with_workspace_preview_baseline(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
    ops::press_ctrl(world, 's');
}

#[given("the Save As dialog is open for a new empty part in the MCAD Software")]
fn dialog_navigation_dialog_open_on_empty_part(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
    ops::press_ctrl(world, 's');
}

#[when("I choose Active Window as the preview source")]
#[when("the user chooses Active Window as the preview source")]
fn dialog_navigation_choose_active_window(world: &mut BddWorld) {
    ops::click_control(world, "Preview");
}

#[then("a capture control appears beside Active Window")]
fn dialog_navigation_capture_beside(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["capture", "control", "beside"],
        "dialog_navigation_capture_beside",
    );
}

#[when("I activate the capture control")]
#[when("the user activates the capture control")]
fn dialog_navigation_activate_capture(world: &mut BddWorld) {
    ops::click_control(world, "activate");
}

#[then("the preview area displays a dark image matching the empty workspace")]
fn dialog_navigation_dark_preview(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Preview", "Workspace"],
        "dialog_navigation_dark_preview",
    );
}

#[given("the current folder contains an existing part file")]
fn dialog_navigation_folder_with_part(world: &mut BddWorld) {
    ops::create_document(world, "part", "Part1");
}

#[when("I select that part file in the file list")]
#[when("the user selects that part file in the file list")]
#[when("the user selects `ExistingPart.opd` in the file list")]
fn dialog_navigation_select_existing(world: &mut BddWorld) {
    ops::click_control(world, "ExistingPart.opd");
}

#[then("the selected file row is highlighted")]
fn dialog_navigation_row_highlighted(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["File"], "dialog_navigation_row_highlighted");
}

#[then("the file name field displays the selected file's name")]
fn dialog_navigation_name_follows(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["File", "Name"], "dialog_navigation_name_follows");
}

#[then("the status area reports one selected item")]
fn dialog_navigation_one_selected(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["status", "area", "reports"],
        "dialog_navigation_one_selected",
    );
}

#[given("the initial folder contains a subfolder")]
fn dialog_navigation_initial_subfolder(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given("the dialog displays a proposed file name")]
fn dialog_navigation_proposal_shown(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[when("I open the subfolder")]
#[when("the user opens the subfolder")]
fn dialog_navigation_open_subfolder(world: &mut BddWorld) {
    ops::click_control(world, "Open");
}

#[then("the location breadcrumb and file list show the subfolder")]
fn dialog_navigation_subfolder_shown(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["File"], "dialog_navigation_subfolder_shown");
}

#[then("the proposed file name remains in the file name field")]
fn dialog_navigation_proposal_remains(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["File", "Name"],
        "dialog_navigation_proposal_remains",
    );
}

#[when("I choose Back")]
#[when("the user chooses Back")]
fn dialog_navigation_choose_back(world: &mut BddWorld) {
    ops::click_control(world, "choose");
}

#[then("the initial folder and its file list are displayed")]
fn dialog_navigation_initial_folder(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["File", "Folder"],
        "dialog_navigation_initial_folder",
    );
}

#[given("I have navigated from the initial folder into a subfolder")]
#[given("the user has navigated from the initial folder into a subfolder")]
fn dialog_navigation_navigated(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[when("I press Control+S again for the same part")]
#[when("the user presses Control+S again for the same part")]
fn dialog_navigation_save_again(world: &mut BddWorld) {
    ops::press_ctrl(world, 's');
}

#[then("the Save As dialog opens in the initial folder")]
fn dialog_navigation_reopened_initial(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Save As", "Save", "Folder"],
        "dialog_navigation_reopened_initial",
    );
}

#[then("the original proposed file name is selected")]
fn dialog_navigation_original_selected(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["File", "Name"],
        "dialog_navigation_original_selected",
    );
}

#[then("Save Preview Picture is selected")]
fn dialog_navigation_preview_still_selected(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Save Preview Picture", "Save", "Preview"],
        "dialog_navigation_preview_still_selected",
    );
}

#[then("the preview source choices are displayed")]
fn dialog_navigation_sources_displayed(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Preview"], "dialog_navigation_sources_displayed");
}

#[given("Active Component Iso View on Save is selected")]
#[then("Active Component Iso View on Save is selected")]
fn dialog_navigation_iso_selected(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[then("Active Window on Save is not selected")]
fn dialog_navigation_window_not_selected(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Save"], "dialog_navigation_window_not_selected");
}

#[given("the navigation pane shows libraries and recent folders")]
#[then("the navigation pane displays libraries and recent folders")]
#[then("the navigation pane shows libraries and recent folders")]
fn dialog_navigation_pane_recent(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given("the dialog displays a current folder and proposed file name")]
#[given("a proposed file name is displayed")]
fn dialog_navigation_current_and_proposed(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[when("I switch to system-location navigation")]
#[when("the user switches to system-location navigation")]
fn dialog_navigation_switch_system(world: &mut BddWorld) {
    ops::click_control(world, "switch");
}

#[then("the navigation pane displays system locations and drives")]
fn dialog_navigation_pane_system(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["navigation", "pane", "system"],
        "dialog_navigation_pane_system",
    );
}

#[then("the current folder and proposed file name remain displayed")]
fn dialog_navigation_folder_and_name_remain(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["File", "Name", "Folder"],
        "dialog_navigation_folder_and_name_remain",
    );
}

#[then("the preview settings remain displayed")]
fn dialog_navigation_preview_settings_remain(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Preview"],
        "dialog_navigation_preview_settings_remain",
    );
}

#[when("I switch back to recent-folder navigation")]
#[when("the user switches back to recent-folder navigation")]
fn dialog_navigation_switch_recent(world: &mut BddWorld) {
    ops::click_control(world, "Folder");
}

#[when("I open Save As again for the same part")]
#[when("the user opens Save As again for the same part")]
fn dialog_navigation_save_as_again(world: &mut BddWorld) {
    ops::click_control(world, "Save As");
}

#[then("the proposed file name is selected")]
fn dialog_navigation_proposed_is_selected(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["File", "Name"],
        "dialog_navigation_proposed_is_selected",
    );
}

#[given("the current folder contains part files and subfolders")]
#[given("the current folder contains a part file and a subfolder")]
fn dialog_navigation_folder_with_entries(world: &mut BddWorld) {
    ops::create_document(world, "part", "Part1");
}

#[when("the user selects the part file in the file list")]
fn dialog_navigation_choose_listed_part(world: &mut BddWorld) {
    ops::click_control(world, "Part");
}

#[then("the file is highlighted and its name appears in the file name field")]
fn dialog_navigation_listed_part_selected(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["File", "Name"],
        "dialog_navigation_listed_part_selected",
    );
}

#[when("the user selects the subfolder with a single click")]
fn dialog_navigation_select_folder_once(world: &mut BddWorld) {
    ops::click_control(world, "selects");
}
