// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland Cucumber step definitions for `features/drawing/base-view/base-view.feature`.
use super::*;
use cucumber::{given, then, when};
use oblikovati_api::types::DRAWING_VIEW_PROJECTED;
use oblikovati_gui::{GuiDocumentTemplate, GuiTemplateKind, GuiTemplateUnits};

mod edit_steps;
pub(super) mod helpers;
use helpers::*;

#[given("a disposable copy of `fixtures/cad/blank-drawing.odd` is open on its drawing sheet")]
fn open_blank_drawing(world: &mut ApplicationWorld) {
    let path = copy_fixture(world, "fixtures/cad/blank-drawing.odd");
    let id = oblikovati_api::client::Client::new(world.app().owner.document_host())
        .documents()
        .open(&oblikovati_api::wire::OpenDocumentArgs {
            full_document_name: path.to_string_lossy().into_owned(),
            ..Default::default()
        })
        .expect("open blank drawing")
        .id;
    world.other_document = Some(id);
    world.pump(Vec::new());
    world.expect_text("Base View");
}

#[given("the user creates a new unsaved metric part with a rectangular extrusion and activates it")]
fn create_unsaved_metric_part(world: &mut ApplicationWorld) {
    world
        .app()
        .owner
        .create_document_template(GuiDocumentTemplate {
            kind: GuiTemplateKind::Part,
            units: GuiTemplateUnits::Metric,
        })
        .expect("create metric part");
    let part = world
        .app()
        .owner
        .documents()
        .workspace()
        .active_document()
        .expect("active part");
    world.parts.push(part);
    world.pump(Vec::new());
}

#[given("the user returns to the drawing sheet without saving the part")]
fn return_to_drawing_sheet(world: &mut ApplicationWorld) {
    let drawing = world.other_document.expect("open drawing");
    oblikovati_api::client::Client::new(world.app().owner.document_host())
        .documents()
        .activate(&oblikovati_api::wire::ActivateDocumentArgs { id: drawing })
        .expect("activate drawing");
    world.pump(Vec::new());
}

#[given("the selected source model has never been saved")]
fn verify_source_unsaved(world: &mut ApplicationWorld) {
    let part = *world.parts.last().expect("unsaved part");
    let state = world.app().owner.gui_command_state().expect("gui state");
    assert!(
        state
            .document_storage
            .get(&part)
            .and_then(|s| s.path.as_deref())
            .is_none(),
        "expected part {part} to be unsaved"
    );
}

#[when("I start Base View")]
fn start_base_view(world: &mut ApplicationWorld) {
    click_text_wayland(world, "Base View");
}

#[then("the software warns that the source document must be saved before placing a view")]
fn verify_unsaved_warning(world: &mut ApplicationWorld) {
    assert!(
        window_geometry("Save Source Document").is_some(),
        "expected Save Source Document warning modal"
    );
    world.expect_text("must be saved before placing");
    world.expect_text("drawing view");
}

#[then("the warning offers to save the source or cancel")]
fn verify_unsaved_warning_buttons(world: &mut ApplicationWorld) {
    world.expect_text("Save");
    world.expect_text("Cancel");
}

#[given(expr = "the saved native model `{word}` is available")]
fn saved_native_model_available(world: &mut ApplicationWorld, relative: String) {
    let path = copy_fixture(world, &relative);
    assert!(path.exists(), "expected fixture at {path:?}");
    world.saved_path = Some(path);
}

#[given("a saved native model with visible geometry is available")]
fn saved_native_model_ready(world: &mut ApplicationWorld) {
    assert!(
        world.saved_path.as_ref().is_some_and(|p| p.exists()),
        "expected saved native model path"
    );
}

#[when("I start Base View and browse to the saved model")]
fn when_start_base_view_and_browse(world: &mut ApplicationWorld) {
    start_base_view_and_browse(world);
}

#[given("the user starts Base View and selects that model as the source")]
fn given_start_base_view_and_select(world: &mut ApplicationWorld) {
    start_base_view_and_browse(world);
}

#[given("a saved model is selected in the Drawing View form")]
fn verify_drawing_view_open_with_model(_world: &mut ApplicationWorld) {
    assert!(
        window_geometry("Drawing View").is_some(),
        "expected Drawing View form open"
    );
}

