// SPDX-License-Identifier: GPL-2.0-only
//! A drawing from a layout that has views and a parts list, and the dialog that selects the
//! component for them (#4429).

use super::ops;
use crate::steps::expect;
use crate::steps::shell::{live_controls as live, parameters_window};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::json::EmptyObject;
use oblikovati_api::wire::{
    ActivateDocumentArgs, ListSheetsResult, ParameterSetArgs, UpdateDocumentArgs,
};
use std::path::Path;

const DIALOG: &str = "Select Component";
const NAME: &str = "Document Name";
const LAYOUT_FILE: &str = "Populated Layout.odd";
const LAYOUT_CARD: &str = "Assembly Layout";
const PROPOSED: &str = "fixtures/cad/document-creation-layout-candidate/English/layout-data/extrusion/extrusion-rect-8mm.opd";
const ALTERNATE: &str =
    "fixtures/cad/document-creation-layout-candidate/English/layout-data/alternate-component.opd";

fn file_name(relative: &str) -> &str {
    relative.rsplit('/').next().unwrap_or(relative)
}

/// The dialog shows the complete path of the file.
fn expect_component(world: &BddWorld, relative: &str) {
    let _ = live::await_control(world, "dialog", DIALOG);
    let wanted = file_name(relative);
    live::eventually("component of the layout", || {
        let field = live::control(world, "text", NAME)?;
        let shown = Path::new(&field.value).file_name();
        let is_shown = shown.is_some_and(|name| name == wanted);
        let message = || format!("{NAME}: expected {wanted:?}, got {:?}", field.value);
        is_shown.then_some(()).ok_or_else(message)
    });
}

/// Change a dimension of the active part after an update. The part must then need an update for
/// as long as nobody updates it.
fn edit_after_update(world: &mut BddWorld) {
    parameters_window::turn_immediate_update(world, false);
    let client = world.client().expect("wire client");
    let documents = client.documents();
    let updated = documents.update(&UpdateDocumentArgs::default());
    updated.unwrap_or_else(|e| panic!("documents.update: {e}"));
    let listed = client.parameters().list().expect("parameters.list");
    let parameters = listed.parameters.unwrap_or_default();
    let first = parameters.first().expect("a parameter to edit");
    let args = ParameterSetArgs {
        name: first.name.clone(),
        expression: format!("({}) * 1.25", first.expression),
        ..Default::default()
    };
    let set = client.parameters().set(&args);
    set.unwrap_or_else(|e| panic!("parameters.set {args:?}: {e}"));
    world.query_widgets().expect("a frame after the edit");
    let state = client.documents().requires_update();
    let state = state.expect("documents.requiresUpdate");
    assert!(
        state.requires_update,
        "edited part: expected that it needs an update, but the application updated it at once"
    );
}

fn choose_layout(world: &mut BddWorld) {
    ops::select_template_tile(world, &[LAYOUT_FILE]);
    live::click(world, "list item", LAYOUT_CARD);
}

#[given("the active document is `fixtures/cad/document-opening/OpenPart.opd` in the MCAD Software")]
fn open_part_for_layout(world: &mut BddWorld) {
    ops::open_fixture_and_record(world, "fixtures/cad/document-opening/OpenPart.opd");
}

#[given(
    "a disposable copy of `fixtures/cad/document-creation-layout-candidate/English/layout-data/extrusion/extrusion-rect-8mm.opd` is active"
)]
fn open_layout_part(world: &mut BddWorld) {
    ops::open_fixture_and_record(world, PROPOSED);
}

#[given(
    "disposable copies of `fixtures/cad/document-creation-layout-candidate/English/layout-data/extrusion/extrusion-rect-8mm.opd` and `fixtures/cad/document-creation-layout-candidate/English/layout-data/alternate-component.opd` are open in the same session"
)]
fn open_both_layout_parts(world: &mut BddWorld) {
    ops::open_fixture_and_record(world, PROPOSED);
    ops::open_fixture_and_record(world, ALTERNATE);
}

#[given("the active part has been updated and then edited so that it needs updating again")]
fn active_part_needs_update(world: &mut BddWorld) {
    edit_after_update(world);
}

