// SPDX-License-Identifier: GPL-2.0-only
//! Values of the sheet and of the model in a note.

use crate::{
    steps::{
        drawing::{
            helpers::{ensure_drawing_document, list_sheets, list_views, record_wire},
            panel_fields::{choose_option, open_options},
            text_ui::{FORMAT_TEXT, text_area_holds, text_in_window, text_on_sheet},
            view_ui::{confirm_view_panel, start_base_view_of, wait_for_marks},
        },
        expect,
        shell::shared::click_control,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{
    ActivateDocumentArgs, OpenDocumentArgs, SaveDocumentArgs, SetDocumentUnitsArgs,
};

const SHEET_PROPERTIES: [&str; 5] = [
    "Initial View Scale",
    "Sheet Name",
    "Sheet Number",
    "Sheet Revision",
    "Sheet Size",
];
const KINDS: [&str; 9] = [
    "Parameters - Model",
    "Parameters - Finish",
    "Parameters - User",
    "Standard Properties",
    "Drawing Properties",
    "Sheet Properties",
    "Piping Style",
    "Physical Properties - Model",
    "Sheet Metal Properties",
];
/// The value of d0 with three and with two decimal places.
const D0: [&str; 2] = ["d0 = 5.906 in", "d0 = 5.91 in"];

/// The name of the one open document of a type.
fn document_name(world: &BddWorld, type_: &str) -> String {
    let client = world.client().expect("wire client");
    let open = client.documents().list().expect("documents.list").documents;
    let open = open.unwrap_or_default();
    let found: Vec<_> = open.iter().filter(|it| it.type_ == type_).collect();
    assert_eq!(found.len(), 1, "open documents of type {type_:?}: {open:?}");
    found[0].name.clone()
}

#[given("the user adds a second drawing sheet and makes that sheet active")]
fn add_second_sheet(world: &mut BddWorld) {
    click_control(world, "New Sheet");
    expect::browser_rows(world, &["Sheet:2"], true);
}

#[given(expr = "the active drawing sheet has sheet number {int}")]
fn active_sheet_number(world: &mut BddWorld, expected: usize) {
    let sheets = list_sheets(world);
    let active = sheets.iter().position(|sheet| sheet.active);
    assert_eq!(active.map(|index| index + 1), Some(expected), "{sheets:?}");
}

#[when("I select Sheet Properties as the property Type")]
fn select_sheet_properties(world: &mut BddWorld) {
    choose_option(world, "Type", "Sheet Properties");
}

#[then("the source is the current drawing")]
#[then("Source shows the current drawing")]
fn source_is_the_drawing(world: &mut BddWorld) {
    let name = document_name(world, "drawing");
    expect::field_value(world, "Source", &name);
}

#[when("I open the Property list")]
fn open_property_list(world: &mut BddWorld) {
    open_options(world, "Property");
}

#[then(
    "Property offers Initial View Scale, Sheet Name, Sheet Number, Sheet Revision and Sheet Size"
)]
fn property_offers_sheet_properties(world: &mut BddWorld) {
    let field = world
        .find_widget("Property")
        .ok()
        .and_then(|it| it.center());
    open_options(world, "Property");
    expect::text_shown(world, &SHEET_PROPERTIES);
    // A second click on the field closes the list. The finder searches the open list first.
    let at = field.unwrap_or_else(|| panic!("the field Property: expected a place"));
    let clicked = world.click_at(at);
    clicked.unwrap_or_else(|cause| panic!("close the list at {at:?}: {cause}"));
    expect::text_absent(world, &["Sheet Revision"]);
}

#[then("it offers Initial View Scale, Sheet Name, Sheet Number, Sheet Revision and Sheet Size")]
fn open_list_offers_sheet_properties(world: &mut BddWorld) {
    expect::text_shown(world, &SHEET_PROPERTIES);
}

#[when("I select Sheet Number and choose the insert control")]
fn insert_sheet_number(world: &mut BddWorld) {
    choose_option(world, "Property", "Sheet Number");
    click_control(world, "Insert");
}

#[then(expr = "the text area contains the property token {string}")]
fn text_has_token(world: &mut BddWorld, token: String) {
    text_area_holds(world, &token);
}

#[given("a writable copy of `fixtures/cad/drawing-text-note/model-d0-150mm.opd` is available")]
fn given_writable_model_d0_copy(world: &mut BddWorld) {
    ensure_drawing_document(world);
    let copy = world
        .copy_pinned_fixture("fixtures/cad/drawing-text-note/model-d0-150mm.opd")
        .expect("copy model-d0-150mm.opd");
    let full = copy.to_string_lossy().into_owned();
    record_wire(world, "documents.open");
    world
        .client()
        .expect("wire client")
        .documents()
        .open(&OpenDocumentArgs {
            full_document_name: full.clone(),
            ..Default::default()
        })
        .expect("documents.open should succeed");
    world.drawing.model_reference = Some(full);
}

