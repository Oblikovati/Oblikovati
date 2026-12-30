// SPDX-License-Identifier: GPL-2.0-only
//! Steps that close a part with unsaved work and answer its prompts (#4308).

use super::{ops, tab_driver as tabs, tab_sketch_steps as sketches};
use crate::{
    steps::shell::{live_shell::open_document_wire, shared},
    world::BddWorld,
};
use cucumber::{given, then, when};
use tabs::OpenTab;

const EXIT_PROMPT: &str = "Exit environment";
const SAVE_PROMPT: &str = "Save changes";
const SAVE_AS: &str = "Save As";
/// The list in each prompt shows how often the prompt comes.
const ALWAYS: &str = "Always show this message";
const OUTPUT_FOLDER: &str = "saved-parts";

/// The document that the scenario opened or created last.
fn newest(world: &BddWorld) -> OpenTab {
    tabs::opened(world, world.shell.open_documents.len() - 1)
}

/// Remember the document that the window made active by itself.
fn record_new_document(world: &mut BddWorld, known: &[u64]) {
    let found = tabs::eventually("new document", || {
        let rows = ops::list_documents(world);
        let new = rows
            .iter()
            .find(|row| row.active && !known.contains(&row.id));
        let new = new.cloned();
        new.ok_or_else(|| format!("expected a new active document, got {rows:?}"))
    });
    shared::record_active_doc(world, &found);
}

fn open_ids(world: &BddWorld) -> Vec<u64> {
    let rows = ops::list_documents(world);
    rows.into_iter().map(|row| row.id).collect()
}

#[when("the user creates a new empty part from a standard metric template")]
#[when("I create a new empty part from a standard metric template")]
fn create_from_template(world: &mut BddWorld) {
    let known = open_ids(world);
    tabs::click(world, "button", "New");
    tabs::click(world, "list item", "Standard metric part");
    tabs::click(world, "button", "Create");
    record_new_document(world, &known);
}

#[then("the new part becomes active and has its own document tab")]
fn new_part_is_active(world: &mut BddWorld) {
    let part = newest(world);
    tabs::assert_active(world, &part);
}

#[given("the user creates a new unsaved metric part and starts a sketch on its XY plane")]
fn new_part_with_open_sketch(world: &mut BddWorld) {
    let number = world.shell.open_documents.len() + 1;
    shared::create_document(world, "part", &format!("Fresh{number}"));
    sketches::start_xy_sketch(world);
    sketches::assert_sketch_environment(world);
}

#[given(
    "the user creates a new unsaved metric part, starts a sketch on its XY plane and finishes the sketch"
)]
fn new_part_with_finished_sketch(world: &mut BddWorld) {
    new_part_with_open_sketch(world);
    tabs::click(world, "button", "Finish Sketch");
    sketches::assert_modeling_environment(world);
}

#[when("the user clicks the close button on the part's document tab")]
#[when("I click the close button on the part's document tab")]
#[when("the user clicks the close button on the new part's document tab")]
#[when("I click the close button on the new part's document tab")]
#[when("the user clicks the close button on the new part's tab without editing it")]
#[when("I click the close button on the new part's tab without editing it")]
fn close_newest(world: &mut BddWorld) {
    let part = newest(world);
    tabs::click_close_mark(world, &part);
}

fn assert_gone(world: &mut BddWorld) {
    let (name, id) = world.shell.open_documents.last().cloned().expect("a part");
    tabs::eventually("closed document", || match tabs::live_tab(world, id) {
        Some(tab) => Err(format!("expected {tab:?} to be closed")),
        None => Ok(()),
    });
    tabs::await_absent(world, "tab", &name);
}

#[then("the new part's tab disappears without a save prompt")]
fn new_tab_is_gone_unasked(world: &mut BddWorld) {
    assert_gone(world);
    tabs::await_absent(world, "dialog", SAVE_PROMPT);
}

#[then("the new part's tab disappears")]
fn new_tab_is_gone(world: &mut BddWorld) {
    assert_gone(world);
}

#[then("the previously active part is displayed")]
#[then("the previously active part is displayed again")]
fn previous_part_is_shown(world: &mut BddWorld) {
    // PartOne was made active before the new part came, whatever the opening order was.
    let first = tabs::opened(world, 0);
    tabs::assert_active(world, &first);
}

#[given("the environment-exit message is enabled")]
fn exit_prompt_is_enabled(world: &mut BddWorld) {
    assert_prompt_not_suppressed(world);
}

#[given("save-change prompts are configured to always show")]
fn save_prompt_is_enabled(world: &mut BddWorld) {
    assert_prompt_not_suppressed(world);
}

/// A suppressed prompt stays in the options file of the profile.
fn assert_prompt_not_suppressed(world: &BddWorld) {
    let folder = world.app().expect("a live application").config_dir();
    let options = folder.map(|folder| folder.join("options.yaml"));
    let text = options.and_then(|path| std::fs::read_to_string(path).ok());
    let text = text.unwrap_or_default();
    assert!(
        !text.contains("suppress"),
        "expected no suppressed prompt, got {text:?}"
    );
}

#[then("a dialog asks whether to exit the sketch environment and continue")]
fn exit_prompt_is_shown(world: &mut BddWorld) {
    let _ = tabs::await_control(world, "dialog", EXIT_PROMPT);
    let question = "Exit the sketch environment and continue?";
    let _ = tabs::await_control(world, "label", question);
    let _ = tabs::await_control(world, "combo box", ALWAYS);
}

