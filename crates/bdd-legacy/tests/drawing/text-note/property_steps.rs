// SPDX-License-Identifier: GPL-2.0-only
//! Sheet property, model parameter, and precision selector steps for `drawing/text-note`.
use super::super::drawing_base_view::helpers::*;
use super::super::*;
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_api::wire::{
    ActivateDocumentArgs, AddBaseViewArgs, AddSheetArgs, OpenDocumentArgs, SaveDocumentArgs,
    SetDocumentUnitsArgs, SetModelReferenceArgs,
};

#[given("the user adds a second drawing sheet and makes that sheet active")]
fn given_add_second_sheet(world: &mut ApplicationWorld) {
    oblikovati_api::client::Client::new(world.app().owner.document_host())
        .drawing()
        .add_sheet(&AddSheetArgs {
            name: "Sheet:2".into(),
            width_mm: 420.0,
            height_mm: 297.0,
            ..Default::default()
        })
        .expect("add second drawing sheet");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[given(expr = "the active drawing sheet has sheet number {int}")]
fn given_active_sheet_number(world: &mut ApplicationWorld, expected: usize) {
    let (_, doc) = active_drawing(world);
    assert_eq!(doc.active_sheet() + 1, expected);
}

#[when("I choose Text and click once at a sheet location")]
#[given("the user starts Text and clicks a sheet location to open Format Text")]
fn when_choose_text_and_click_once(world: &mut ApplicationWorld) {
    start_text_note(world);
    click_sheet_mm(world, DEFAULT_NOTE_MM);
}

#[when("I select Sheet Properties as the property Type")]
fn when_select_sheet_properties(world: &mut ApplicationWorld) {
    choose_combo_option(world, "Type", "Sheet Properties");
}

#[then("the source is the current drawing")]
#[then("Source shows the current drawing")]
fn then_source_is_current_drawing(world: &mut ApplicationWorld) {
    let text = compact(&world.window_text(FORMAT_TEXT_WIN)).to_ascii_lowercase();
    assert!(
        text.contains("blankdrawing") || text.contains("blank-drawing") || text.contains(".odd"),
        "expected current drawing as Source, got {text:?}"
    );
}

#[then(
    "Property offers Initial View Scale, Sheet Name, Sheet Number, Sheet Revision and Sheet Size"
)]
fn then_property_offers_sheet_properties(world: &mut ApplicationWorld) {
    open_combo_by_label(world, "Property");
    for item in [
        "Initial View Scale",
        "Sheet Name",
        "Sheet Number",
        "Sheet Revision",
        "Sheet Size",
    ] {
        world.expect_text(item);
    }
    world.escape();
    world.pump(Vec::new());
}

#[when("I select Sheet Number and choose the insert control")]
fn when_select_sheet_number_and_insert(world: &mut ApplicationWorld) {
    choose_combo_option(world, "Property", "Sheet Number");
    click_label_in_window(world, FORMAT_TEXT_WIN, "Insert");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then(expr = "the text area contains the property token {string}")]
fn then_text_area_contains_token(world: &mut ApplicationWorld, token: String) {
    let text = world.window_text(FORMAT_TEXT_WIN);
    assert!(
        compact(&text).contains(&compact(&token)),
        "expected token {token:?} in Format Text, got {text:?}"
    );
}

#[then(expr = "the sheet displays {string} at the note location while the editor remains open")]
fn then_sheet_displays_at_location_while_open(world: &mut ApplicationWorld, expected: String) {
    assert!(window_geometry(FORMAT_TEXT_WIN).is_some());
    assert!(
        sheet_shows_text_outside_dialog(world, &expected),
        "expected {expected:?} displayed on sheet while Format Text is open"
    );
}

#[then("the editor closes and the displayed value remains on the sheet")]
fn then_editor_closes_and_value_remains(world: &mut ApplicationWorld) {
    assert!(window_geometry(FORMAT_TEXT_WIN).is_none());
    let (_, doc) = active_drawing(world);
    let notes = doc.text_notes_on_sheet(doc.active_sheet());
    assert_eq!(notes.len(), 1);
    let resolved = notes[0].resolved_text(&doc, doc.active_sheet());
    assert_eq!(resolved, "2");
    assert!(sheet_shows_text_outside_dialog(world, &resolved));
}

#[given("a writable copy of `fixtures/cad/drawing-text-note/model-d0-150mm.opd` is available")]
fn given_writable_model_d0_copy(world: &mut ApplicationWorld) {
    let path = copy_fixture(world, "fixtures/cad/drawing-text-note/model-d0-150mm.opd");
    let id = oblikovati_api::client::Client::new(world.app().owner.document_host())
        .documents()
        .open(&OpenDocumentArgs {
            full_document_name: path.to_string_lossy().into_owned(),
            ..Default::default()
        })
        .expect("open model-d0-150mm.opd")
        .id;
    world.parts.push(id);
    world.pump(Vec::new());
}

