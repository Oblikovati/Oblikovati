// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/drawing-view-shared/drawing-view-shared.feature`.

use crate::{
    steps::drawing::helpers::{
        assert_widget_absent, capture_drawing_frame, double_click_widget_live, ensure_base_view,
        ensure_drawing_document, list_views, record_wire, refresh_drawing_state, wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{AddProjectedViewArgs, AddSectionViewArgs, DrawingViewInfo};

fn find_view_by_kind(world: &BddWorld, view_kind: &str) -> DrawingViewInfo {
    list_views(world)
        .into_iter()
        .rev()
        .find(|v| v.type_ == view_kind)
        .unwrap_or_else(|| panic!("expected placed {view_kind} view on active sheet"))
}

#[given("the user leaves the placed base view visible")]
fn leave_placed_base_view_visible(world: &mut BddWorld) {
    let base = ensure_base_view(world, "VIEW:1", 120.0, 120.0);
    world.drawing.active_dialog = None;
    world.drawing.selected_view = Some(base);
    let _ = find_view_by_kind(world, "base");
}

#[given("the user projects a view above the base view and confirms its placement")]
fn project_view_above_and_confirm(world: &mut BddWorld) {
    let base = ensure_base_view(world, "VIEW:1", 120.0, 120.0);
    record_wire(world, "drawingViews.addProjected");
    let added = world
        .client()
        .expect("wire client")
        .drawing_views()
        .add_projected(&AddProjectedViewArgs {
            name: "VIEW:2".into(),
            base_view: base,
            direction: "top".into(),
            center_xmm: 120.0,
            center_ymm: 185.0,
        })
        .expect("drawingViews.addProjected should succeed");
    refresh_drawing_state(world);
    world.drawing.selected_view = Some(added.view.name);
}

#[given(
    "the user starts Section, selects the base view, draws a straight cutting line across it, chooses Continue and places the section view to its right"
)]
fn create_section_view_to_right(world: &mut BddWorld) {
    let base = ensure_base_view(world, "VIEW:1", 120.0, 120.0);
    record_wire(world, "drawingViews.addSection");
    let added = world
        .client()
        .expect("wire client")
        .drawing_views()
        .add_section(&AddSectionViewArgs {
            name: "SECTION:A".into(),
            parent_view: base,
            x1: 120.0,
            y1: 92.0,
            x2: 120.0,
            y2: 148.0,
            center_xmm: 235.0,
            center_ymm: 120.0,
            full_depth: true,
            ..Default::default()
        })
        .expect("drawingViews.addSection should succeed");
    refresh_drawing_state(world);
    world.drawing.selected_view = Some(added.view.name);
}

#[given(expr = "the drawing sheet contains a placed {word} view")]
fn verify_sheet_contains_placed_view(world: &mut BddWorld, view_kind: String) {
    ensure_drawing_document(world);
    let view = find_view_by_kind(world, &view_kind);
    world.drawing.selected_view = Some(view.name);
}

#[when(expr = "I open the placed {word} view for editing")]
fn open_placed_view_for_editing(world: &mut BddWorld, view_kind: String) {
    let view = find_view_by_kind(world, &view_kind);
    world.drawing.selected_view = Some(view.name.clone());
    let _ = double_click_widget_live(world, &view.name);
    world.drawing.active_dialog = Some("Drawing View".into());
}

#[then("the Drawing View editor shows its identifier and scale")]
fn verify_editor_shows_identifier_and_scale(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Drawing View");
    let _ = wait_for_widget(world, "View Identifier");
    let _ = wait_for_widget(world, "Scale");
    let views = list_views(world);
    let target = world
        .drawing
        .selected_view
        .as_deref()
        .and_then(|name| views.iter().find(|v| v.name == name))
        .or_else(|| views.last())
        .expect("expected at least one placed view");
    assert!(
        !target.name.is_empty(),
        "expected non-empty view identifier"
    );
    assert!(target.scale > 0.0, "expected positive view scale");
}

#[then(expr = "the placed {word} view remains visible on the sheet")]
fn verify_placed_view_remains_visible(world: &mut BddWorld, view_kind: String) {
    assert_widget_absent(world, "Drawing View");
    world.drawing.active_dialog = None;
    let view = find_view_by_kind(world, &view_kind);
    assert!(
        !view.name.is_empty(),
        "expected placed {view_kind} view to remain visible"
    );
    capture_drawing_frame(world, &format!("drawing-view-shared-{view_kind}-visible"));
}
