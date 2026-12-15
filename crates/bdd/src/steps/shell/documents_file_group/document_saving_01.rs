// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-saving` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user presses Control+S to open Save As")]
fn dialog_navigation_save_with_workspace_preview_baseline(world: &mut BddWorld) {
    step_op(
        world,
        "document_saving",
        "dialog_navigation.save_with_workspace_preview_baseline.1",
    );
}

#[given("the Save As dialog is open for a new empty part in the MCAD Software")]
fn dialog_navigation_dialog_open_on_empty_part(world: &mut BddWorld) {
    step_op(
        world,
        "document_saving",
        "dialog_navigation.dialog_open_on_empty_part.2",
    );
}

#[when("I choose Active Window as the preview source")]
#[when("the user chooses Active Window as the preview source")]
fn dialog_navigation_choose_active_window(world: &mut BddWorld) {
    step_op(
        world,
        "document_saving",
        "dialog_navigation.choose_active_window.3",
    );
}

#[then("a capture control appears beside Active Window")]
fn dialog_navigation_capture_beside(world: &mut BddWorld) {
    step_check(
        world,
        "document_saving",
        "dialog_navigation.capture_beside.4",
    );
}

#[when("I activate the capture control")]
#[when("the user activates the capture control")]
fn dialog_navigation_activate_capture(world: &mut BddWorld) {
    step_op(
        world,
        "document_saving",
        "dialog_navigation.activate_capture.5",
    );
}

#[then("the preview area displays a dark image matching the empty workspace")]
fn dialog_navigation_dark_preview(world: &mut BddWorld) {
    step_check(world, "document_saving", "dialog_navigation.dark_preview.6");
}

#[given("the current folder contains an existing part file")]
fn dialog_navigation_folder_with_part(world: &mut BddWorld) {
    step_op(
        world,
        "document_saving",
        "dialog_navigation.folder_with_part.7",
    );
}

#[when("I select that part file in the file list")]
#[when("the user selects that part file in the file list")]
#[when("the user selects `ExistingPart.opd` in the file list")]
fn dialog_navigation_select_existing(world: &mut BddWorld) {
    step_op(
        world,
        "document_saving",
        "dialog_navigation.select_existing.8",
    );
}

#[then("the selected file row is highlighted")]
fn dialog_navigation_row_highlighted(world: &mut BddWorld) {
    step_check(
        world,
        "document_saving",
        "dialog_navigation.row_highlighted.9",
    );
}

#[then("the file name field displays the selected file's name")]
fn dialog_navigation_name_follows(world: &mut BddWorld) {
    step_check(
        world,
        "document_saving",
        "dialog_navigation.name_follows.10",
    );
}

#[then("the status area reports one selected item")]
fn dialog_navigation_one_selected(world: &mut BddWorld) {
    step_check(
        world,
        "document_saving",
        "dialog_navigation.one_selected.11",
    );
}

#[given("the initial folder contains a subfolder")]
fn dialog_navigation_initial_subfolder(world: &mut BddWorld) {
    step_op(
        world,
        "document_saving",
        "dialog_navigation.initial_subfolder.12",
    );
}

#[given("the dialog displays a proposed file name")]
fn dialog_navigation_proposal_shown(world: &mut BddWorld) {
    step_op(
        world,
        "document_saving",
        "dialog_navigation.proposal_shown.13",
    );
}

#[when("I open the subfolder")]
#[when("the user opens the subfolder")]
fn dialog_navigation_open_subfolder(world: &mut BddWorld) {
    step_op(
        world,
        "document_saving",
        "dialog_navigation.open_subfolder.14",
    );
}

#[then("the location breadcrumb and file list show the subfolder")]
fn dialog_navigation_subfolder_shown(world: &mut BddWorld) {
    step_check(
        world,
        "document_saving",
        "dialog_navigation.subfolder_shown.15",
    );
}

#[then("the proposed file name remains in the file name field")]
fn dialog_navigation_proposal_remains(world: &mut BddWorld) {
    step_check(
        world,
        "document_saving",
        "dialog_navigation.proposal_remains.16",
    );
}

#[when("I choose Back")]
#[when("the user chooses Back")]
fn dialog_navigation_choose_back(world: &mut BddWorld) {
    step_op(world, "document_saving", "dialog_navigation.choose_back.17");
}

#[then("the initial folder and its file list are displayed")]
fn dialog_navigation_initial_folder(world: &mut BddWorld) {
    step_check(
        world,
        "document_saving",
        "dialog_navigation.initial_folder.18",
    );
}

#[given("I have navigated from the initial folder into a subfolder")]
#[given("the user has navigated from the initial folder into a subfolder")]
fn dialog_navigation_navigated(world: &mut BddWorld) {
    step_op(world, "document_saving", "dialog_navigation.navigated.19");
}