#[given("each part has been updated and then edited so that it needs updating again")]
fn each_part_needs_update(world: &mut BddWorld) {
    for document in ops::list_documents(world) {
        let client = world.client().expect("wire client");
        let active = client
            .documents()
            .activate(&ActivateDocumentArgs { id: document.id });
        active.unwrap_or_else(|e| panic!("documents.activate {}: {e}", document.id));
        edit_after_update(world);
    }
}

#[given("the file-selection dialog can access the alternate part")]
fn alternate_part_exists(world: &mut BddWorld) {
    let file = world.copy_pinned_fixture(ALTERNATE);
    let file = file.expect("the alternate part");
    assert!(file.is_file(), "{file:?}: expected a part file");
}

#[given(
    "`fixtures/cad/document-creation-layout-candidate/English/Populated Layout.odd` is available as the populated inch assembly layout"
)]
#[given(
    "`fixtures/cad/document-creation-layout-candidate/English/Populated Layout.odd` is available as a drawing layout with a view and parts list"
)]
fn layout_is_available(world: &mut BddWorld) {
    ops::select_template_folder(world, "English");
    let _ = ops::find_template_tile(world, &[LAYOUT_FILE]);
}

#[when("the user selects the inch drawing template")]
fn select_inch_drawing(world: &mut BddWorld) {
    ops::select_template_tile(world, &[LAYOUT_FILE]);
}

#[then("the chooser displays the template sheet and available layout previews")]
fn layout_previews(world: &mut BddWorld) {
    expect::text_shown(world, &["Use Template", LAYOUT_CARD, "Length: inches (in)"]);
    expect::widget_enabled(world, &[LAYOUT_CARD], true);
}

#[when("the user selects the populated assembly layout preview")]
fn select_assembly_layout(world: &mut BddWorld) {
    live::click(world, "list item", LAYOUT_CARD);
}

#[when("the user selects the drawing template and populated layout")]
fn select_drawing_and_layout(world: &mut BddWorld) {
    choose_layout(world);
}

#[given("the user selects the assembly layout and opens its component-selection dialog")]
fn open_component_dialog(world: &mut BddWorld) {
    choose_layout(world);
    live::click(world, "button", "Create");
    let _ = live::await_control(world, "dialog", DIALOG);
}

#[then("a component-selection dialog opens for a drawing view")]
#[then("the component-selection dialog is displayed again")]
fn component_dialog_is_open(world: &mut BddWorld) {
    let _ = live::await_control(world, "dialog", DIALOG);
}

#[then("the dialog displays a document name field and a browse control")]
fn component_controls(world: &mut BddWorld) {
    let _ = live::await_control(world, "text", NAME);
    let _ = live::await_control(world, "button", "Browse");
}

#[given("the dialog displays the active part")]
#[then("the component-selection dialog displays the proposed component")]
#[then("its previous document name remains displayed")]
fn proposed_component_is_shown(world: &mut BddWorld) {
    expect_component(world, PROPOSED);
}

#[when("the user cancels component selection")]
fn cancel_component(world: &mut BddWorld) {
    live::click(world, "button", "Cancel");
}

#[then("the component-selection dialog closes")]
fn component_dialog_is_closed(world: &mut BddWorld) {
    expect::dialog_absent(world, DIALOG);
}

#[then("the original part document remains active")]
#[then("the original document remains active")]
fn original_part_is_active(world: &mut BddWorld) {
    let opened = world.shell.active_document_id;
    let documents = ops::list_documents(world);
    let active = documents.iter().find(|document| document.active);
    let active = active.expect("an active document");
    assert_eq!((Some(active.id), active.type_.as_str()), (opened, "part"));
}

#[then("no new drawing tab is displayed")]
fn no_drawing_tab(world: &mut BddWorld) {
    let documents = ops::list_documents(world);
    let shown = live::names_with_role(&live::nodes(world), "tab");
    let mut names = documents.iter().map(|document| &document.name);
    assert_eq!(documents.len(), 1, "{documents:?}");
    let drawing = |tab: &String| tab.starts_with("Drawing") || tab.ends_with(".odd");
    assert!(!names.any(drawing), "{documents:?}");
    assert!(!shown.iter().any(drawing), "tabs: {shown:?}");
}