#[given("the user sets that model document's length units to inches and saves the working copy")]
fn given_set_model_units_inches_and_save(world: &mut ApplicationWorld) {
    let part = *world.parts.last().expect("staged model part");
    let drawing = world.other_document.expect("open drawing");
    let client = oblikovati_api::client::Client::new(world.app().owner.document_host());
    client
        .documents()
        .activate(&ActivateDocumentArgs { id: part })
        .expect("activate part");
    client
        .documents()
        .set_units(&SetDocumentUnitsArgs {
            length_unit: Some(Box::new("in".into())),
            ..Default::default()
        })
        .expect("set part length units to inches");
    client
        .documents()
        .save(&SaveDocumentArgs { document: part })
        .expect("save working model copy");
    client
        .documents()
        .activate(&ActivateDocumentArgs { id: drawing })
        .expect("return to drawing");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[given("the user places a base drawing view of that working model on the active sheet")]
fn given_place_base_view_of_working_model(world: &mut ApplicationWorld) {
    let part = *world.parts.last().expect("staged model part");
    let part_path = world
        .app()
        .owner
        .documents()
        .path(part)
        .expect("part file path")
        .to_string_lossy()
        .into_owned();
    let client = oblikovati_api::client::Client::new(world.app().owner.document_host());
    client
        .drawing()
        .set_model_reference(&SetModelReferenceArgs {
            full_document_name: part_path,
        })
        .expect("set drawing model reference");
    client
        .drawing_views()
        .add_base(&AddBaseViewArgs {
            name: "VIEW1".into(),
            orientation: "front".into(),
            scale: 1.0,
            center_xmm: 180.0,
            center_ymm: 140.0,
            ..Default::default()
        })
        .expect("add base view");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[given(
    expr = "the drawing has a view of a model with parameter {string} displayed as 5.906 inches at three decimal places"
)]
fn given_drawing_has_model_parameter(world: &mut ApplicationWorld, param_name: String) {
    let proj = active_projection(world);
    let has_param = proj.model_sources.iter().any(|src| {
        src.parameters.iter().any(|p| {
            p.name == param_name
                && p.unit == "in"
                && p.numeric_value
                    .is_some_and(|v| format!("{v:.3}") == "5.906")
        })
    });
    assert!(
        has_param,
        "expected model parameter {param_name:?} = 5.906 in, got {:?}",
        proj.model_sources
    );
}

#[when("I choose Parameters - Model and select the model as Source")]
fn when_choose_parameters_model_and_source(world: &mut ApplicationWorld) {
    let model_name = active_projection(world)
        .model_sources
        .first()
        .expect("referenced model source")
        .name
        .clone();
    choose_combo_option(world, "Type", "Parameters - Model");
    choose_combo_option(world, "Source", &model_name);
}

#[then("the Parameter list shows parameter names with values and units")]
fn then_parameter_list_shows_names_values_units(world: &mut ApplicationWorld) {
    open_combo_by_label(world, "Parameter");
    world.expect_text("d0 (5.906 in)");
    world.escape();
    world.pump(Vec::new());
}

#[when(expr = "I select {string} and choose the insert control")]
fn when_select_param_and_insert(world: &mut ApplicationWorld, param: String) {
    choose_combo_option(world, "Parameter", &param);
    click_label_in_window(world, FORMAT_TEXT_WIN, "Insert");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then(expr = "the editor and sheet preview display {string}")]
#[then(
    expr = "the previously inserted note still displays {string} in the editor and sheet preview"
)]
fn then_editor_and_sheet_display(world: &mut ApplicationWorld, expected: String) {
    assert!(
        compact(&world.window_text(FORMAT_TEXT_WIN)).contains(&compact(&expected)),
        "expected {expected:?} in editor, got {:?}",
        world.window_text(FORMAT_TEXT_WIN)
    );
    assert!(
        sheet_shows_text_outside_dialog(world, &expected),
        "expected {expected:?} in sheet preview"
    );
}

#[when("I change Precision from three to two decimal places")]
fn when_change_precision_three_to_two(world: &mut ApplicationWorld) {
    choose_combo_option(world, "Precision", "2");
}

#[then(expr = "the parameter selector displays the rounded value {string}")]
fn then_parameter_selector_displays_rounded(world: &mut ApplicationWorld, expected: String) {
    let text = world.window_text(FORMAT_TEXT_WIN);
    assert!(
        text.contains(&expected),
        "expected parameter selector to show {expected:?}, got {text:?}"
    );
}

#[then("the note remains visible on the sheet")]
fn then_note_remains_visible(world: &mut ApplicationWorld) {
    assert!(window_geometry(FORMAT_TEXT_WIN).is_none());
    let notes = active_text_notes(world);
    assert_eq!(notes.len(), 1);
    assert!(sheet_shows_text_outside_dialog(world, &notes[0].text));
}

#[when("I open the property Type list")]
fn when_open_property_type_list(world: &mut ApplicationWorld) {
    open_combo_by_label(world, "Type");
}

#[then(
    "it offers Parameters - Model, Parameters - Finish, Parameters - User, Standard Properties, Drawing Properties, Sheet Properties, Piping Style, Physical Properties - Model and Sheet Metal Properties"
)]
fn then_offers_all_property_types(world: &mut ApplicationWorld) {
    for item in [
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
        world.expect_text(item);
    }
}

#[when("I choose Sheet Properties")]
fn when_choose_sheet_properties_open_list(world: &mut ApplicationWorld) {
    let want = compact("Sheet Properties");
    let target = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|r| compact(&r.text) == want)
        .expect("Sheet Properties option in open Type list")
        .center();
    click_wayland(world, pointer_pixels(target));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the dependent selector is labeled Property")]
fn then_dependent_selector_labeled_property(world: &mut ApplicationWorld) {
    let text = world.window_text(FORMAT_TEXT_WIN);
    assert!(
        text.contains("Property"),
        "expected Property label, got {text:?}"
    );
}

#[then("it offers Initial View Scale, Sheet Name, Sheet Number, Sheet Revision and Sheet Size")]
fn then_offers_sheet_property_choices(world: &mut ApplicationWorld) {
    for item in [
        "Initial View Scale",
        "Sheet Name",
        "Sheet Number",
        "Sheet Revision",
        "Sheet Size",
    ] {
        world.expect_text(item);
    }
    world.escape();
    world.pump(Vec::new());
}