#[when("I press Control+S again for the same part")]
#[when("the user presses Control+S again for the same part")]
fn dialog_navigation_save_again(world: &mut BddWorld) {
    step_op(world, "document_saving", "dialog_navigation.save_again.20");
}

#[then("the Save As dialog opens in the initial folder")]
fn dialog_navigation_reopened_initial(world: &mut BddWorld) {
    step_check(
        world,
        "document_saving",
        "dialog_navigation.reopened_initial.21",
    );
}

#[then("the original proposed file name is selected")]
fn dialog_navigation_original_selected(world: &mut BddWorld) {
    step_check(
        world,
        "document_saving",
        "dialog_navigation.original_selected.22",
    );
}

#[then("Save Preview Picture is selected")]
fn dialog_navigation_preview_still_selected(world: &mut BddWorld) {
    step_check(
        world,
        "document_saving",
        "dialog_navigation.preview_still_selected.23",
    );
}

#[then("the preview source choices are displayed")]
fn dialog_navigation_sources_displayed(world: &mut BddWorld) {
    step_check(
        world,
        "document_saving",
        "dialog_navigation.sources_displayed.24",
    );
}

#[given("Active Component Iso View on Save is selected")]
#[then("Active Component Iso View on Save is selected")]
fn dialog_navigation_iso_selected(world: &mut BddWorld) {
    step_op(
        world,
        "document_saving",
        "dialog_navigation.iso_selected.25",
    );
}

#[then("Active Window on Save is not selected")]
fn dialog_navigation_window_not_selected(world: &mut BddWorld) {
    step_check(
        world,
        "document_saving",
        "dialog_navigation.window_not_selected.26",
    );
}

#[given("the navigation pane shows libraries and recent folders")]
#[then("the navigation pane displays libraries and recent folders")]
#[then("the navigation pane shows libraries and recent folders")]
fn dialog_navigation_pane_recent(world: &mut BddWorld) {
    step_op(world, "document_saving", "dialog_navigation.pane_recent.27");
}

#[given("the dialog displays a current folder and proposed file name")]
#[given("a proposed file name is displayed")]
fn dialog_navigation_current_and_proposed(world: &mut BddWorld) {
    step_op(
        world,
        "document_saving",
        "dialog_navigation.current_and_proposed.28",
    );
}

#[when("I switch to system-location navigation")]
#[when("the user switches to system-location navigation")]
fn dialog_navigation_switch_system(world: &mut BddWorld) {
    step_op(
        world,
        "document_saving",
        "dialog_navigation.switch_system.29",
    );
}

#[then("the navigation pane displays system locations and drives")]
fn dialog_navigation_pane_system(world: &mut BddWorld) {
    step_check(world, "document_saving", "dialog_navigation.pane_system.30");
}

#[then("the current folder and proposed file name remain displayed")]
fn dialog_navigation_folder_and_name_remain(world: &mut BddWorld) {
    step_check(
        world,
        "document_saving",
        "dialog_navigation.folder_and_name_remain.31",
    );
}

#[then("the preview settings remain displayed")]
fn dialog_navigation_preview_settings_remain(world: &mut BddWorld) {
    step_check(
        world,
        "document_saving",
        "dialog_navigation.preview_settings_remain.32",
    );
}

#[when("I switch back to recent-folder navigation")]
#[when("the user switches back to recent-folder navigation")]
fn dialog_navigation_switch_recent(world: &mut BddWorld) {
    step_op(
        world,
        "document_saving",
        "dialog_navigation.switch_recent.33",
    );
}

#[when("I open Save As again for the same part")]
#[when("the user opens Save As again for the same part")]
fn dialog_navigation_save_as_again(world: &mut BddWorld) {
    step_op(
        world,
        "document_saving",
        "dialog_navigation.save_as_again.34",
    );
}

#[then("the proposed file name is selected")]
fn dialog_navigation_proposed_is_selected(world: &mut BddWorld) {
    step_check(
        world,
        "document_saving",
        "dialog_navigation.proposed_is_selected.35",
    );
}

#[given("the current folder contains part files and subfolders")]
#[given("the current folder contains a part file and a subfolder")]
fn dialog_navigation_folder_with_entries(world: &mut BddWorld) {
    step_op(
        world,
        "document_saving",
        "dialog_navigation.folder_with_entries.36",
    );
}

#[when("the user selects the part file in the file list")]
fn dialog_navigation_choose_listed_part(world: &mut BddWorld) {
    step_op(
        world,
        "document_saving",
        "dialog_navigation.choose_listed_part.37",
    );
}

#[then("the file is highlighted and its name appears in the file name field")]
fn dialog_navigation_listed_part_selected(world: &mut BddWorld) {
    step_check(
        world,
        "document_saving",
        "dialog_navigation.listed_part_selected.38",
    );
}

#[when("the user selects the subfolder with a single click")]
fn dialog_navigation_select_folder_once(world: &mut BddWorld) {
    step_op(
        world,
        "document_saving",
        "dialog_navigation.select_folder_once.39",
    );
}
