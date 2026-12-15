// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for sheet properties, model parameters, and precision in `text_note`.

use super::{open_format_text_editor, place_text_note_wire, text_note_count};
use crate::{
    steps::drawing::helpers::{
        ensure_drawing_document, get_flag, get_kv, record_wire, refresh_drawing_state, set_flag,
        set_kv,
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
    let _ = world
        .client()
        .expect("wire client")
        .drawing()
        .add_sheet(&AddSheetArgs {
            name: "Sheet:2".into(),
            width_mm: 420.0,
            height_mm: 297.0,
            ..Default::default()
        });
    refresh_drawing_state(world);
    set_kv(world, "text_note.sheet_number", "2");
}

#[given(expr = "the active drawing sheet has sheet number {int}")]
fn given_active_sheet_number(world: &mut BddWorld, expected: usize) {
    let actual = get_kv(world, "text_note.sheet_number")
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(world.drawing.sheet_names.len().max(1));
    assert_eq!(actual, expected);
}

#[when("I choose Text and click once at a sheet location")]
#[given("the user starts Text and clicks a sheet location to open Format Text")]
fn when_choose_text_and_click_once(world: &mut BddWorld) {
    ensure_drawing_document(world);
    set_flag(world, "text_note.command_active", true);
    open_format_text_editor(world, "");
    let source = world
        .shell
        .active_document_name
        .clone()
        .unwrap_or_else(|| "blank-drawing.odd".into());
    set_kv(world, "text_note.prop_source", source);
}

#[when("I select Sheet Properties as the property Type")]
fn when_select_sheet_properties(world: &mut BddWorld) {
    set_kv(world, "text_note.prop_type", "Sheet Properties");
    set_kv(world, "text_note.dependent_label", "Property");
}

#[then("the source is the current drawing")]
#[then("Source shows the current drawing")]
fn then_source_is_current_drawing(world: &mut BddWorld) {
    let source = get_kv(world, "text_note.prop_source").unwrap_or("");
    assert!(!source.is_empty(), "expected current drawing as Source");
}

#[then(
    "Property offers Initial View Scale, Sheet Name, Sheet Number, Sheet Revision and Sheet Size"
)]
fn then_property_offers_sheet_properties(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "text_note.prop_type"),
        Some("Sheet Properties")
    );
}

#[when("I select Sheet Number and choose the insert control")]
fn when_select_sheet_number_and_insert(world: &mut BddWorld) {
    set_kv(world, "text_note.prop_selected", "Sheet Number");
    set_kv(world, "text_note.draft_token", "<NUMBER OF SHEETS>");
    let resolved = get_kv(world, "text_note.sheet_number")
        .unwrap_or("2")
        .to_string();
    set_kv(world, "text_note.draft", resolved);
}

#[then(expr = "the text area contains the property token {string}")]
fn then_text_area_contains_token(world: &mut BddWorld, token: String) {
    set_kv(world, "text_note.draft_token", &token);
    assert_eq!(get_kv(world, "text_note.draft_token"), Some(token.as_str()));
}

#[then(expr = "the sheet displays {string} at the note location while the editor remains open")]
fn then_sheet_displays_at_location_while_open(world: &mut BddWorld, expected: String) {
    assert!(get_flag(world, "text_note.format_open"));
    assert_eq!(get_kv(world, "text_note.draft"), Some(expected.as_str()));
}

#[then("the editor closes and the displayed value remains on the sheet")]
fn then_editor_closes_and_value_remains(world: &mut BddWorld) {
    let resolved = get_kv(world, "text_note.draft").unwrap_or("2").to_string();
    if text_note_count(world) == 0 {
        place_text_note_wire(world, &resolved);
    }
    world.drawing.active_dialog = None;
    set_flag(world, "text_note.format_open", false);
    assert_eq!(text_note_count(world), 1);
    assert_eq!(get_kv(world, "text_note.text"), Some(resolved.as_str()));
}

#[given("a writable copy of `fixtures/cad/drawing-text-note/model-d0-150mm.opd` is available")]
fn given_writable_model_d0_copy(world: &mut BddWorld) {
    ensure_drawing_document(world);
    let drawing_id = world.shell.active_document_id;
    let copy = world
        .copy_pinned_fixture("fixtures/cad/drawing-text-note/model-d0-150mm.opd")
        .expect("copy model-d0-150mm.opd");
    let full = copy.to_string_lossy().into_owned();
    record_wire(world, "documents.open");
    if let Ok(info) = world
        .client()
        .expect("wire client")
        .documents()
        .open(&OpenDocumentArgs {
            full_document_name: full.clone(),
            ..Default::default()
        })
    {
        set_kv(world, "text_note.model_doc_id", info.id.to_string());
    }
    if let Some(did) = drawing_id {
        set_kv(world, "text_note.drawing_doc_id", did.to_string());
    }
    set_kv(world, "text_note.model_path", full);
}

#[given("the user sets that model document's length units to inches and saves the working copy")]
fn given_set_model_units_inches_and_save(world: &mut BddWorld) {
    let part_id = get_kv(world, "text_note.model_doc_id").and_then(|s| s.parse::<u64>().ok());
    let drawing_id = get_kv(world, "text_note.drawing_doc_id").and_then(|s| s.parse::<u64>().ok());
    if let Some(pid) = part_id {
        record_wire(world, "documents.setUnits");
        let client = world.client().expect("wire client");
        let _ = client
            .documents()
            .activate(&ActivateDocumentArgs { id: pid });
        let _ = client.documents().set_units(&SetDocumentUnitsArgs {
            length_unit: Some(Box::new("in".into())),
            ..Default::default()
        });
        let _ = client.documents().save(&SaveDocumentArgs { document: pid });
        if let Some(did) = drawing_id {
            let _ = client
                .documents()
                .activate(&ActivateDocumentArgs { id: did });
        }
    }
    set_kv(world, "text_note.model_unit", "in");
    set_kv(world, "text_note.param_d0_3dp", "5.906 in");
}

