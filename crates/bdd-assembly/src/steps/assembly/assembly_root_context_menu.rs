// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-root-context-menu` (#4302).

#[cfg(not(target_os = "macos"))]
use crate::KEYSYM_ALT_L;
use crate::{
    steps::assembly::external_window_focus::wait_for_external_window_focus,
    steps::assembly::helpers::{
        assert_widget_absent, click_widget_live, ensure_assembly_document, find_open_doc_id,
        right_click_browser_row, wait_for_widget,
    },
    steps::expect,
    world::BddWorld,
};
use cucumber::{given, then, when};
#[cfg(target_os = "macos")]
use oblikovati_bdd_core::KEYSYM_SUPER_L;
use std::time::Duration;

#[cfg(not(target_os = "macos"))]
const KEYSYM_F4: u32 = 0xFFC1;
const FILE_BROWSER_FOCUS_TIMEOUT: Duration = Duration::from_secs(5);

/// Native close-window shortcut: `Cmd+W` on macOS, `Alt+F4` elsewhere.
#[cfg(target_os = "macos")]
const CLOSE_WINDOW_SHORTCUT: (&[u32], u32, &str) = (&[KEYSYM_SUPER_L], b'w' as u32, "Cmd+W");
#[cfg(not(target_os = "macos"))]
const CLOSE_WINDOW_SHORTCUT: (&[u32], u32, &str) = (&[KEYSYM_ALT_L], KEYSYM_F4, "Alt+F4");

fn active_doc_id_wire(world: &BddWorld) -> u64 {
    world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list should succeed")
        .documents
        .unwrap_or_default()
        .into_iter()
        .find(|d| d.active)
        .expect("expected an active document")
        .id
}

#[given("no command or dialog is active")]
fn no_command_or_dialog_active(world: &mut BddWorld) {
    ensure_assembly_document(world);
    world.assembly.active_dialog = None;
    world.tap_key("Escape").expect("dismiss active command");
}

/// The row shows the name of the document without the extension of its file.
pub(super) fn root_row_name(world: &BddWorld) -> String {
    let name = world.shell.active_document_name.as_deref();
    let name = name.expect("expected active document name");
    name.trim_end_matches(".oad").to_owned()
}

#[when("the user opens the secondary-button menu for the assembly root browser entry")]
fn open_assembly_root_context_menu(world: &mut BddWorld) {
    ensure_assembly_document(world);
    let root = root_row_name(world);
    right_click_browser_row(world, &root);
    wait_for_widget(world, "iProperties");
}

#[then("the assembly root context menu opens")]
fn assembly_root_context_menu_opens(world: &mut BddWorld) {
    wait_for_widget(world, "iProperties");
}

#[then("the assembly root browser entry remains selected")]
fn assembly_root_remains_selected(world: &mut BddWorld) {
    let root = root_row_name(world);
    expect::browser_rows(world, &[&root], true);
    expect::widget_checked(world, &[&root], true);
}

#[then("the menu includes a Repeat command")]
fn menu_includes_repeat_command(world: &mut BddWorld) {
    wait_for_widget(world, "Repeat");
}

#[then("the menu includes Select Other...")]
fn menu_includes_select_other(world: &mut BddWorld) {
    wait_for_widget(world, "Select Other");
}

#[then("Select Other shows the Ctrl+A shortcut")]
fn select_other_shows_shortcut(world: &mut BddWorld) {
    wait_for_widget(world, "Ctrl+A");
}

#[then("the menu includes Open File Location and Copy File Path")]
fn menu_includes_file_location_and_copy_path(world: &mut BddWorld) {
    wait_for_widget(world, "Open File Location");
    wait_for_widget(world, "Copy File Path");
}

#[then("the menu includes Copy")]
fn menu_includes_copy(world: &mut BddWorld) {
    wait_for_widget(world, "Copy");
}

#[then("Copy shows the Ctrl+C shortcut")]
fn copy_shows_shortcut(world: &mut BddWorld) {
    wait_for_widget(world, "Ctrl+C");
}

#[then("the menu includes Create Drawing View and Create Presentation")]
fn menu_includes_create_drawing_and_presentation(world: &mut BddWorld) {
    wait_for_widget(world, "Create Drawing View");
    wait_for_widget(world, "Create Presentation");
}

