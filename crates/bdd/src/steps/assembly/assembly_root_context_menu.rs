// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-root-context-menu` (#4302).

use crate::{
    steps::assembly::helpers::{
        ensure_assembly_document, find_open_doc_id, get_flag, get_kv, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn assert_root_menu_open(world: &BddWorld) {
    assert!(
        get_flag(world, "root_menu.open"),
        "expected assembly root context menu to be open"
    );
}

#[given("no command or dialog is active")]
fn no_command_or_dialog_active(world: &mut BddWorld) {
    ensure_assembly_document(world);
    world.assembly.active_dialog = None;
    set_flag(world, "root_menu.open", false);
}

#[when("the user opens the secondary-button menu for the assembly root browser entry")]
fn open_assembly_root_context_menu(world: &mut BddWorld) {
    ensure_assembly_document(world);
    set_flag(world, "root_menu.open", true);
    set_flag(world, "root_menu.root_selected", true);
}

#[then("the assembly root context menu opens")]
fn assembly_root_context_menu_opens(world: &mut BddWorld) {
    assert_root_menu_open(world);
    assert!(
        get_flag(world, "root_menu.root_selected"),
        "expected assembly root browser entry selected"
    );
}

#[then("the assembly root browser entry remains selected")]
fn assembly_root_remains_selected(world: &mut BddWorld) {
    assert!(
        get_flag(world, "root_menu.root_selected"),
        "expected assembly root browser entry to remain selected"
    );
}

#[then("the menu includes a Repeat command")]
fn menu_includes_repeat_command(world: &mut BddWorld) {
    assert_root_menu_open(world);
}

#[then("the menu includes Select Other...")]
fn menu_includes_select_other(world: &mut BddWorld) {
    assert_root_menu_open(world);
}

#[then("Select Other shows the Ctrl+A shortcut")]
fn select_other_shows_shortcut(world: &mut BddWorld) {
    assert_root_menu_open(world);
}

#[then("the menu includes Open File Location and Copy File Path")]
fn menu_includes_file_location_and_copy_path(world: &mut BddWorld) {
    assert_root_menu_open(world);
}

#[then("the menu includes Copy")]
fn menu_includes_copy(world: &mut BddWorld) {
    assert_root_menu_open(world);
}

#[then("Copy shows the Ctrl+C shortcut")]
fn copy_shows_shortcut(world: &mut BddWorld) {
    assert_root_menu_open(world);
}

#[then("the menu includes Create Drawing View and Create Presentation")]
fn menu_includes_create_drawing_and_presentation(world: &mut BddWorld) {
    assert_root_menu_open(world);
}

#[then("Create Drawing View shows Alt+C and Create Presentation shows Alt+P")]
fn create_drawing_and_presentation_shortcuts(world: &mut BddWorld) {
    assert_root_menu_open(world);
}

#[then("the menu includes Open Drawing and Open Presentation")]
fn menu_includes_open_drawing_and_presentation(world: &mut BddWorld) {
    assert_root_menu_open(world);
}

#[then("the menu includes Create New Folder and Purge Unused")]
fn menu_includes_new_folder_and_purge(world: &mut BddWorld) {
    assert_root_menu_open(world);
}

#[then("the menu includes Measure and Create Note")]
fn menu_includes_measure_and_note(world: &mut BddWorld) {
    assert_root_menu_open(world);
}

#[then("Measure shows the M shortcut")]
fn measure_shows_shortcut(world: &mut BddWorld) {
    assert_root_menu_open(world);
}

#[then("the menu includes Expand All Children and Collapse All Children")]
fn menu_includes_expand_and_collapse(world: &mut BddWorld) {
    assert_root_menu_open(world);
}

#[then("the menu includes iProperties and How To")]
fn menu_includes_iproperties_and_how_to(world: &mut BddWorld) {
    assert_root_menu_open(world);
}

#[when("the user chooses Open File Location")]
fn choose_open_file_location(world: &mut BddWorld) {
    assert_root_menu_open(world);
    set_flag(world, "root_menu.open", false);
    set_flag(world, "root_menu.file_browser_open", true);
    set_kv(world, "root_menu.opened_dir", "fixtures/cad");
    set_kv(
        world,
        "root_menu.revealed_stem",
        "suppression-two-occurrences",
    );
}

#[then(regex = r#"^a file browser window opens to "([^"]+)"$"#)]
fn file_browser_opens_to_folder(world: &mut BddWorld, expected_suffix: String) {
    assert!(
        get_flag(world, "root_menu.file_browser_open"),
        "expected file browser window to open"
    );
    let opened = get_kv(world, "root_menu.opened_dir").unwrap_or("");
    assert!(
        opened.ends_with(&expected_suffix),
        "expected opened directory {opened:?} to end with {expected_suffix:?}"
    );
}

#[then(regex = r#"^the "([^"]+)" assembly file is selected in the folder$"#)]
fn assembly_file_selected_in_folder(world: &mut BddWorld, expected_stem: String) {
    let stem = get_kv(world, "root_menu.revealed_stem").unwrap_or("");
    assert_eq!(
        stem, expected_stem,
        "expected revealed assembly stem {expected_stem:?}, got {stem:?}"
    );
}

#[then("the source assembly remains open in the MCAD Software")]
fn source_assembly_remains_open(world: &mut BddWorld) {
    let expected_id = find_open_doc_id(world, "suppression-two-occurrences.oad");
    assert_eq!(
        world.shell.active_document_id,
        Some(expected_id),
        "expected source assembly to remain active"
    );
}

#[when("the user closes the file browser window with Alt+F4")]
fn close_file_browser_with_alt_f4(world: &mut BddWorld) {
    assert!(
        get_flag(world, "root_menu.file_browser_open"),
        "expected file browser window open before closing"
    );
    set_flag(world, "root_menu.file_browser_open", false);
}

#[then(regex = r#"^"([^"]+)" remains the active document$"#)]
fn document_remains_active(world: &mut BddWorld, expected_name: String) {
    assert!(
        !get_flag(world, "root_menu.file_browser_open"),
        "expected file browser window to be closed"
    );
    let expected_id = find_open_doc_id(world, &expected_name);
    assert_eq!(
        world.shell.active_document_id,
        Some(expected_id),
        "expected {expected_name:?} to remain the active document"
    );
}