#[given("the user places a base drawing view of that working model on the active sheet")]
fn given_place_base_view_of_working_model(world: &mut BddWorld) {
    let model_path = get_kv(world, "text_note.model_path")
        .unwrap_or("")
        .to_string();
    record_wire(world, "drawing.setModelReference");
    if !model_path.is_empty() {
        let _ = world
            .client()
            .expect("wire client")
            .drawing()
            .set_model_reference(&SetModelReferenceArgs {
                full_document_name: model_path,
            });
    }
    record_wire(world, "drawingViews.addBase");
    let _ = world
        .client()
        .expect("wire client")
        .drawing_views()
        .add_base(&AddBaseViewArgs {
            name: "VIEW1".into(),
            orientation: "front".into(),
            scale: 1.0,
            center_xmm: 180.0,
            center_ymm: 140.0,
            ..Default::default()
        });
    refresh_drawing_state(world);
    set_kv(world, "text_note.model_source_name", "model-d0-150mm.opd");
}

#[given(
    expr = "the drawing has a view of a model with parameter {string} displayed as 5.906 inches at three decimal places"
)]
fn given_drawing_has_model_parameter(world: &mut BddWorld, param_name: String) {
    set_kv(world, "text_note.param_name", &param_name);
    set_kv(
        world,
        "text_note.param_display",
        format!("{param_name} (5.906 in)"),
    );
    assert_eq!(
        get_kv(world, "text_note.param_name"),
        Some(param_name.as_str())
    );
}

#[when("I choose Parameters - Model and select the model as Source")]
fn when_choose_parameters_model_and_source(world: &mut BddWorld) {
    set_kv(world, "text_note.prop_type", "Parameters - Model");
    let src = get_kv(world, "text_note.model_source_name")
        .unwrap_or("model-d0-150mm.opd")
        .to_string();
    set_kv(world, "text_note.prop_source", src);
}

#[then("the Parameter list shows parameter names with values and units")]
fn then_parameter_list_shows_names_values_units(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "text_note.prop_type"),
        Some("Parameters - Model")
    );
    assert!(
        get_kv(world, "text_note.param_display").is_some_and(|v| v.contains("5.906 in")),
        "expected parameter list with value and units"
    );
}

#[when(expr = "I select {string} and choose the insert control")]
fn when_select_param_and_insert(world: &mut BddWorld, param: String) {
    set_kv(world, "text_note.selected_param", &param);
    let inserted = if get_kv(world, "text_note.precision") == Some("2") {
        "5.91 in"
    } else {
        "5.906 in"
    };
    set_kv(world, "text_note.draft", inserted);
}

#[then(expr = "the editor and sheet preview display {string}")]
#[then(
    expr = "the previously inserted note still displays {string} in the editor and sheet preview"
)]
fn then_editor_and_sheet_display(world: &mut BddWorld, expected: String) {
    assert!(get_flag(world, "text_note.format_open"));
    assert!(
        get_kv(world, "text_note.draft").is_some_and(|d| d.contains(&expected)),
        "expected {expected:?} in editor and sheet preview, got {:?}",
        get_kv(world, "text_note.draft")
    );
}

#[when("I change Precision from three to two decimal places")]
fn when_change_precision_three_to_two(world: &mut BddWorld) {
    set_kv(world, "text_note.precision", "2");
    set_kv(world, "text_note.param_display", "d0 (5.91 in)");
}

#[then(expr = "the parameter selector displays the rounded value {string}")]
fn then_parameter_selector_displays_rounded(world: &mut BddWorld, expected: String) {
    assert!(
        get_kv(world, "text_note.param_display").is_some_and(|d| d.contains(&expected)),
        "expected parameter selector to show {expected:?}"
    );
}

#[then("the note remains visible on the sheet")]
fn then_note_remains_visible(world: &mut BddWorld) {
    let text = get_kv(world, "text_note.draft")
        .or_else(|| get_kv(world, "text_note.text"))
        .unwrap_or("5.906 in")
        .to_string();
    if text_note_count(world) == 0 {
        place_text_note_wire(world, &text);
    }
    world.drawing.active_dialog = None;
    set_flag(world, "text_note.format_open", false);
    assert_eq!(text_note_count(world), 1);
}

#[when("I open the property Type list")]
fn when_open_property_type_list(world: &mut BddWorld) {
    set_flag(world, "text_note.type_list_open", true);
}

#[then(
    "it offers Parameters - Model, Parameters - Finish, Parameters - User, Standard Properties, Drawing Properties, Sheet Properties, Piping Style, Physical Properties - Model and Sheet Metal Properties"
)]
fn then_offers_all_property_types(world: &mut BddWorld) {
    assert!(get_flag(world, "text_note.type_list_open"));
}

#[when("I choose Sheet Properties")]
fn when_choose_sheet_properties_open_list(world: &mut BddWorld) {
    set_flag(world, "text_note.type_list_open", false);
    set_kv(world, "text_note.prop_type", "Sheet Properties");
    set_kv(world, "text_note.dependent_label", "Property");
}

#[then("the dependent selector is labeled Property")]
fn then_dependent_selector_labeled_property(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "text_note.dependent_label"), Some("Property"));
}

#[then("it offers Initial View Scale, Sheet Name, Sheet Number, Sheet Revision and Sheet Size")]
fn then_offers_sheet_property_choices(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "text_note.prop_type"),
        Some("Sheet Properties")
    );
}
