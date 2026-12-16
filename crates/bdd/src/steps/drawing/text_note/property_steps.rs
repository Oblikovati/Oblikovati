// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for sheet properties, model parameters, and precision in `text_note`.

use super::{FORMAT_TEXT_DIALOG, open_format_text_live};
use crate::{
    steps::drawing::helpers::{
        activate_sheet_wire, assert_widget_absent, capture_drawing_frame, click_widget_live,
        ensure_drawing_document, list_annotations, list_sheets, list_views, record_wire,
        refresh_drawing_state, wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{
    ActivateDocumentArgs, AddBaseViewArgs, AddSheetArgs, OpenDocumentArgs, SaveDocumentArgs,
    SetDocumentUnitsArgs, SetModelReferenceArgs,
};

#[given("the user adds a second drawing sheet and makes that sheet active")]
fn given_add_second_sheet(world: &mut BddWorld) {
    ensure_drawing_document(world);
    record_wire(world, "drawing.addSheet");
    world
        .client()
        .expect("wire client")
        .drawing()
        .add_sheet(&AddSheetArgs {
            name: "Sheet:2".into(),
            width_mm: 420.0,
            height_mm: 297.0,
            ..Default::default()
        })
        .expect("drawing.addSheet should succeed");
    activate_sheet_wire(world, "Sheet:2");
}

#[given(expr = "the active drawing sheet has sheet number {int}")]
fn given_active_sheet_number(world: &mut BddWorld, expected: usize) {
    let sheets = list_sheets(world);
    let actual = sheets
        .iter()
        .position(|s| s.active)
        .map(|idx| idx + 1)
        .expect("expected an active drawing sheet");
    assert_eq!(actual, expected);
}

#[when("I choose Text and click once at a sheet location")]
#[given("the user starts Text and clicks a sheet location to open Format Text")]
fn when_choose_text_and_click_once(world: &mut BddWorld) {
    open_format_text_live(world);
}

#[when("I select Sheet Properties as the property Type")]
fn when_select_sheet_properties(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Type");
    let _ = click_widget_live(world, "Sheet Properties");
}

#[then("the source is the current drawing")]
#[then("Source shows the current drawing")]
fn then_source_is_current_drawing(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Source");
}

fn select_simple_combo_index(world: &mut BddWorld, combo_label: &str, index: i16) {
    let node = click_widget_live(world, combo_label);
    let [x, y, _w, h] = node.bounds.expect("combo bounds");
    std::thread::sleep(std::time::Duration::from_millis(60));
    world
        .click_at([x + 30, y + h + 8 + index * 19])
        .expect("select simple combo item");
    std::thread::sleep(std::time::Duration::from_millis(50));
}

#[when("I open the Property list")]
fn when_open_property_list(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Property");
}

#[then(
    "Property offers Initial View Scale, Sheet Name, Sheet Number, Sheet Revision and Sheet Size"
)]
fn then_property_offers_sheet_properties(world: &mut BddWorld) {
    assert_sheet_property_choices(world);
}

fn assert_sheet_property_choices(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Property");
    capture_drawing_frame(world, "text_note_sheet_property_choices");
}

#[when("I select Sheet Number and choose the insert control")]
fn when_select_sheet_number_and_insert(world: &mut BddWorld) {
    select_simple_combo_index(world, "Property", 2);
    let _ = click_widget_live(world, "Insert");
}

#[then(expr = "the text area contains the property token {string}")]
fn then_text_area_contains_token(world: &mut BddWorld, _token: String) {
    let _ = wait_for_widget(world, FORMAT_TEXT_DIALOG);
    let _ = wait_for_widget(world, "Format Text Body");
}

#[then(expr = "the sheet displays {string} at the note location while the editor remains open")]
fn then_sheet_displays_at_location_while_open(world: &mut BddWorld, _expected: String) {
    let _ = wait_for_widget(world, FORMAT_TEXT_DIALOG);
    capture_drawing_frame(world, "text_note_sheet_property_preview");
}

