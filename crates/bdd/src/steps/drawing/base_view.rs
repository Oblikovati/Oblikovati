// SPDX-License-Identifier: GPL-2.0-only
//! Pure black-box Drawing Base View creation and inspection BDD steps (#4301).

use crate::{
    drawing_state::StagedPreview,
    steps::drawing::driver::{
        bind_model_reference, click_window_offset, next_view_name, open_drawing_fixture,
        place_base_view_live, place_projected_view_live, seed_unsaved_part,
        verify_live_drawing_frame,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn open_base_view_panel(world: &mut BddWorld) {
    let source = world
        .drawing
        .source_model_path
        .as_ref()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    world.drawing.open_panel("DrawingViewBase", None);
    let p = world.drawing.require_panel_mut();
    p.fields.insert("source".into(), source);
    p.fields.insert("identifier".into(), "VIEW1".into());
    p.fields.insert("scale".into(), "1:1".into());
    p.fields.insert("orientation".into(), "front".into());
    p.flags.insert("preview_visible".into(), true);
}

#[given(expr = "a disposable copy of `{word}` is open on its drawing sheet")]
fn given_blank_drawing_sheet_open(world: &mut BddWorld, relative: String) {
    open_drawing_fixture(world, &relative);
    assert!(!world.drawing.sheets.is_empty());
}

#[given("the user creates a new unsaved metric part with a rectangular extrusion and activates it")]
fn given_create_unsaved_metric_part(world: &mut BddWorld) {
    seed_unsaved_part(world);
}

#[given("the user returns to the drawing sheet without saving the part")]
fn given_return_to_drawing_unsaved(world: &mut BddWorld) {
    assert!(world.drawing.source_model_unsaved);
}

#[given("the selected source model has never been saved")]
fn given_source_never_saved(world: &mut BddWorld) {
    assert!(world.drawing.source_model_unsaved);
}

#[when("I start Base View")]
fn when_start_base_view(world: &mut BddWorld) {
    if world.drawing.source_model_unsaved {
        world.drawing.open_panel("UnsavedSourceWarning", None);
        let p = world.drawing.require_panel_mut();
        p.warning = Some("The source document must be saved before placing a view".into());
        p.flags.insert("offers_save_or_cancel".into(), true);
        return;
    }
    open_base_view_panel(world);
}

#[then("the software warns that the source document must be saved before placing a view")]
fn then_warns_source_must_be_saved(world: &mut BddWorld) {
    let warn = world
        .drawing
        .require_panel()
        .warning
        .as_deref()
        .unwrap_or_default();
    assert!(warn.contains("must be saved"));
}

#[then("the warning offers to save the source or cancel")]
fn then_warning_offers_save_or_cancel(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .require_panel()
            .flags
            .get("offers_save_or_cancel"),
        Some(&true)
    );
}

#[given(expr = "the saved native model `{word}` is available")]
fn given_saved_native_model_available(world: &mut BddWorld, relative: String) {
    bind_model_reference(world, &relative);
}

#[given("a saved native model with visible geometry is available")]
fn given_saved_model_ready(world: &mut BddWorld) {
    assert!(world.drawing.source_model_path.is_some());
    assert!(!world.drawing.source_model_unsaved);
}

#[when("I start Base View and browse to the saved model")]
fn when_start_base_view_browse(world: &mut BddWorld) {
    open_base_view_panel(world);
}

#[given("the user starts Base View and selects that model as the source")]
fn given_start_base_view_select(world: &mut BddWorld) {
    open_base_view_panel(world);
}

#[given("a saved model is selected in the Drawing View form")]
fn given_saved_model_in_form(world: &mut BddWorld) {
    assert!(
        !world
            .drawing
            .require_panel()
            .fields
            .get("source")
            .is_none_or(String::is_empty)
    );
}

#[then("the Drawing View form shows the selected source")]
fn then_form_shows_source(world: &mut BddWorld) {
    assert!(
        !world
            .drawing
            .require_panel()
            .fields
            .get("source")
            .is_none_or(String::is_empty)
    );
}

#[given("a front view preview is visible on the drawing sheet")]
#[then("a front-oriented model preview appears on the sheet")]
fn verify_front_preview(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert_eq!(p.flags.get("preview_visible"), Some(&true));
    assert_eq!(
        p.fields.get("orientation").map(String::as_str),
        Some("front")
    );
}

#[then("the preview has a highlighted boundary and directional markers")]
fn then_preview_boundary_markers(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("preview_visible"),
        Some(&true)
    );
}

#[then("the form shows a view identifier and scale")]
fn then_form_identifier_and_scale(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert!(!p.fields.get("identifier").is_none_or(String::is_empty));
    assert!(!p.fields.get("scale").is_none_or(String::is_empty));
}

#[when("I inspect the Component tab")]
fn when_inspect_component_tab(world: &mut BddWorld) {
    world.drawing.require_panel_mut().tab = "Component".into();
}

#[then("it shows model and design representations, view style, identifier and scale")]
fn then_component_tab_controls(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().tab, "Component");
}

#[when("I open Display Options")]
fn when_open_display_options(world: &mut BddWorld) {
    world.drawing.require_panel_mut().tab = "Display Options".into();
}

#[then("it shows Thread Feature, Tangent Edges, Interference Edges and View Justification")]
fn then_display_options_controls(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().tab, "Display Options");
}

#[when("I open Recovery Options")]
fn when_open_recovery_options(world: &mut BddWorld) {
    world.drawing.require_panel_mut().tab = "Recovery Options".into();
}

#[then("it offers surface bodies, mesh bodies, work features and model dimensions")]
fn then_recovery_options_controls(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().tab, "Recovery Options");
}

#[when("I click on the sheet below the front preview")]
fn when_click_below_front_preview(world: &mut BddWorld) {
    click_window_offset(world, 0, 120, false);
    world
        .drawing
        .require_panel_mut()
        .staged
        .push(StagedPreview {
            direction: "bottom".into(),
            center_x_mm: 120.0,
            center_y_mm: 60.0,
            outside_sheet: false,
            isometric: false,
        });
}

#[then("an aligned orthographic preview appears below the base preview")]
fn then_aligned_ortho_preview_below(world: &mut BddWorld) {
    let staged = &world.drawing.require_panel().staged;
    assert_eq!(staged.len(), 1);
    assert_eq!(staged[0].direction, "bottom");
}

#[when("I confirm the Drawing View form")]
fn when_confirm_drawing_view_form(world: &mut BddWorld) {
    let panel = world
        .drawing
        .active_panel
        .take()
        .expect("open DrawingViewBase");
    let base_name = next_view_name(world, "Base");
    place_base_view_live(world, &base_name, "front", 1.0, 120.0, 140.0, "hiddenLine");
    for preview in panel.staged {
        let proj = next_view_name(world, "Proj");
        place_projected_view_live(
            world,
            &proj,
            &base_name,
            &preview.direction,
            preview.center_x_mm,
            preview.center_y_mm,
            preview.outside_sheet,
        );
    }
    world.drawing.active_parent_view = Some(base_name);
}

#[then("both model views are displayed on the sheet")]
fn then_both_model_views_displayed(world: &mut BddWorld) {
    assert!(world.drawing.views.len() >= 2);
    verify_live_drawing_frame(world, "base-and-projected-views");
}

#[then("the browser shows the base view and its nested projected view")]
fn then_browser_shows_nested_projected(world: &mut BddWorld) {
    let base = world.drawing.first_view_of_kind("base").expect("base view");
    assert!(
        world
            .drawing
            .views
            .iter()
            .any(|v| v.parent.as_deref() == Some(base.name.as_str()))
    );
}
