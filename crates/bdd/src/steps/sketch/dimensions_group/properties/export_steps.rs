// SPDX-License-Identifier: GPL-2.0-only
//! Steps of the values that leave the window: custom properties, parameter files, and saving.

use super::{
    super::{annotation, ops, round_tool},
    tables, window,
};
use crate::{
    steps::{expect, sketch::transforms_group::done_button},
    world::BddWorld,
};
use cucumber::{given, then, when};

use crate::{steps::shell::open_document_wire, wait::wait_for};
use oblikovati_api::wire::CloseDocumentArgs;
use std::{path::PathBuf, time::Duration};

const FILE_TIME: Duration = Duration::from_secs(5);
/// The question comes in the next frames, or not at all.
const QUESTION_TIME: Duration = Duration::from_secs(1);
const XML: &str = "Part1-params.xml";
/// The place in the scenario state for the first XML file.
const BASELINE: &str = "xml_baseline";
const LINE_LENGTH: &str = "67.082039";
const PARAMETERS: [&str; 2] = ["Manage", "Parameters"];

#[given(
    regex = r"^a copy of `fixtures/cad/dimension-edit/([a-z0-9-]+)\.opd` is saved as (Part[0-9]+\.opd) and opened$"
)]
fn open_saved_fixture(world: &mut BddWorld, fixture: String, target: String) {
    let path = format!("fixtures/cad/dimension-edit/{fixture}.opd");
    ops::open_fixture_saved_as(world, &path, &target);
}

fn is_changed(world: &BddWorld) -> bool {
    let client = world.client().expect("wire client");
    let listed = client.documents().list();
    let rows = listed.expect("documents.list").documents;
    let active = rows.into_iter().flatten().find(|row| row.active);
    active.expect("an active document").dirty
}

/// Save with Ctrl+S, and wait until the document has no change that is not in its file.
///
/// # Example
/// `save(world)`
pub(super) fn save(world: &mut BddWorld) {
    assert!(is_changed(world), "save: expected a changed document");
    ops::press_ctrl(world, 's');
    leave_sketch(world);
    let saved = wait_for(FILE_TIME, || (!is_changed(world)).then_some(()));
    assert!(
        saved.is_some(),
        "Ctrl+S: expected a document without changes"
    );
}

/// The application saves no document with an open sketch, and asks to leave the sketch first.
fn leave_sketch(world: &mut BddWorld) {
    let asked = wait_for(QUESTION_TIME, || world.find_widget("Exit environment").ok());
    if asked.is_some() {
        ops::click_ui(world, "OK");
    }
}

/// Close the document. The application refuses this for a document with changes.
///
/// # Example
/// `close(world)`
pub(super) fn close(world: &mut BddWorld) {
    let id = world.shell.active_document_id.expect("an open document");
    let request = CloseDocumentArgs { id, force: false };
    let client = world.client().expect("wire client");
    let closed = client.documents().close(&request);
    closed.expect("close the saved document");
}

/// The files with the ending `ending` in the folders of the scenario.
fn files(world: &BddWorld, ending: &str) -> Vec<PathBuf> {
    let root = world.scratch_dir.as_ref().expect("a scenario folder");
    let mut folders = vec![root.path().to_path_buf()];
    let mut found = Vec::new();
    while let Some(folder) = folders.pop() {
        let entries = std::fs::read_dir(&folder).expect("read the scenario folder");
        for path in entries.flatten().map(|entry| entry.path()) {
            let is_wanted = path.to_string_lossy().ends_with(ending);
            let list = if path.is_dir() {
                &mut folders
            } else {
                &mut found
            };
            if path.is_dir() || is_wanted {
                list.push(path);
            }
        }
    }
    found
}

/// Open the file that [`save`] wrote and edit its first sketch.
///
/// # Example
/// `open_saved(world)`
pub(super) fn open_saved(world: &mut BddWorld) {
    // The folder also has the fixtures of the scenario; the save is the last change in it.
    let time = |path: &PathBuf| path.metadata().and_then(|data| data.modified()).ok();
    let saved = files(world, ".opd").into_iter().max_by_key(time);
    let saved = saved.expect("a saved document in the scenario folder");
    open_document_wire(world, &saved);
    world.sketch.active_sketch_index = None;
    ops::ensure_active_sketch(world);
}

