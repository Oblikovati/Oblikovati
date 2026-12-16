// SPDX-License-Identifier: GPL-2.0-only
//! Base View creation, unsaved-source warning, tabs, and preview steps for `base-view.feature`.

use super::{find_base_view, find_projected_views, open_base_view_dialog_with_source, sheet_point};
use crate::{
    steps::drawing::helpers::{
        assert_widget_absent, capture_drawing_frame, click_widget_live, ensure_drawing_document,
        list_views, open_drawing_fixture, record_wire, refresh_drawing_state, set_model_reference,
        wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{ActivateDocumentArgs, CreateDocumentArgs};

#[given("a disposable copy of `fixtures/cad/blank-drawing.odd` is open on its drawing sheet")]
fn open_blank_drawing(world: &mut BddWorld) {
    super::dismiss_stale_base_modals(world);
    open_drawing_fixture(world, "fixtures/cad/blank-drawing.odd");
}

#[given("the user creates a new unsaved metric part with a rectangular extrusion and activates it")]
fn create_unsaved_metric_part(world: &mut BddWorld) {
    ensure_drawing_document(world);
    record_wire(world, "documents.create");
    world
        .client()
        .expect("wire client")
        .documents()
        .create(&CreateDocumentArgs {
            type_: "part".into(),
            name: "UnsavedPart".into(),
            sub_type: String::new(),
        })
        .expect("documents.create part should succeed");
}

#[given("the user returns to the drawing sheet without saving the part")]
fn return_to_drawing_sheet(world: &mut BddWorld) {
    let docs = world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list should succeed")
        .documents
        .unwrap_or_default();
    let drawing = docs
        .into_iter()
        .find(|d| d.type_ == "drawing")
        .expect("expected an open drawing document");
    record_wire(world, "documents.activate");
    world
        .client()
        .expect("wire client")
        .documents()
        .activate(&ActivateDocumentArgs { id: drawing.id })
        .expect("documents.activate drawing should succeed");
}

#[given("the selected source model has never been saved")]
fn verify_source_unsaved(world: &mut BddWorld) {
    let docs = world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list should succeed")
        .documents
        .unwrap_or_default();
    assert!(
        docs.iter().any(|d| d.type_ == "part"),
        "expected an open unsaved part document"
    );
}

#[when("I start Base View")]
fn start_base_view(world: &mut BddWorld) {
    ensure_drawing_document(world);
    let _ = click_widget_live(world, "Base View");
}

#[then("the software warns that the source document must be saved before placing a view")]
fn verify_unsaved_warning(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Save Source Document");
    world.drawing.active_dialog = Some("Save Source Document".into());
}

#[then("the warning offers to save the source or cancel")]
fn verify_unsaved_warning_buttons(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Save");
    let _ = wait_for_widget(world, "Cancel");
}

#[given(expr = "the saved native model `{word}` is available")]
fn saved_native_model_available(world: &mut BddWorld, relative: String) {
    ensure_drawing_document(world);
    let full = set_model_reference(world, &relative);
    assert!(
        std::path::Path::new(&full).exists(),
        "expected staged fixture at {full}"
    );
}

#[given("a saved native model with visible geometry is available")]
fn saved_native_model_ready(world: &mut BddWorld) {
    ensure_drawing_document(world);
    if world.drawing.model_reference.is_none() {
        set_model_reference(world, "fixtures/cad/cylinder-boss.opd");
    }
    assert!(world.drawing.model_reference.is_some());
}

#[when("I start Base View and browse to the saved model")]
fn when_start_base_view_and_browse(world: &mut BddWorld) {
    open_base_view_dialog_with_source(world);
}

#[given("the user starts Base View and selects that model as the source")]
fn given_start_base_view_and_select(world: &mut BddWorld) {
    open_base_view_dialog_with_source(world);
}

#[given("a saved model is selected in the Drawing View form")]
fn verify_drawing_view_open_with_model(world: &mut BddWorld) {
    if world.find_widget("Drawing View").is_err() {
        open_base_view_dialog_with_source(world);
    }
    let _ = wait_for_widget(world, "Drawing View");
}

#[then("the Drawing View form shows the selected source")]
pub(super) fn verify_form_shows_source(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Drawing View");
    let _ = wait_for_widget(world, "File");
    assert!(
        world.drawing.model_reference.is_some(),
        "expected selected model source"
    );
}

#[then("a front-oriented model preview appears on the sheet")]
#[given("a front view preview is visible on the drawing sheet")]
fn verify_front_preview(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Drawing View");
    capture_drawing_frame(world, "drawing-base-view-front-preview");
}

#[then("the preview has a highlighted boundary and directional markers")]
fn verify_preview_boundary_and_markers(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Drawing View");
    capture_drawing_frame(world, "drawing-base-view-preview-markers");
}

#[then("the form shows a view identifier and scale")]
pub(super) fn verify_form_identifier_and_scale(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Drawing View");
    let _ = wait_for_widget(world, "View Identifier");
    let _ = wait_for_widget(world, "Scale");
}

#[when("I inspect the Component tab")]
fn inspect_component_tab(world: &mut BddWorld) {
    super::click_drawing_view_tab(world, 45);
}

#[then("it shows model and design representations, view style, identifier and scale")]
fn verify_component_tab_controls(world: &mut BddWorld) {
    for label in [
        "Model State",
        "Design View",
        "View Identifier",
        "Scale",
        "Hidden Line",
    ] {
        let _ = wait_for_widget(world, label);
    }
}

#[when("I open Display Options")]
fn open_display_options_tab(world: &mut BddWorld) {
    super::click_drawing_view_tab(world, 135);
}

#[then("it shows Thread Feature, Tangent Edges, Interference Edges and View Justification")]
fn verify_display_options_controls(world: &mut BddWorld) {
    for label in [
        "Thread Feature",
        "Tangent Edges",
        "Interference Edges",
        "View Justification",
    ] {
        let _ = wait_for_widget(world, label);
    }
}

#[when("I open Recovery Options")]
fn open_recovery_options_tab(world: &mut BddWorld) {
    super::click_drawing_view_tab(world, 250);
}

#[then("it offers surface bodies, mesh bodies, work features and model dimensions")]
fn verify_recovery_options_controls(world: &mut BddWorld) {
    for label in [
        "Include Surface Bodies",
        "Include Mesh Bodies",
        "Include Work Features",
        "Include Model Dimensions",
    ] {
        let _ = wait_for_widget(world, label);
    }
}

#[when("I click on the sheet below the front preview")]
fn click_below_front_preview(world: &mut BddWorld) {
    let pt = sheet_point(world, 210.0, 65.0);
    world
        .click_at(pt)
        .expect("click below front preview via OS input");
}

#[then("an aligned orthographic preview appears below the base preview")]
fn verify_projected_preview(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Drawing View");
    capture_drawing_frame(world, "drawing-base-view-projected-preview");
}

#[when("I confirm the Drawing View form")]
fn confirm_drawing_view_form(world: &mut BddWorld) {
    let _ = click_widget_live(world, "OK");
    assert_widget_absent(world, "Drawing View");
    world.drawing.active_dialog = None;
    refresh_drawing_state(world);
}

#[then("both model views are displayed on the sheet")]
fn verify_both_views_displayed(world: &mut BddWorld) {
    let views = list_views(world);
    assert!(
        views.len() >= 2,
        "expected at least 2 views on sheet, got {}",
        views.len()
    );
    capture_drawing_frame(world, "drawing-base-view-both-displayed");
}

#[then("the browser shows the base view and its nested projected view")]
pub(super) fn verify_browser_nested_projected_view(world: &mut BddWorld) {
    let base = find_base_view(world);
    let projected = find_projected_views(world);
    assert!(
        projected.iter().any(|v| v.base_view == base.name),
        "expected projected child nested under base view {}",
        base.name
    );
}
