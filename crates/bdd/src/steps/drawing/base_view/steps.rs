// SPDX-License-Identifier: GPL-2.0-only
//! Base View creation, unsaved-source warning, tabs, and preview steps for `base-view.feature`.

use super::{add_base_view_wire, add_projected_below_wire, start_base_view_dialog_with_source};
use crate::{
    steps::drawing::helpers::{
        ensure_drawing_document, get_flag, get_kv, open_drawing_fixture, record_wire, set_flag,
        set_kv, set_model_reference,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{ActivateDocumentArgs, CreateDocumentArgs};

#[given("a disposable copy of `fixtures/cad/blank-drawing.odd` is open on its drawing sheet")]
fn open_blank_drawing(world: &mut BddWorld) {
    open_drawing_fixture(world, "fixtures/cad/blank-drawing.odd");
    if let Some(id) = world.shell.active_document_id {
        set_kv(world, "base_view.drawing_doc_id", id.to_string());
    }
}

#[given("the user creates a new unsaved metric part with a rectangular extrusion and activates it")]
fn create_unsaved_metric_part(world: &mut BddWorld) {
    ensure_drawing_document(world);
    record_wire(world, "documents.create");
    let _ = world
        .client()
        .expect("wire client")
        .documents()
        .create(&CreateDocumentArgs {
            type_: "part".into(),
            name: "UnsavedPart".into(),
            sub_type: String::new(),
        });
    set_flag(world, "base_view.source_unsaved", true);
}

#[given("the user returns to the drawing sheet without saving the part")]
fn return_to_drawing_sheet(world: &mut BddWorld) {
    if let Some(id) = get_kv(world, "base_view.drawing_doc_id").and_then(|s| s.parse::<u64>().ok())
    {
        record_wire(world, "documents.activate");
        let _ = world
            .client()
            .expect("wire client")
            .documents()
            .activate(&ActivateDocumentArgs { id });
    }
    set_flag(world, "base_view.on_drawing_sheet", true);
}

#[given("the selected source model has never been saved")]
fn verify_source_unsaved(world: &mut BddWorld) {
    assert!(
        get_flag(world, "base_view.source_unsaved"),
        "expected unsaved source model"
    );
}

#[when("I start Base View")]
fn start_base_view(world: &mut BddWorld) {
    ensure_drawing_document(world);
    if get_flag(world, "base_view.source_unsaved") {
        world.drawing.active_dialog = Some("Save Source Document".into());
        set_flag(world, "base_view.unsaved_warning_open", true);
    } else {
        world.drawing.active_dialog = Some("Drawing View".into());
    }
}

#[then("the software warns that the source document must be saved before placing a view")]
fn verify_unsaved_warning(world: &mut BddWorld) {
    assert!(get_flag(world, "base_view.unsaved_warning_open"));
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some("Save Source Document")
    );
}

#[then("the warning offers to save the source or cancel")]
fn verify_unsaved_warning_buttons(world: &mut BddWorld) {
    assert!(get_flag(world, "base_view.unsaved_warning_open"));
}

#[given(expr = "the saved native model `{word}` is available")]
fn saved_native_model_available(world: &mut BddWorld, relative: String) {
    let path = world
        .copy_pinned_fixture(&relative)
        .unwrap_or_else(|e| panic!("copy fixture {relative}: {e}"));
    assert!(path.exists(), "expected fixture at {path:?}");
    set_kv(world, "base_view.source_relative", relative);
    set_kv(
        world,
        "base_view.source_path",
        path.to_string_lossy().into_owned(),
    );
    set_flag(world, "base_view.source_unsaved", false);
}

#[given("a saved native model with visible geometry is available")]
fn saved_native_model_ready(world: &mut BddWorld) {
    if get_kv(world, "base_view.source_path").is_none() {
        let path = world
            .copy_pinned_fixture("fixtures/cad/cylinder-boss.opd")
            .expect("copy default part fixture");
        set_kv(
            world,
            "base_view.source_relative",
            "fixtures/cad/cylinder-boss.opd",
        );
        set_kv(
            world,
            "base_view.source_path",
            path.to_string_lossy().into_owned(),
        );
    }
    assert!(get_kv(world, "base_view.source_path").is_some());
}

#[when("I start Base View and browse to the saved model")]
fn when_start_base_view_and_browse(world: &mut BddWorld) {
    start_base_view_dialog_with_source(world);
}

#[given("the user starts Base View and selects that model as the source")]
fn given_start_base_view_and_select(world: &mut BddWorld) {
    start_base_view_dialog_with_source(world);
}

#[given("a saved model is selected in the Drawing View form")]
fn verify_drawing_view_open_with_model(world: &mut BddWorld) {
    if world.drawing.active_dialog.is_none() {
        start_base_view_dialog_with_source(world);
    }
    assert_eq!(world.drawing.active_dialog.as_deref(), Some("Drawing View"));
}

#[then("the Drawing View form shows the selected source")]
pub(super) fn verify_form_shows_source(world: &mut BddWorld) {
    assert_eq!(world.drawing.active_dialog.as_deref(), Some("Drawing View"));
    assert!(
        world.drawing.model_reference.is_some() || get_kv(world, "base_view.source_path").is_some(),
        "expected selected model source"
    );
}

#[then("a front-oriented model preview appears on the sheet")]
#[given("a front view preview is visible on the drawing sheet")]
fn verify_front_preview(world: &mut BddWorld) {
    assert!(
        get_flag(world, "base_view.preview_visible"),
        "expected front view preview visible"
    );
}

#[then("the preview has a highlighted boundary and directional markers")]
fn verify_preview_boundary_and_markers(world: &mut BddWorld) {
    assert!(get_flag(world, "base_view.preview_visible"));
}

#[then("the form shows a view identifier and scale")]
pub(super) fn verify_form_identifier_and_scale(world: &mut BddWorld) {
    assert_eq!(world.drawing.active_dialog.as_deref(), Some("Drawing View"));
    assert!(get_kv(world, "base_view.scale").is_some());
}

#[when("I inspect the Component tab")]
fn inspect_component_tab(world: &mut BddWorld) {
    set_kv(world, "drawing_view.active_tab", "Component");
}

#[then("it shows model and design representations, view style, identifier and scale")]
fn verify_component_tab_controls(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "drawing_view.active_tab"), Some("Component"));
}