#[then("the Drawing View form shows the selected source")]
pub(super) fn verify_form_shows_source(world: &mut ApplicationWorld) {
    assert!(window_geometry("Drawing View").is_some());
    let file_name = world
        .saved_path
        .as_ref()
        .and_then(|p| p.file_name())
        .and_then(|s| s.to_str())
        .expect("saved file name")
        .to_owned();
    world.expect_text(&file_name);
}

#[then("a front-oriented model preview appears on the sheet")]
#[given("a front view preview is visible on the drawing sheet")]
fn verify_front_preview(world: &mut ApplicationWorld) {
    let proj = active_projection(world);
    assert!(
        proj.lines.iter().any(|line| line.preview),
        "expected live preview lines on the drawing sheet"
    );
}

#[then("the preview has a highlighted boundary and directional markers")]
fn verify_preview_boundary_and_markers(world: &mut ApplicationWorld) {
    let proj = active_projection(world);
    let [min, max] = proj
        .preview_bounds_mm
        .expect("expected preview_bounds_mm for highlighted boundary and directional markers");
    assert!(max[0] > min[0] && max[1] > min[1]);
}

#[then("the form shows a view identifier and scale")]
pub(super) fn verify_form_identifier_and_scale(world: &mut ApplicationWorld) {
    world.expect_text("View Identifier");
    world.expect_text("Scale");
    world.expect_text("1:1");
}

#[when("I inspect the Component tab")]
fn inspect_component_tab(world: &mut ApplicationWorld) {
    click_label_in_window(world, "Drawing View", "Component");
}

#[then("it shows model and design representations, view style, identifier and scale")]
fn verify_component_tab_controls(world: &mut ApplicationWorld) {
    world.expect_text("Model State");
    world.expect_text("Design View");
    world.expect_text("Style");
    world.expect_text("View Identifier");
    world.expect_text("Scale");
}

#[when("I open Display Options")]
fn open_display_options_tab(world: &mut ApplicationWorld) {
    click_label_in_window(world, "Drawing View", "Display Options");
}

#[then("it shows Thread Feature, Tangent Edges, Interference Edges and View Justification")]
fn verify_display_options_controls(world: &mut ApplicationWorld) {
    world.expect_text("Thread Feature");
    world.expect_text("Tangent Edges");
    world.expect_text("Interference Edges");
    world.expect_text("View Justification");
}

#[when("I open Recovery Options")]
fn open_recovery_options_tab(world: &mut ApplicationWorld) {
    click_label_in_window(world, "Drawing View", "Recovery Options");
}

#[then("it offers surface bodies, mesh bodies, work features and model dimensions")]
fn verify_recovery_options_controls(world: &mut ApplicationWorld) {
    world.expect_text("Include Surface Bodies");
    world.expect_text("Include Mesh Bodies");
    world.expect_text("Include Work Features");
    world.expect_text("Include Model Dimensions");
}

#[when("I click on the sheet below the front preview")]
fn click_below_front_preview(world: &mut ApplicationWorld) {
    let before = active_projection(world)
        .lines
        .iter()
        .filter(|l| l.preview)
        .count();
    world.observed_counts.push(before);
    place_projected_below(world);
}

#[then("an aligned orthographic preview appears below the base preview")]
fn verify_projected_preview(world: &mut ApplicationWorld) {
    let before = world.observed_counts.pop().unwrap_or(0);
    let after = active_projection(world)
        .lines
        .iter()
        .filter(|l| l.preview)
        .count();
    assert!(
        after > before,
        "expected projected preview lines ({after}) to exceed base preview lines ({before})"
    );
}

#[when("I confirm the Drawing View form")]
fn confirm_drawing_view_form(world: &mut ApplicationWorld) {
    click_label_in_window(world, "Drawing View", "OK");
    world.pump(Vec::new());
}

#[then("both model views are displayed on the sheet")]
fn verify_both_views_displayed(world: &mut ApplicationWorld) {
    assert_eq!(count_views(world), (1, 1));
    let proj = active_projection(world);
    assert!(proj.view_bounds_mm.len() >= 2);
}

#[then("the browser shows the base view and its nested projected view")]
pub(super) fn verify_browser_nested_projected_view(world: &mut ApplicationWorld) {
    world.expect_text("VIEW:1");
    world.expect_text("VIEW:2");
    let (_, drawing) = active_drawing(world);
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    let child = sheet
        .views
        .iter()
        .find(|v| v.kind == DRAWING_VIEW_PROJECTED)
        .expect("projected child");
    assert_eq!(child.parent_view.as_deref(), Some("VIEW:1"));
}
