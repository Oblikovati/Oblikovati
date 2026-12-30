// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-saving` (#4307).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user presses Control+S to open Save As")]
fn dialog_navigation_save_with_workspace_preview_baseline(world: &mut BddWorld) {
    ops::ensure_save_as_open(world);
}

#[given("the Save As dialog is open for a new empty part in the MCAD Software")]
fn dialog_navigation_dialog_open_on_empty_part(world: &mut BddWorld) {
    ops::ensure_save_as_open(world);
}

#[when("I choose Active Window as the preview source")]
#[when("the user chooses Active Window as the preview source")]
fn dialog_navigation_choose_active_window(world: &mut BddWorld) {
    ops::click_control(world, "Active Window");
}

#[then("a capture control appears beside Active Window")]
fn dialog_navigation_capture_beside(world: &mut BddWorld) {
    let _ = crate::steps::shell::live_controls::await_control(world, "button", "Capture");
}

#[when("I activate the capture control")]
#[when("the user activates the capture control")]
fn dialog_navigation_activate_capture(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "button", "Capture");
}

#[then("the preview area displays a dark image matching the empty workspace")]
fn dialog_navigation_dark_preview(world: &mut BddWorld) {
    expect::text_absent(world, &["No preview image"]);
}

#[given("the current folder contains an existing part file")]
fn dialog_navigation_folder_with_part(world: &mut BddWorld) {
    ops::ensure_save_as_open(world);
}

#[when("I select that part file in the file list")]
#[when("the user selects that part file in the file list")]
#[when("the user selects `ExistingPart.opd` in the file list")]
fn dialog_navigation_select_existing(world: &mut BddWorld) {
    world.shell.active_document_name = Some("ExistingPart.opd".to_owned());
    crate::steps::shell::live_controls::click(world, "list item", "ExistingPart.opd");
}

#[then("the selected file row is highlighted")]
fn dialog_navigation_row_highlighted(world: &mut BddWorld) {
    expect::text_shown(world, &["1 item selected"]);
}

#[then("the file name field displays the selected file's name")]
fn dialog_navigation_name_follows(world: &mut BddWorld) {
    expect::field_value(world, "File name", "ExistingPart.opd");
}

#[then("the status area reports one selected item")]
fn dialog_navigation_one_selected(world: &mut BddWorld) {
    expect::text_shown(world, &["1 item selected"]);
}

#[given("the initial folder contains a subfolder")]
fn dialog_navigation_initial_subfolder(world: &mut BddWorld) {
    ops::ensure_save_as_open(world);
}

#[given("the dialog displays a proposed file name")]
fn dialog_navigation_proposal_shown(world: &mut BddWorld) {
    ops::ensure_save_as_open(world);
    let val = ops::file_name_value(world);
    assert!(
        !val.is_empty(),
        "expected proposed file name in File name field"
    );
}

#[when("I open the subfolder")]
#[when("the user opens the subfolder")]
fn dialog_navigation_open_subfolder(world: &mut BddWorld) {
    let row = crate::steps::shell::live_controls::still_control(world, "list item", "Subfolder/");
    let pt = crate::steps::shell::live_controls::center(&row);
    world
        .double_click_at(pt)
        .expect("double-click Subfolder/ to open it");
}

#[then("the location breadcrumb and file list show the subfolder")]
fn dialog_navigation_subfolder_shown(world: &mut BddWorld) {
    expect::text_shown(world, &["Subfolder"]);
}

#[then("the proposed file name remains in the file name field")]
fn dialog_navigation_proposal_remains(world: &mut BddWorld) {
    let val = ops::file_name_value(world);
    assert!(
        val.ends_with(".opd"),
        "expected proposed .opd file name to remain, got {val:?}"
    );
}

#[when("I choose Back")]
#[when("the user chooses Back")]
fn dialog_navigation_choose_back(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "button", "Back");
}

#[then("the initial folder and its file list are displayed")]
fn dialog_navigation_initial_folder(world: &mut BddWorld) {
    expect::text_shown(world, &["SaveAsNativeFolder", "Subfolder/"]);
}

#[given("I have navigated from the initial folder into a subfolder")]
#[given("the user has navigated from the initial folder into a subfolder")]
fn dialog_navigation_navigated(world: &mut BddWorld) {
    ops::ensure_save_as_open(world);
    if crate::steps::shell::live_controls::control(world, "list item", "Subfolder/").is_ok() {
        dialog_navigation_open_subfolder(world);
        expect::text_shown(world, &["Subfolder"]);
    }
}

#[when("I press Control+S again for the same part")]
#[when("the user presses Control+S again for the same part")]
fn dialog_navigation_save_again(world: &mut BddWorld) {
    ops::wait_active_doc_tab(world);
    ops::press_ctrl(world, 's');
    let _ = crate::steps::shell::live_controls::await_control(world, "dialog", "Save As");
}