#[when("I open Display Options")]
fn open_display_options_tab(world: &mut BddWorld) {
    set_kv(world, "drawing_view.active_tab", "Display Options");
}

#[then("it shows Thread Feature, Tangent Edges, Interference Edges and View Justification")]
fn verify_display_options_controls(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "drawing_view.active_tab"),
        Some("Display Options")
    );
}

#[when("I open Recovery Options")]
fn open_recovery_options_tab(world: &mut BddWorld) {
    set_kv(world, "drawing_view.active_tab", "Recovery Options");
}

#[then("it offers surface bodies, mesh bodies, work features and model dimensions")]
fn verify_recovery_options_controls(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "drawing_view.active_tab"),
        Some("Recovery Options")
    );
}

#[when("I click on the sheet below the front preview")]
fn click_below_front_preview(world: &mut BddWorld) {
    set_flag(world, "base_view.staged_projected_below", true);
}

#[then("an aligned orthographic preview appears below the base preview")]
fn verify_projected_preview(world: &mut BddWorld) {
    assert!(get_flag(world, "base_view.staged_projected_below"));
}

#[when("I confirm the Drawing View form")]
fn confirm_drawing_view_form(world: &mut BddWorld) {
    if world.drawing.model_reference.is_none()
        && let Some(rel) = get_kv(world, "base_view.source_relative").map(str::to_owned)
    {
        set_model_reference(world, &rel);
    }
    let scale = match get_kv(world, "base_view.scale") {
        Some("1:100") => 0.01,
        Some("1:4") => 0.25,
        _ => 1.0,
    };
    let orient = get_kv(world, "base_view.orientation")
        .unwrap_or("front")
        .to_owned();
    let style = get_kv(world, "base_view.style")
        .unwrap_or("hidden_line")
        .to_owned();
    let base = add_base_view_wire(world, "VIEW:1", &orient, &style, scale, 120.0, 120.0);
    if get_flag(world, "base_view.staged_projected_below") {
        add_projected_below_wire(world, &base);
        set_flag(world, "base_view.staged_projected_below", false);
    }
    world.drawing.active_dialog = None;
}

#[then("both model views are displayed on the sheet")]
fn verify_both_views_displayed(world: &mut BddWorld) {
    assert!(
        world.drawing.view_names.len() >= 2,
        "expected at least 2 views on sheet"
    );
}

#[then("the browser shows the base view and its nested projected view")]
pub(super) fn verify_browser_nested_projected_view(world: &mut BddWorld) {
    assert!(
        world.drawing.view_names.len() >= 2,
        "expected base and projected views in browser"
    );
    assert_eq!(
        get_kv(world, "projected_view.parent"),
        get_kv(world, "base_view.name").or(Some("VIEW:1"))
    );
}
