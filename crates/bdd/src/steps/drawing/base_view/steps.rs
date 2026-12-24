// SPDX-License-Identifier: GPL-2.0-only
//! A new base view: its model, its panel, its preview, and a projected view from it.

use super::{PIXELS, assert_child_row, base, child, model_path};
use crate::{
    steps::{
        drawing::{
            helpers::{list_views, open_drawing_fixture, record_wire},
            view_ui::{
                PREVIEW, VIEW_PANEL, click_below, confirm_view_panel, marks, middle, provide_model,
                start_base_view_of, start_view_command, view_on_screen, wait_for_marks,
            },
        },
        expect,
        shell::shared::{click_control, create_document},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    json::JsonValue,
    wire::{
        ActivateDocumentArgs, AddFeatureArgs, CreateSketchArgs, DocumentInfo, SketchRectangleArgs,
    },
};

#[given("a disposable copy of `fixtures/cad/blank-drawing.odd` is open on its drawing sheet")]
fn open_blank_drawing(world: &mut BddWorld) {
    open_drawing_fixture(world, "fixtures/cad/blank-drawing.odd");
}

#[given("the user creates a new unsaved metric part with a rectangular extrusion and activates it")]
fn create_unsaved_metric_part(world: &mut BddWorld) {
    create_document(world, "part", "UnsavedPart");
    let client = world.client().expect("wire client");
    let sketch = client.sketch().create(&CreateSketchArgs {
        plane: "xy".into(),
        ..Default::default()
    });
    let sketch_index = sketch.expect("sketch.create on xy").sketch_index;
    let rectangle = SketchRectangleArgs {
        sketch_index,
        width: "40 mm".into(),
        height: "30 mm".into(),
    };
    client
        .sketch()
        .rectangle(&rectangle)
        .expect("sketch.rectangle");
    let args = format!(r#"{{"sketchIndex": {sketch_index}, "distance": "20 mm"}}"#);
    let args = JsonValue::parse(&args).expect("extrude arguments");
    let kind = "extrude".into();
    let added = client.features().add(&AddFeatureArgs { kind, args });
    added.expect("features.add extrude");
}

fn open_documents(world: &BddWorld) -> Vec<DocumentInfo> {
    let client = world.client().expect("wire client");
    let listed = client.documents().list().expect("documents.list");
    listed.documents.unwrap_or_default()
}

fn open_document_of_type(world: &BddWorld, kind: &str) -> DocumentInfo {
    let mut documents = open_documents(world).into_iter();
    let found = documents.find(|document| document.type_ == kind);
    found.unwrap_or_else(|| panic!("document type {kind:?}: expected an open one"))
}

#[given("the user returns to the drawing sheet without saving the part")]
fn return_to_drawing_sheet(world: &mut BddWorld) {
    let id = open_document_of_type(world, "drawing").id;
    record_wire(world, "documents.activate");
    let client = world.client().expect("wire client");
    let shown = client.documents().activate(&ActivateDocumentArgs { id });
    shown.expect("documents.activate for the drawing");
}

#[given("the selected source model has never been saved")]
fn verify_source_unsaved(world: &mut BddWorld) {
    let part = open_document_of_type(world, "part");
    assert_eq!(part.name, "UnsavedPart");
    assert!(part.dirty, "a part with changes that no file has");
}

#[when("I start Base View")]
fn start_base_view(world: &mut BddWorld) {
    start_view_command(world, "Base");
}

#[then("the software warns that the source document must be saved before placing a view")]
fn verify_unsaved_warning(world: &mut BddWorld) {
    expect::panel_open(world, &["Save Source Document"], true);
    expect::text_shown(world, &["UnsavedPart", "save"]);
    expect::panel_open(world, &[VIEW_PANEL], false);
}

#[then("the warning offers to save the source or cancel")]
fn verify_unsaved_warning_buttons(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Save", "Cancel"], true);
}

#[given(expr = "the saved native model `{word}` is available")]
fn saved_native_model_available(world: &mut BddWorld, relative: String) {
    let path = provide_model(world, &relative);
    assert!(std::path::Path::new(&path).is_file(), "model file {path:?}");
}

#[given("a saved native model with visible geometry is available")]
fn saved_native_model_ready(world: &mut BddWorld) {
    let path = model_path(world);
    assert!(std::path::Path::new(&path).is_file(), "model file {path:?}");
}

#[when("I start Base View and browse to the saved model")]
#[given("the user starts Base View and selects that model as the source")]
fn start_base_view_and_browse(world: &mut BddWorld) {
    let model = model_path(world);
    start_base_view_of(world, &model);
}

#[then("the Drawing View form shows the selected source")]
#[given("a saved model is selected in the Drawing View form")]
fn verify_form_shows_source(world: &mut BddWorld) {
    expect::panel_open(world, &[VIEW_PANEL], true);
    expect::field_value(world, "File", &model_path(world));
}

#[then("a front-oriented model preview appears on the sheet")]
#[given("a front view preview is visible on the drawing sheet")]
fn verify_front_preview(world: &mut BddWorld) {
    expect::field_value(world, "Orientation", "Front");
    wait_for_marks(world, PREVIEW, 1);
    assert!(list_views(world).is_empty(), "the drawing has no view yet");
}

#[then("the preview has a highlighted boundary and directional markers")]
fn verify_preview_boundary_and_markers(world: &mut BddWorld) {
    let boundary = middle(wait_for_marks(world, PREVIEW, 1)[0]);
    let sides = [
        ("Project Up", [0, -1]),
        ("Project Down", [0, 1]),
        ("Project Left", [-1, 0]),
        ("Project Right", [1, 0]),
    ];
    for (name, side) in sides {
        let at = middle(wait_for_marks(world, name, 1)[0]);
        let away = [0, 1].map(|k| (at[k] - boundary[k]) * side[k]);
        assert!(away[0] + away[1] > 0, "{name}: {at:?} beside {boundary:?}");
    }
}

#[then("the form shows a view identifier and scale")]
fn verify_form_identifier_and_scale(world: &mut BddWorld) {
    expect::field_value(world, "View Identifier", "VIEW:1");
    expect::field_value(world, "Scale", "1:1");
}

#[when("I inspect the Component tab")]
fn inspect_component_tab(world: &mut BddWorld) {
    expect::widget_checked(world, &["Component"], true);
}

#[then("it shows model and design representations, view style, identifier and scale")]
fn verify_component_tab_controls(world: &mut BddWorld) {
    let labels = [
        "Model State",
        "Design View",
        "Style",
        "View Identifier",
        "Scale",
    ];
    expect::text_shown(world, &labels);
}

#[when("I open Display Options")]
fn open_display_options(world: &mut BddWorld) {
    click_control(world, "Display Options");
    expect::widget_checked(world, &["Display Options"], true);
}

#[then("it shows Thread Feature, Tangent Edges, Interference Edges and View Justification")]
fn verify_display_options_controls(world: &mut BddWorld) {
    let labels = [
        "Thread Feature",
        "Tangent Edges",
        "Interference Edges",
        "View Justification",
    ];
    expect::text_shown(world, &labels);
}

#[when("I open Recovery Options")]
fn open_recovery_options(world: &mut BddWorld) {
    click_control(world, "Recovery Options");
    expect::widget_checked(world, &["Recovery Options"], true);
}

#[then("it offers surface bodies, mesh bodies, work features and model dimensions")]
fn verify_recovery_options_controls(world: &mut BddWorld) {
    let labels = [
        "Include Surface Bodies",
        "Include Mesh Bodies",
        "Include Work Features",
        "Include Model Dimensions",
    ];
    expect::text_shown(world, &labels);
}

#[when("I click on the sheet below the front preview")]
fn click_below_front_preview(world: &mut BddWorld) {
    let base = wait_for_marks(world, PREVIEW, 1)[0];
    click_below(world, base);
}

#[then("an aligned orthographic preview appears below the base preview")]
fn verify_projected_preview(world: &mut BddWorld) {
    let mut found = wait_for_marks(world, PREVIEW, 2);
    found.sort_by_key(|mark| mark[1]);
    let [upper, lower] = [found[0], found[1]];
    assert!(lower[1] >= upper[1] + upper[3], "{lower:?} below {upper:?}");
    let shift = middle(lower)[0] - middle(upper)[0];
    assert!(
        shift.abs() <= PIXELS,
        "in line: the shift is {shift} pixels"
    );
}

#[when("I confirm the Drawing View form")]
fn confirm_form(world: &mut BddWorld) {
    confirm_view_panel(world);
}

#[then("both model views are displayed on the sheet")]
fn verify_both_views_displayed(world: &mut BddWorld) {
    let [base, child] = [base(world), child(world)].map(|view| view_on_screen(world, &view.name));
    assert!(child[1] >= base[1] + base[3], "{child:?} below {base:?}");
    assert!(marks(world, PREVIEW).is_empty(), "no preview after OK");
}

#[then("the browser shows the base view and its nested projected view")]
fn verify_browser_nested_projected_view(world: &mut BddWorld) {
    assert_child_row(world);
}