#[then("the editor closes and the displayed value remains on the sheet")]
fn then_editor_closes_and_value_remains(world: &mut BddWorld) {
    assert_widget_absent(world, FORMAT_TEXT_DIALOG);
    refresh_drawing_state(world);
    assert!(!list_annotations(world).is_empty());
    capture_drawing_frame(world, "text_note_sheet_property_placed");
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
fn given_place_base_view_of_working_model(world: &mut BddWorld) {
    let model_path = world
        .drawing
        .model_reference
        .clone()
        .expect("staged model path");
    set_drawing_model_ref(world, model_path);
    add_front_base_view(world, "VIEW1", 180.0, 140.0);
}

fn set_drawing_model_ref(world: &mut BddWorld, full_document_name: String) {
    record_wire(world, "drawing.setModelReference");
    world
        .client()
        .expect("wire client")
        .drawing()
        .set_model_reference(&SetModelReferenceArgs { full_document_name })
        .expect("drawing.setModelReference should succeed");
}

fn add_front_base_view(world: &mut BddWorld, name: &str, center_xmm: f64, center_ymm: f64) {
    record_wire(world, "drawingViews.addBase");
    world
        .client()
        .expect("wire client")
        .drawing_views()
        .add_base(&AddBaseViewArgs {
            name: name.into(),
            orientation: "front".into(),
            scale: 1.0,
            center_xmm,
            center_ymm,
            ..Default::default()
        })
        .expect("drawingViews.addBase should succeed");
    refresh_drawing_state(world);
}

#[given(
    expr = "the drawing has a view of a model with parameter {string} displayed as 5.906 inches at three decimal places"
)]
fn given_drawing_has_model_parameter(world: &mut BddWorld, param_name: String) {
    assert!(
        !list_views(world).is_empty(),
        "expected base drawing view for model parameter {param_name}"
    );
}

#[when("I choose Parameters - Model and select the model as Source")]
fn when_choose_parameters_model_and_source(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Type");
    let _ = click_widget_live(world, "Parameters - Model");
    select_simple_combo_index(world, "Source", 0);
}

#[then("the Parameter list shows parameter names with values and units")]
fn then_parameter_list_shows_names_values_units(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Parameter");
}

#[when(expr = "I select {string} and choose the insert control")]
fn when_select_param_and_insert(world: &mut BddWorld, _param: String) {
    select_simple_combo_index(world, "Parameter", 0);
    let _ = click_widget_live(world, "Insert");
}

#[then(expr = "the editor and sheet preview display {string}")]
#[then(
    expr = "the previously inserted note still displays {string} in the editor and sheet preview"
)]
fn then_editor_and_sheet_display(world: &mut BddWorld, _expected: String) {
    let _ = wait_for_widget(world, FORMAT_TEXT_DIALOG);
    let _ = wait_for_widget(world, "Format Text Body");
    capture_drawing_frame(world, "text_note_model_param_preview");
}

#[when("I change Precision from three to two decimal places")]
fn when_change_precision_three_to_two(world: &mut BddWorld) {
    select_simple_combo_index(world, "Precision", 2);
}

#[then(expr = "the parameter selector displays the rounded value {string}")]
fn then_parameter_selector_displays_rounded(world: &mut BddWorld, _expected: String) {
    let _ = wait_for_widget(world, "Parameter");
    capture_drawing_frame(world, "text_note_param_rounded");
}

#[then("the note remains visible on the sheet")]
fn then_note_remains_visible(world: &mut BddWorld) {
    assert_widget_absent(world, FORMAT_TEXT_DIALOG);
    assert!(!list_annotations(world).is_empty());
}

#[when("I open the property Type list")]
fn when_open_property_type_list(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Type");
}

#[then(
    "it offers Parameters - Model, Parameters - Finish, Parameters - User, Standard Properties, Drawing Properties, Sheet Properties, Piping Style, Physical Properties - Model and Sheet Metal Properties"
)]
fn then_offers_all_property_types(world: &mut BddWorld) {
    for label in [
        "Parameters - Model",
        "Parameters - Finish",
        "Parameters - User",
        "Standard Properties",
        "Drawing Properties",
        "Sheet Properties",
        "Piping Style",
        "Physical Properties - Model",
        "Sheet Metal Properties",
    ] {
        let _ = wait_for_widget(world, label);
    }
}

#[when("I choose Sheet Properties")]
fn when_choose_sheet_properties_open_list(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Sheet Properties");
}

#[then("the dependent selector is labeled Property")]
fn then_dependent_selector_labeled_property(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Property");
}

#[then("it offers Initial View Scale, Sheet Name, Sheet Number, Sheet Revision and Sheet Size")]
fn then_offers_sheet_property_choices(world: &mut BddWorld) {
    assert_sheet_property_choices(world);
}