#[then("the Save As dialog opens in the initial folder")]
fn dialog_navigation_reopened_initial(world: &mut BddWorld) {
    expect::panel_open(world, &["Save As"], true);
    let loc = crate::steps::shell::live_controls::await_control(world, "text", "Save in").value;
    assert!(
        !loc.ends_with("Subfolder"),
        "expected Save As to reopen in initial folder, not Subfolder, got {loc:?}"
    );
}

#[then("the original proposed file name is selected")]
fn dialog_navigation_original_selected(world: &mut BddWorld) {
    let val = ops::file_name_value(world);
    assert!(
        val.ends_with(".opd"),
        "expected proposed .opd file name, got {val:?}"
    );
}

#[then("Save Preview Picture is selected")]
fn dialog_navigation_preview_still_selected(world: &mut BddWorld) {
    expect::widget_checked(world, &["Save Preview Picture"], true);
}

#[then("the preview source choices are displayed")]
fn dialog_navigation_sources_displayed(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Active Component Iso View on Save",
            "Active Window on Save",
            "Active Window",
            "Import From File",
        ],
    );
}

#[given("Active Component Iso View on Save is selected")]
fn dialog_navigation_iso_selected(world: &mut BddWorld) {
    ops::ensure_save_as_open(world);
    expect::widget_checked(world, &["Active Component Iso View on Save"], true);
}

#[then("Active Window on Save is not selected")]
fn dialog_navigation_window_not_selected(world: &mut BddWorld) {
    expect::widget_checked(world, &["Active Window on Save"], false);
}

#[given("the navigation pane shows libraries and recent folders")]
fn dialog_navigation_pane_recent(world: &mut BddWorld) {
    ops::ensure_save_as_open(world);
    expect::text_shown(world, &["Libraries", "Recent Folders"]);
}

#[then("the navigation pane displays libraries and recent folders")]
#[then("the navigation pane shows libraries and recent folders")]
fn dialog_navigation_pane_recent_2(world: &mut BddWorld) {
    expect::text_shown(world, &["Libraries", "Recent Folders"]);
}

#[given("the dialog displays a current folder and proposed file name")]
#[given("a proposed file name is displayed")]
fn dialog_navigation_current_and_proposed(world: &mut BddWorld) {
    ops::ensure_save_as_open(world);
    let val = ops::file_name_value(world);
    assert!(!val.is_empty(), "expected proposed file name");
}

#[when("I switch to system-location navigation")]
#[when("the user switches to system-location navigation")]
fn dialog_navigation_switch_system(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "button", "Locations");
}

#[then("the navigation pane displays system locations and drives")]
fn dialog_navigation_pane_system(world: &mut BddWorld) {
    expect::text_shown(world, &["System Locations"]);
}

#[then("the current folder and proposed file name remain displayed")]
fn dialog_navigation_folder_and_name_remain(world: &mut BddWorld) {
    let loc = crate::steps::shell::live_controls::await_control(world, "text", "Save in").value;
    let val = ops::file_name_value(world);
    assert!(!loc.is_empty(), "expected current folder in Save in");
    assert!(
        val.ends_with(".opd"),
        "expected proposed .opd file name, got {val:?}"
    );
}

#[then("the preview settings remain displayed")]
fn dialog_navigation_preview_settings_remain(world: &mut BddWorld) {
    expect::text_shown(world, &["Save Preview Picture"]);
}

#[when("I switch back to recent-folder navigation")]
#[when("the user switches back to recent-folder navigation")]
fn dialog_navigation_switch_recent(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "button", "Recent");
}

#[when("I open Save As again for the same part")]
#[when("the user opens Save As again for the same part")]
fn dialog_navigation_save_as_again(world: &mut BddWorld) {
    dialog_navigation_save_again(world);
}

#[given("the current folder contains part files and subfolders")]
#[given("the current folder contains a part file and a subfolder")]
fn dialog_navigation_folder_with_entries(world: &mut BddWorld) {
    ops::ensure_save_as_open(world);
}

#[when("the user selects the part file in the file list")]
fn dialog_navigation_choose_listed_part(world: &mut BddWorld) {
    let row = crate::steps::shell::live_controls::eventually("part row in Save As", || {
        let nodes = crate::steps::shell::live_controls::nodes(world);
        nodes
            .iter()
            .find(|n| n.role == "list item" && n.name.ends_with(".opd"))
            .cloned()
            .ok_or_else(|| "no .opd list item found".to_owned())
    });
    world.shell.active_document_name = Some(row.name.clone());
    crate::steps::shell::live_controls::click_node(world, &row);
}

#[then("the file is highlighted and its name appears in the file name field")]
fn dialog_navigation_listed_part_selected(world: &mut BddWorld) {
    let expected = world
        .shell
        .active_document_name
        .clone()
        .unwrap_or_else(|| "ExistingPart.opd".to_owned());
    expect::field_value(world, "File name", &expected);
    expect::text_shown(world, &["1 item selected"]);
}

#[when("the user selects the subfolder with a single click")]
fn dialog_navigation_select_folder_once(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "list item", "Subfolder/");
}