fn open_custom(world: &mut BddWorld) {
    expect::text_shown(world, &["File"]);
    ops::click_ui(world, "File");
    annotation::choose_row(world, "Document Properties");
    expect::text_shown(world, &["General", "Custom"]);
}

#[when("Sketch1 is finished and Document Properties is opened")]
fn finish_and_open(world: &mut BddWorld) {
    window::cancel(world);
    round_tool::leave(world);
    ops::open_ribbon_tool(world, "Sketch", "Finish Sketch");
    open_custom(world);
}

#[when("Custom is selected")]
fn choose_custom(world: &mut BddWorld) {
    ops::click_ui(world, "Custom");
}

#[when("Document Properties and Custom are opened")]
fn open_custom_page(world: &mut BddWorld) {
    open_custom(world);
    choose_custom(world);
}

#[then("the Custom properties list is empty")]
fn no_custom(world: &mut BddWorld) {
    expect::text_shown(world, &["(none)"]);
    expect::text_absent(world, &["PartLinTol3", "PartAngTol2"]);
}

#[when("Close is clicked")]
fn close_properties(world: &mut BddWorld) {
    done_button::close_panel(world);
}

#[then("the document remains available without a Custom property edit")]
fn still_no_custom(world: &mut BddWorld) {
    expect::text_absent(world, &["Custom"]);
    open_custom_page(world);
    no_custom(world);
}

#[when("Export is checked and OK clicked")]
fn accept_export(world: &mut BddWorld) {
    window::document(world);
    tables::check(world, tables::EXPORT, true);
    window::accept(world);
}

#[then(regex = r"^(Part(?:Ang|Lin)Tol[0-9]) is Text with value ([0-9]+ (?:deg|mm))$")]
fn custom_text(world: &mut BddWorld, name: String, value: String) {
    expect::text_shown(world, &[&format!("{name} | Text | {value}")]);
}

#[when("Close then Control+S are performed")]
fn close_and_save(world: &mut BddWorld) {
    close_properties(world);
    save(world);
}

#[then("the document returns Ready and the saved native checkpoint is retained")]
fn saved_file(world: &mut BddWorld) {
    // The status line tells the result of the save, and no tool or window waits for the user.
    expect::status(world, &["Saved document"]);
    expect::no_dialog_except(world, &[]);
    close(world);
    open_saved(world);
    open_custom_page(world);
    custom_text(world, "PartLinTol3".into(), "1 mm".into());
}

fn open_parameters(world: &mut BddWorld) {
    round_tool::leave(world);
    let [tab, button] = PARAMETERS;
    ops::open_ribbon_tool(world, tab, button);
    expect::text_shown(world, &["Model Parameters"]);
}

#[given(
    "the user enables Export Standard Tolerance Values and disables Use Standard Tolerancing Values in Document Settings"
)]
fn export_without_use(world: &mut BddWorld) {
    window::document(world);
    tables::check(world, tables::USE, false);
    tables::check(world, tables::EXPORT, true);
    window::apply(world);
    window::cancel(world);
}

#[when("Manage > Parameters is opened")]
fn show_parameters(world: &mut BddWorld) {
    open_parameters(world);
}

#[then(
    "model rows and reference rows are shown with their equations, nominal values and model values"
)]
fn parameter_columns(world: &mut BddWorld) {
    let titles = ["Model Parameters", "Reference Parameters"];
    expect::text_shown(world, &titles);
    expect::text_shown(world, &["Equation", "Nominal Value", "Model Value"]);
    expect::text_shown(world, &["30 mm"]);
    shows_length_of_line(world);
}

#[when("the vertical scrollbar is dragged to the bottom")]
fn scroll_to_end(world: &mut BddWorld) {
    // The wheel does the same as the bar, and the place of the bar has no name.
    let shown = world.hover_widget("User Parameters");
    shown.expect("the last part of the Parameters window");
}