#[given("the user sets that model document's length units to inches and saves the working copy")]
fn given_set_model_units_inches_and_save(world: &mut BddWorld) {
    let part_id = find_open_document_id(world, "model-d0-150mm.opd");
    let drawing_id = world.shell.active_document_id;
    apply_inch_units_and_save(world, part_id);
    if let Some(did) = drawing_id {
        world
            .client()
            .expect("wire client")
            .documents()
            .activate(&ActivateDocumentArgs { id: did })
            .expect("reactivate drawing document");
    }
}

fn find_open_document_id(world: &BddWorld, suffix: &str) -> u64 {
    let docs = world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list should succeed")
        .documents
        .unwrap_or_default();
    let stem = suffix.trim_end_matches(".opd");
    docs.iter()
        .find(|d| d.name.ends_with(suffix) || d.name.contains(stem))
        .or_else(|| docs.last())
        .map(|d| d.id)
        .unwrap_or_else(|| panic!("expected open document ending with {suffix}, got {docs:?}"))
}

fn apply_inch_units_and_save(world: &mut BddWorld, doc_id: u64) {
    record_wire(world, "documents.setUnits");
    let client = world.client().expect("wire client");
    client
        .documents()
        .activate(&ActivateDocumentArgs { id: doc_id })
        .expect("activate part document");
    client
        .documents()
        .set_units(&SetDocumentUnitsArgs {
            length_unit: Some(Box::new("in".into())),
            ..Default::default()
        })
        .expect("set part length units to inches");
    client
        .documents()
        .save(&SaveDocumentArgs { document: doc_id })
        .expect("save updated part document");
}

#[given("the user places a base drawing view of that working model on the active sheet")]
fn place_view_of_model(world: &mut BddWorld) {
    let model = world.drawing.model_reference.clone();
    let model = model.expect("a model that an earlier step made available");
    start_base_view_of(world, &model);
    wait_for_marks(world, "View Preview", 1);
    confirm_view_panel(world);
}

#[given(
    expr = "the drawing has a view of a model with parameter {string} displayed as 5.906 inches at three decimal places"
)]
fn drawing_has_view_of_model(world: &mut BddWorld, parameter: String) {
    assert_eq!(list_views(world).len(), 1, "a view of the model");
    open_options(world, "Parameter");
    let option = D0[0];
    assert!(option.starts_with(&parameter), "parameter {parameter:?}");
    expect::text_shown(world, &[option]);
    open_options(world, "Parameter");
}

#[when("I choose Parameters - Model and select the model as Source")]
fn choose_model_parameters(world: &mut BddWorld) {
    choose_option(world, "Type", "Parameters - Model");
    let model = document_name(world, "part");
    choose_option(world, "Source", &model);
}

#[then("the Parameter list shows parameter names with values and units")]
fn list_has_values_and_units(world: &mut BddWorld) {
    open_options(world, "Parameter");
    expect::text_shown(world, &[D0[0]]);
    open_options(world, "Parameter");
}

#[when(expr = "I select {string} and choose the insert control")]
fn insert_parameter(world: &mut BddWorld, parameter: String) {
    assert_eq!(parameter, "d0");
    choose_option(world, "Parameter", D0[0]);
    click_control(world, "Insert");
}

#[then(expr = "the editor and sheet preview display {string}")]
#[then(
    expr = "the previously inserted note still displays {string} in the editor and sheet preview"
)]
fn window_and_sheet_display(world: &mut BddWorld, value: String) {
    expect::panel_open(world, &[FORMAT_TEXT], true);
    text_in_window(world, &value, "regular");
    text_on_sheet(world, &value, "regular");
}

#[when("I change Precision from three to two decimal places")]
fn change_precision(world: &mut BddWorld) {
    expect::field_value(world, "Precision", "3.123");
    choose_option(world, "Precision", "2.12");
}

#[then(expr = "the parameter selector displays the rounded value {string}")]
fn selector_is_rounded(world: &mut BddWorld, value: String) {
    assert!(D0[1].contains(&value), "rounded value {value:?}");
    expect::field_value(world, "Parameter", D0[1]);
}

#[when("I open the property Type list")]
fn open_type_list(world: &mut BddWorld) {
    open_options(world, "Type");
}

#[then(
    "it offers Parameters - Model, Parameters - Finish, Parameters - User, Standard Properties, Drawing Properties, Sheet Properties, Piping Style, Physical Properties - Model and Sheet Metal Properties"
)]
fn offers_each_kind(world: &mut BddWorld) {
    expect::text_shown(world, &KINDS);
}

#[when("I choose Sheet Properties")]
fn choose_sheet_properties(world: &mut BddWorld) {
    let clicked = world.click_widget_with_role("Sheet Properties", "list item");
    clicked.unwrap_or_else(|cause| panic!("list row Sheet Properties: {cause}"));
    expect::field_value(world, "Type", "Sheet Properties");
}

#[then("the dependent selector is labeled Property")]
fn selector_has_name_property(world: &mut BddWorld) {
    expect::text_shown(world, &["Property"]);
    expect::text_absent(world, &["Parameter"]);
}