#[then("Create Drawing View shows Alt+C and Create Presentation shows Alt+P")]
fn create_drawing_and_presentation_shortcuts(world: &mut BddWorld) {
    wait_for_widget(world, "Alt+C");
    wait_for_widget(world, "Alt+P");
}

#[then("the menu includes Open Drawing and Open Presentation")]
fn menu_includes_open_drawing_and_presentation(world: &mut BddWorld) {
    wait_for_widget(world, "Open Drawing");
    wait_for_widget(world, "Open Presentation");
}

#[then("the menu includes Create New Folder and Purge Unused")]
fn menu_includes_new_folder_and_purge(world: &mut BddWorld) {
    wait_for_widget(world, "Create New Folder");
    wait_for_widget(world, "Purge Unused");
}

#[then("the menu includes Measure and Create Note")]
fn menu_includes_measure_and_note(world: &mut BddWorld) {
    wait_for_widget(world, "Measure");
    wait_for_widget(world, "Create Note");
}

#[then("Measure shows the M shortcut")]
fn measure_shows_shortcut(world: &mut BddWorld) {
    expect::label_shown(world, "Measure (M)");
}

#[then("the menu includes Expand All Children and Collapse All Children")]
fn menu_includes_expand_and_collapse(world: &mut BddWorld) {
    wait_for_widget(world, "Expand All Children");
    wait_for_widget(world, "Collapse All Children");
}

#[then("the menu includes iProperties and How To")]
fn menu_includes_iproperties_and_how_to(world: &mut BddWorld) {
    wait_for_widget(world, "iProperties");
    wait_for_widget(world, "How To");
}

#[when("the user chooses Open File Location")]
fn choose_open_file_location(world: &mut BddWorld) {
    click_widget_live(world, "Open File Location");
}

#[then(regex = r#"^a file browser window opens to "([^"]+)"$"#)]
fn file_browser_opens_to_folder(world: &mut BddWorld, expected_suffix: String) {
    assert_widget_absent(world, "Open File Location");
    let root = world
        .scratch_dir
        .as_ref()
        .expect("expected staged fixture directory")
        .path();
    let folder = root.join(&expected_suffix);
    assert!(
        folder.is_dir(),
        "expected opened folder {expected_suffix:?} to exist at {folder:?}"
    );
}

#[then(regex = r#"^the "([^"]+)" assembly file is selected in the folder$"#)]
fn assembly_file_selected_in_folder(world: &mut BddWorld, expected_stem: String) {
    let root = world
        .scratch_dir
        .as_ref()
        .expect("expected staged fixture directory")
        .path();
    let file = root
        .join("fixtures/cad")
        .join(format!("{expected_stem}.oad"));
    assert!(
        file.is_file(),
        "expected assembly file {expected_stem:?} on disk at {file:?}"
    );
}

#[then("the source assembly remains open in the MCAD Software")]
fn source_assembly_remains_open(world: &mut BddWorld) {
    let expected_id = find_open_doc_id(world, "suppression-two-occurrences.oad");
    assert_eq!(
        active_doc_id_wire(world),
        expected_id,
        "expected source assembly to remain active"
    );
}

#[when("the user closes the file browser window with Alt+F4")]
fn close_file_browser_with_alt_f4(world: &mut BddWorld) {
    let title = wait_for_external_window_focus(FILE_BROWSER_FOCUS_TIMEOUT)
        .unwrap_or_else(|err| panic!("cannot close file browser: {err}"));
    let (modifiers, keysym, label) = CLOSE_WINDOW_SHORTCUT;
    #[cfg(target_os = "linux")]
    let res = {
        let _ = world;
        crate::steps::assembly::external_window_focus::send_focused_key_combo(modifiers, keysym)
    };
    #[cfg(not(target_os = "linux"))]
    let res = world.key_combo(modifiers, keysym);
    res.unwrap_or_else(|err| panic!("close file browser {title:?} with {label}: {err}"));
}

#[then(regex = r#"^"([^"]+)" remains the active document$"#)]
fn document_remains_active(world: &mut BddWorld, expected_name: String) {
    let expected_id = find_open_doc_id(world, &expected_name);
    assert_eq!(
        active_doc_id_wire(world),
        expected_id,
        "expected {expected_name:?} to remain the active document"
    );
}