#[then("Reference Parameters includes d78 with nominal and model value 67.082039 mm")]
fn reference_row(world: &mut BddWorld) {
    expect::text_shown(world, &["Reference Parameters", "d78"]);
    shows_length_of_line(world);
}

/// The table has more decimals than the scenario. The equation, the nominal value, and the model
/// value of d78 are the same length.
fn shows_length_of_line(world: &BddWorld) {
    let nodes = world.query_widgets().expect("query the Parameters window");
    let cells = nodes
        .iter()
        .filter(|node| node.name.starts_with(LINE_LENGTH));
    let count = cells.count();
    assert!(
        count >= 2,
        "cells with {LINE_LENGTH}: expected 2, got {count}"
    );
}

#[then("the displayed User Parameters section is empty")]
fn no_user_parameters(world: &mut BddWorld) {
    expect::text_shown(world, &["User Parameters", "(none)"]);
}

#[when("Parameters Export to XML and Options are opened")]
fn open_options(world: &mut BddWorld) {
    window::cancel(world);
    open_parameters(world);
    ops::click_ui(world, "Export to XML...");
    expect::text_shown(world, &["File name", "Options..."]);
    ops::click_ui(world, "Options...");
}

#[then("All Parameters is selected and Key Parameters Only is also offered")]
fn all_is_chosen(world: &mut BddWorld) {
    expect::radio_chosen(world, "All Parameters");
    expect::text_shown(world, &["Key Parameters Only"]);
}

#[when("OK and Save are performed")]
fn accept_and_save(world: &mut BddWorld) {
    ops::click_ui(world, "OK");
    expect::text_absent(world, &["Key Parameters Only"]);
    ops::click_ui(world, "Save");
}

fn read_xml(world: &BddWorld) -> String {
    let found = wait_for(FILE_TIME, || files(world, XML).pop());
    let path = found.unwrap_or_else(|| panic!("{XML}: expected it beside the document"));
    std::fs::read_to_string(&path).expect("read the XML file")
}

#[then("Part1-params.xml is generated with 82 parameter records")]
fn all_records(world: &mut BddWorld) {
    let xml = read_xml(world);
    assert_eq!(xml.matches("<parameter ").count(), 82, "records in {XML}");
}

#[then("Document Settings confirms Use and Export checked")]
fn options_confirmed(world: &mut BddWorld) {
    ops::click_ui(world, "Done");
    window::document(world);
    tables::options_are(world, [true, true]);
}

fn write_xml(world: &mut BddWorld) -> String {
    open_options(world);
    accept_and_save(world);
    let xml = read_xml(world);
    for file in files(world, XML) {
        std::fs::remove_file(file).expect("remove the XML file that was read");
    }
    ops::click_ui(world, "Done");
    xml
}

#[given(
    "Use and Export are checked and the user generates a baseline All Parameters XML file in this session"
)]
fn first_xml(world: &mut BddWorld) {
    window::document(world);
    tables::check(world, tables::USE, true);
    tables::check(world, tables::EXPORT, true);
    window::apply(world);
    let xml = write_xml(world);
    world.sketch.kv.insert(BASELINE.into(), xml);
}

#[when("Export is cleared and OK commits it")]
fn accept_without_export(world: &mut BddWorld) {
    window::document(world);
    tables::check(world, tables::EXPORT, false);
    window::accept(world);
}

#[when("Parameters XML is generated again")]
fn second_xml(world: &mut BddWorld) {
    // The window must be open for the next step of the tool, which closes it.
    window::ready(world);
    let xml = write_xml(world);
    world.sketch.kv.insert("xml_again".into(), xml);
}

#[then("the generated file is byte-identical to the retained baseline")]
fn same_xml(world: &mut BddWorld) {
    let [first, again] = [BASELINE, "xml_again"].map(|key| world.sketch.kv.get(key));
    assert!(first.is_some_and(|xml| !xml.is_empty()));
    assert_eq!(first, again, "XML after Export off");
}