#[when("the user chooses Browse beside the document name")]
fn browse_component(world: &mut BddWorld) {
    live::click(world, "button", "Browse");
}

#[then("a file-selection dialog opens above component selection")]
fn file_dialog_is_open(world: &mut BddWorld) {
    let _ = live::await_control(world, "dialog", "Open");
}

#[when("the user cancels the file-selection dialog")]
fn cancel_file_dialog(world: &mut BddWorld) {
    live::click(world, "button", "Cancel");
    expect::dialog_absent(world, "Open");
}

#[when("the user selects the different part file and choose Open")]
fn open_different_file(world: &mut BddWorld) {
    let file = world.copy_pinned_fixture(ALTERNATE);
    let file = file.expect("the alternate part");
    let folder = file.parent().expect("the folder of the alternate part");
    ops::navigate_dialog_folder(world, "Look in", folder);
    ops::click_control(world, file_name(ALTERNATE));
    expect::field_value(world, "File name", file_name(ALTERNATE));
    live::click(world, "button", "Open");
}

#[then("the component-selection dialog displays the selected file name")]
fn selected_component_is_shown(world: &mut BddWorld) {
    expect_component(world, ALTERNATE);
}

#[when("the user confirms that component in the component-selection dialog")]
#[when("the user confirms the selected component")]
fn confirm_component(world: &mut BddWorld) {
    live::click(world, "button", "OK");
}

#[then("a message identifies the component as needing an update")]
fn proposed_component_needs_update(world: &mut BddWorld) {
    expect::text_shown(world, &["extrusion-rect-8mm", "needs an update"]);
}

#[then("a message identifies the selected component as needing an update")]
fn selected_component_needs_update(world: &mut BddWorld) {
    expect::text_shown(world, &["alternate-component", "needs an update"]);
}

#[then("the message says the drawing reflects the model's non-updated state")]
fn message_names_the_old_state(world: &mut BddWorld) {
    expect::text_shown(world, &["not updated"]);
}

#[then("the message includes a display preference and an OK control")]
fn message_controls(world: &mut BddWorld) {
    expect::text_shown(world, &["Always show this message"]);
    let _ = live::await_control(world, "button", "OK");
}

#[then("its sheet displays a border, title block and parts list")]
fn sheet_is_populated(world: &mut BddWorld) {
    let sheets = drawing_sheets(world).sheets.unwrap_or_default();
    let sheet = sheets.first().expect("a sheet");
    assert!(
        sheet.has_border && sheet.has_title_block,
        "{sheet:?}: expected a border and a title block"
    );
    expect::browser_rows(world, &["Parts List1"], true);
}

fn drawing_sheets(world: &BddWorld) -> ListSheetsResult {
    let client = world.client().expect("wire client");
    let sheets = client.drawing().list_sheets(&EmptyObject::default());
    sheets.expect("drawing.listSheets")
}

/// The view and the parts list are rows, and the model of the drawing is `relative`.
fn expect_references(world: &BddWorld, relative: &str) {
    expect::browser_rows(world, &["Front", "Parts List1"], true);
    let model = drawing_sheets(world).model_reference;
    let wanted = Some(file_name(relative).as_ref());
    assert_eq!(Path::new(&model).file_name(), wanted, "{model}");
}

#[then("the drawing browser lists a parts list and a view referencing the component")]
fn browser_shows_proposed_component(world: &mut BddWorld) {
    expect_references(world, PROPOSED);
}

#[then("a new drawing becomes active")]
fn new_drawing_is_active(world: &mut BddWorld) {
    ops::assert_active_doc_type(world, "drawing", "new_drawing_is_active");
}

#[then("its parts list identifies the selected component")]
fn parts_list_names_component(world: &mut BddWorld) {
    expect::browser_rows(world, &["Parts List1"], true);
    expect::text_shown(world, &["alternate-component"]);
}

#[then("its browser contains a view referencing the selected component")]
fn browser_shows_selected_component(world: &mut BddWorld) {
    expect_references(world, ALTERNATE);
}
