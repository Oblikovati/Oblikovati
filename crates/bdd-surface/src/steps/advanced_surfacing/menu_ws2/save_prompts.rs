// SPDX-License-Identifier: GPL-2.0-only
//! File New, Open and Save with the dialogs of the live window: the name of a new file, a file
//! that exists, and changes that are not saved (#4405).

use crate::{
    KEYSYM_CONTROL_L,
    steps::{advanced_surfacing::audit::collections::add_flat_patch, expect, shell::live_controls},
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::DocumentInfo;
use std::path::PathBuf;

const SAVE_CHANGES: &str = "Save changes";
const SAVE_AS: &str = "Save As";
/// Content of the file that a step makes before the application saves with the same name.
const OLD_CONTENT: &str = "the file before the save";

/// Send Ctrl and the letter `key` to the live window.
fn press_ctrl(world: &mut BddWorld, key: char) {
    world
        .key_combo(&[KEYSYM_CONTROL_L], key as u32)
        .unwrap_or_else(|e| panic!("press Ctrl+{key}: {e}"));
}

/// Path in the folder of the scenario, with the extension of a part document.
fn part_path(world: &mut BddWorld, name: &str) -> PathBuf {
    let folder = world.ensure_scratch_dir().expect("scenario scratch dir");
    folder.join(name).with_extension("opd")
}

/// Enter `path` in the open Save As dialog, and click Save.
fn save_with_name(world: &mut BddWorld, path: &std::path::Path) {
    expect::panel_open(world, &[SAVE_AS], true);
    let text = path.to_string_lossy();
    live_controls::click(world, "text", "File name");
    press_ctrl(world, 'a');
    world
        .type_text(&text)
        .unwrap_or_else(|e| panic!("type {text:?}: {e}"));
    live_controls::click(world, "button", "Save");
}

fn active_document(world: &BddWorld) -> DocumentInfo {
    let client = world.client().expect("wire client");
    let documents = client.documents().list().expect("documents.list");
    let documents = documents.documents.unwrap_or_default();
    let active = documents.iter().find(|d| d.active);
    let active = active.unwrap_or_else(|| panic!("expected an active document: {documents:?}"));
    active.clone()
}

/// Add a surface, thus the active document has a change that is not saved.
#[given("a new unsaved scene with geometry")]
#[given("the scene has unsaved changes")]
#[given("a scene with unsaved changes and one open stage")]
#[given("two stages where one is untitled")]
fn given_unsaved_geometry(world: &mut BddWorld) {
    add_flat_patch(world, "UnsavedPanel", [0.0, 10.0], [0.0, 10.0]);
    let document = active_document(world);
    assert!(document.dirty, "expected unsaved changes: {document:?}");
}

#[when("I save it")]
fn when_save_it(world: &mut BddWorld) {
    press_ctrl(world, 's');
}

#[then("a file browser asks for a name and the scene is written to the chosen file")]
fn then_file_browser_and_written(world: &mut BddWorld) {
    let path = part_path(world, "chosen");
    assert!(!path.exists(), "expected no {path:?} before the save");
    save_with_name(world, &path);
    expect::dialog_absent(world, SAVE_AS);
    live_controls::eventually("the chosen file", || {
        let document = active_document(world);
        let size = std::fs::metadata(&path).map_or(0, |file| file.len());
        let is_saved = size > 0 && !document.dirty;
        let message = || format!("{path:?} has {size} bytes, and the document is {document:?}");
        is_saved.then_some(()).ok_or_else(message)
    });
}

#[given(regex = r#"^"([^"]+)" exists$"#)]
fn given_file_exists(world: &mut BddWorld, name: String) {
    given_unsaved_geometry(world);
    let path = part_path(world, &name);
    std::fs::write(&path, OLD_CONTENT).unwrap_or_else(|e| panic!("write {path:?}: {e}"));
}

#[when(regex = r#"^I save as "([^"]+)"$"#)]
fn when_save_as_specific(world: &mut BddWorld, name: String) {
    let path = part_path(world, &name);
    press_ctrl(world, 's');
    save_with_name(world, &path);
    world.shell.staged_document_path = Some(path);
}

/// The dialog names the file, and the file does not change before the answer.
#[then("I am asked to confirm overwriting")]
fn then_asked_confirm_overwrite(world: &mut BddWorld) {
    expect::panel_open(world, &["Confirm Save As"], true);
    let path = world.shell.staged_document_path.clone();
    let path = path.expect("the path that the step before entered");
    let name = path.file_name().expect("a file name").to_string_lossy();
    expect::text_shown(world, &[&format!("{name} already exists"), "replace it"]);
    let content = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {path:?}: {e}"));
    assert_eq!(content, OLD_CONTENT, "expected the old file before a Yes");
}

#[then("I am asked to save changes before the file browser opens")]
fn then_asked_to_save_before_open(world: &mut BddWorld) {
    expect::panel_open(world, &[SAVE_CHANGES], true);
    expect::dialog_absent(world, "Open");
}

/// Save As asks for the name of a document that has no file.
#[then("I am asked to save the untitled stage first")]
fn then_asked_save_untitled_first(world: &mut BddWorld) {
    expect::panel_open(world, &[SAVE_AS], true);
    let name = active_document(world).name;
    expect::field_value(world, "File name", &format!("{name}.opd"));
}

#[when("I choose File New")]
fn when_choose_file_new(world: &mut BddWorld) {
    press_ctrl(world, 'n');
}

#[then("I am offered the choice to save, discard or cancel before the new scene starts")]
fn then_save_discard_cancel_prompt(world: &mut BddWorld) {
    expect::panel_open(world, &[SAVE_CHANGES], true);
    expect::widget_enabled(world, &["Yes", "No", "Cancel"], true);
    let document = active_document(world);
    assert!(document.dirty, "expected the changed scene: {document:?}");
}