#[when("the user chooses OK to exit the sketch environment and continue")]
#[when("I choose OK to exit the sketch environment and continue")]
fn accept_exit(world: &mut BddWorld) {
    let _ = tabs::await_control(world, "dialog", EXIT_PROMPT);
    tabs::click(world, "button", "OK");
}

#[then("a save-changes prompt identifies the part")]
fn save_prompt_names_the_part(world: &mut BddWorld) {
    let part = newest(world);
    let _ = tabs::await_control(world, "dialog", SAVE_PROMPT);
    let question = format!("Save changes to {} before closing?", part.name);
    let _ = tabs::await_control(world, "label", &question);
    let _ = tabs::await_control(world, "combo box", ALWAYS);
}

#[then("the prompt offers Yes, No and Cancel")]
#[then("the prompt offers Yes, No and cancels")]
fn save_prompt_has_its_buttons(world: &mut BddWorld) {
    for answer in ["Yes", "No", "Cancel"] {
        let _ = tabs::await_control(world, "button", answer);
    }
}

#[when("the user chooses Cancel at the save-changes prompt")]
#[when("I choose Cancel at the save-changes prompt")]
fn cancel_save_prompt(world: &mut BddWorld) {
    let _ = tabs::await_control(world, "dialog", SAVE_PROMPT);
    tabs::click(world, "button", "Cancel");
    tabs::await_absent(world, "dialog", SAVE_PROMPT);
}

#[when("the user chooses Yes to save changes")]
#[when("I choose Yes to save changes")]
#[when("the user chooses Yes in the save-changes prompt")]
#[when("I choose Yes in the save-changes prompt")]
fn accept_save(world: &mut BddWorld) {
    let _ = tabs::await_control(world, "dialog", SAVE_PROMPT);
    tabs::click(world, "button", "Yes");
}

#[then("a Save As dialog opens with a suggested file name")]
fn save_as_suggests_a_name(world: &mut BddWorld) {
    let _ = tabs::await_control(world, "dialog", SAVE_AS);
    let _ = tabs::await_control(world, "text", "File name");
    // Save is available only while the name field has a name.
    let save = tabs::await_control(world, "button", "Save");
    assert!(save.enabled, "expected a suggested name, got {save:?}");
}

#[when("the user cancels the Save As dialog")]
#[when("I cancel the Save As dialog")]
fn cancel_save_as(world: &mut BddWorld) {
    let _ = tabs::await_control(world, "dialog", SAVE_AS);
    tabs::click(world, "button", "Cancel");
    tabs::await_absent(world, "dialog", SAVE_AS);
}

#[then("the part remains open")]
fn part_stays_open(world: &mut BddWorld) {
    let part = tabs::opened_kind(world, "part");
    tabs::assert_open(world, &part);
}

#[then("the part remains open and active")]
fn part_stays_open_and_active(world: &mut BddWorld) {
    let part = tabs::opened_kind(world, "part");
    tabs::assert_active(world, &part);
}

fn output_folder(world: &mut BddWorld) -> std::path::PathBuf {
    let scratch = world.ensure_scratch_dir().expect("scenario folder");
    scratch.join(OUTPUT_FOLDER)
}

#[given("an empty disposable output folder is available")]
fn output_folder_is_empty(world: &mut BddWorld) {
    let folder = output_folder(world);
    std::fs::create_dir_all(&folder).expect("create the output folder");
    let rows = std::fs::read_dir(&folder).expect("read the output folder");
    assert_eq!(rows.count(), 0, "expected an empty folder {folder:?}");
}

#[when("the user navigates to the disposable output folder in Save As")]
fn go_to_output_folder(world: &mut BddWorld) {
    let folder = output_folder(world);
    let _ = tabs::await_control(world, "dialog", SAVE_AS);
    tabs::click(world, "text", "Save in");
    ops::press_live_combo(world, "Control", "a");
    world
        .type_text(&folder.to_string_lossy())
        .expect("type the folder");
    ops::tap_key(world, "Return");
}

#[when("the user accepts the suggested file name in the Save As dialog")]
#[when("I accept the suggested file name in the Save As dialog")]
fn accept_suggested_name(world: &mut BddWorld) {
    tabs::click(world, "button", "Save");
    tabs::await_absent(world, "dialog", SAVE_AS);
}

fn saved_part(world: &mut BddWorld) -> std::path::PathBuf {
    let folder = output_folder(world);
    tabs::eventually("saved part", || {
        let rows = std::fs::read_dir(&folder).map_err(|cause| cause.to_string())?;
        let files: Vec<_> = rows.flatten().map(|row| row.path()).collect();
        let part = files
            .iter()
            .find(|file| file.extension().is_some_and(|end| end == "opd"));
        part.cloned()
            .ok_or_else(|| format!("expected a .opd file in {folder:?}, got {files:?}"))
    })
}

#[then("the part file exists at the selected location")]
fn part_file_exists(world: &mut BddWorld) {
    let file = saved_part(world);
    let size = std::fs::metadata(&file).expect("read the saved part").len();
    assert!(size > 0, "expected content in {file:?}");
    let (name, _) = world.shell.open_documents.last().cloned().expect("a part");
    let stem = file
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned());
    assert_eq!(stem, Some(name), "the suggested name of the part");
}

#[when("the user reopens the saved part file")]
#[when("I reopen the saved part file")]
fn reopen_saved_part(world: &mut BddWorld) {
    let file = saved_part(world);
    open_document_wire(world, &file);
    let known = ops::list_documents(world);
    let active = known.iter().find(|row| row.active).cloned();
    shared::record_active_doc(world, &active.expect("the reopened part is active"));
}
