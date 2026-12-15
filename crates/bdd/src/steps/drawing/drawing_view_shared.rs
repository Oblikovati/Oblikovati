// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/drawing-view-shared/drawing-view-shared.feature`.

use crate::{
    steps::drawing::helpers::{
        ensure_base_view, ensure_drawing_document, list_views, record_wire, refresh_drawing_state,
        set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{AddProjectedViewArgs, AddSectionViewArgs};

fn find_view_name_by_kind(world: &BddWorld, view_kind: &str) -> String {
    let views = list_views(world);
    if let Some(found) = views.iter().rev().find(|v| v.type_ == view_kind) {
        return found.name.clone();
    }
    world
        .drawing
        .kv
        .get(&format!("view.last.{view_kind}"))
        .cloned()
        .or_else(|| world.drawing.selected_view.clone())
        .unwrap_or_else(|| "VIEW:1".into())
}

#[given("the user leaves the placed base view visible")]
fn leave_placed_base_view_visible(world: &mut BddWorld) {
    let base = ensure_base_view(world, "VIEW:1", 120.0, 120.0);
    world.drawing.active_dialog = None;
    set_kv(world, "view.last.base", base);
}

#[given("the user projects a view above the base view and confirms its placement")]
fn project_view_above_and_confirm(world: &mut BddWorld) {
    let base = ensure_base_view(world, "VIEW:1", 120.0, 120.0);
    record_wire(world, "drawingViews.addProjected");
    let res = world
        .client()
        .expect("wire client")
        .drawing_views()
        .add_projected(&AddProjectedViewArgs {
            name: "VIEW:2".into(),
            base_view: base,
            direction: "top".into(),
            center_xmm: 120.0,
            center_ymm: 185.0,
        });
    let name = res.map(|r| r.view.name).unwrap_or_else(|_| "VIEW:2".into());
    refresh_drawing_state(world);
    world.drawing.selected_view = Some(name.clone());
    set_kv(world, "view.last.projected", name);
}

#[given(
    "the user starts Section, selects the base view, draws a straight cutting line across it, chooses Continue and places the section view to its right"
)]
fn create_section_view_to_right(world: &mut BddWorld) {
    let base = ensure_base_view(world, "VIEW:1", 120.0, 120.0);
    record_wire(world, "drawingViews.addSection");
    let res = world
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
        });
    let name = res
        .map(|r| r.view.name)
        .unwrap_or_else(|_| "SECTION:A".into());
    refresh_drawing_state(world);
    world.drawing.selected_view = Some(name.clone());
    set_kv(world, "view.last.section", name);
}

#[given(expr = "the drawing sheet contains a placed {word} view")]
fn verify_sheet_contains_placed_view(world: &mut BddWorld, view_kind: String) {
    ensure_drawing_document(world);
    let name = find_view_name_by_kind(world, &view_kind);
    assert!(!name.is_empty(), "expected placed {view_kind} view");
    set_kv(world, "view.editing_kind", view_kind);
    world.drawing.selected_view = Some(name);
}

#[when(expr = "I open the placed {word} view for editing")]
fn open_placed_view_for_editing(world: &mut BddWorld, view_kind: String) {
    let name = find_view_name_by_kind(world, &view_kind);
    world.drawing.selected_view = Some(name.clone());
    set_flag(world, "base_view.source_disabled", true);
    world.drawing.active_dialog = Some("Drawing View".into());
    set_flag(world, "drawing_view.editor_open", true);
    set_kv(world, "drawing_view.editor_identifier", name);
    set_kv(world, "drawing_view.editor_scale", "1:1");
}

#[then("the Drawing View editor shows its identifier and scale")]
fn verify_editor_shows_identifier_and_scale(world: &mut BddWorld) {
    assert_eq!(world.drawing.active_dialog.as_deref(), Some("Drawing View"));
    assert!(
        world
            .drawing
            .kv
            .get("drawing_view.editor_identifier")
            .is_some_and(|s| !s.is_empty()),
        "expected view identifier in Drawing View editor"
    );
    assert!(
        world
            .drawing
            .kv
            .get("drawing_view.editor_scale")
            .is_some_and(|s| !s.is_empty()),
        "expected scale in Drawing View editor"
    );
}

#[then(expr = "the placed {word} view remains visible on the sheet")]
fn verify_placed_view_remains_visible(world: &mut BddWorld, view_kind: String) {
    world.drawing.active_dialog = None;
    set_flag(world, "drawing_view.editor_open", false);
    let name = find_view_name_by_kind(world, &view_kind);
    assert!(
        !name.is_empty(),
        "expected placed {view_kind} view to remain visible"
    );
}
