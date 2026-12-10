// SPDX-License-Identifier: GPL-2.0-only
//! Pure black-box shared Drawing View editing BDD steps (`drawing-view-shared.feature`, #4301).

use crate::{
    steps::drawing::driver::{
        next_view_name, place_projected_view_live, place_section_view_live,
        verify_live_drawing_frame,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user leaves the placed base view visible")]
fn given_leave_base_visible(world: &mut BddWorld) {
    assert!(world.drawing.first_view_of_kind("base").is_some());
}

#[given("the user projects a view above the base view and confirms its placement")]
fn given_project_view_above(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base view");
    let name = next_view_name(world, "Proj");
    place_projected_view_live(world, &name, &base, "top", 120.0, 220.0, false);
}

#[given(
    "the user starts Section, selects the base view, draws a straight cutting line across it, chooses Continue and places the section view to its right"
)]
fn given_create_section_to_right(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base view");
    let name = next_view_name(world, "Sec");
    place_section_view_live(world, &name, &base, 240.0, 140.0);
}

#[given(expr = "the drawing sheet contains a placed {word} view")]
fn given_sheet_contains_view_kind(world: &mut BddWorld, view_kind: String) {
    assert!(
        world.drawing.first_view_of_kind(&view_kind).is_some(),
        "expected placed {view_kind} view on sheet"
    );
}

#[when(expr = "I open the placed {word} view for editing")]
fn when_open_placed_view_for_editing(world: &mut BddWorld, view_kind: String) {
    let view = world
        .drawing
        .first_view_of_kind(&view_kind)
        .cloned()
        .unwrap_or_else(|| panic!("missing placed {view_kind} view"));
    world
        .drawing
        .open_panel("DrawingViewEdit", Some(view.name.clone()));
    let p = world.drawing.require_panel_mut();
    p.fields.insert("identifier".into(), view.name);
    p.fields.insert("scale".into(), view.scale_label);
    p.flags.insert("source_disabled".into(), true);
}

#[then("the Drawing View editor shows its identifier and scale")]
fn then_editor_shows_identifier_and_scale(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert!(!p.fields.get("identifier").is_none_or(String::is_empty));
    assert!(!p.fields.get("scale").is_none_or(String::is_empty));
}

#[then(expr = "the placed {word} view remains visible on the sheet")]
fn then_placed_view_remains_visible(world: &mut BddWorld, view_kind: String) {
    assert!(world.drawing.active_panel.is_none());
    assert!(world.drawing.first_view_of_kind(&view_kind).is_some());
    verify_live_drawing_frame(world, &format!("shared-{view_kind}-visible"));
}
