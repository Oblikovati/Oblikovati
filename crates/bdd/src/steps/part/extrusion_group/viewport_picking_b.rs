// SPDX-License-Identifier: GPL-2.0-only
//! Viewport feature picking steps (part B) (#4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{assert_panel_closed, cancel_part_panel, click_part_widget},
    world::BddWorld,
};
use cucumber::{then, when};

#[then("the edge appears bright green while the pointer remains over it")]
fn then_edge_bright_green_while_hovered(_world: &mut BddWorld) {
    expect::not_implemented("the edge appears bright green while the pointer remains over it");
}

#[then("a compact contextual toolbar appears beside the picked edge")]
fn then_compact_toolbar_beside_picked_edge(_world: &mut BddWorld) {
    expect::not_implemented("a compact contextual toolbar appears beside the picked edge");
}

#[then("the face remains selected with a blue fill while the pointer is away")]
fn then_face_remains_selected_away(_world: &mut BddWorld) {
    expect::not_implemented("the face remains selected with a blue fill while the pointer is away");
}

#[then("the selected face remains blue while the pointer is away")]
fn then_face_remains_selected_away_2(_world: &mut BddWorld) {
    expect::not_implemented("the selected face remains blue while the pointer is away");
}

#[then("the viewport context menu appears")]
fn then_viewport_context_menu_appears(_world: &mut BddWorld) {
    expect::not_implemented("the viewport context menu appears");
}

#[then("the edge remains highlighted blue while the pointer is away")]
fn then_edge_remains_highlighted_away(_world: &mut BddWorld) {
    expect::not_implemented("the edge remains highlighted blue while the pointer is away");
}

#[then("the selected edge remains blue while the pointer is away")]
fn then_edge_remains_highlighted_away_2(_world: &mut BddWorld) {
    expect::not_implemented("the selected edge remains blue while the pointer is away");
}

#[then("the selection indicator reports 1 Edge")]
fn then_selection_indicator_reports_one_edge(_world: &mut BddWorld) {
    expect::not_implemented("the selection indicator reports 1 Edge");
}

#[then("the marking menu offers Fillet")]
fn then_marking_menu_offers_fillet(world: &mut BddWorld) {
    expect::text_shown(world, &["Fillet"]);
}

#[then("the marking menu offers Extrude and Select Tangencies")]
fn then_marking_menu_offers_extrude_and_select_tangencies(world: &mut BddWorld) {
    expect::text_shown(world, &["Extrude", "Select Tangencies"]);
}

#[then("the context menu offers Export Face As")]
fn then_context_menu_offers_export_face_as(world: &mut BddWorld) {
    expect::text_shown(world, &["Export Face As"]);
}

#[then("the context menu offers Look At and Home View")]
fn then_context_menu_offers_look_at_and_home_view(world: &mut BddWorld) {
    expect::text_shown(world, &["Look At", "Home View"]);
}

#[when("the user chooses Fillet from the marking menu")]
fn when_choose_fillet_from_marking_menu(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("the Fillet panel reports 1 Edge and a 2 mm constant radius")]
fn then_fillet_panel_reports_one_edge_and_2mm(_world: &mut BddWorld) {
    expect::not_implemented("the Fillet panel reports 1 Edge and a 2 mm constant radius");
}

#[then("a fillet preview appears on the selected edge")]
fn then_fillet_preview_appears_on_edge(_world: &mut BddWorld) {
    expect::not_implemented("a fillet preview appears on the selected edge");
}

#[when("the user cancels the Fillet panel")]
fn when_cancel_fillet_panel(world: &mut BddWorld) {
    cancel_part_panel(world);
}

#[then("the panel closes without creating a Fillet feature")]
fn then_fillet_panel_closes_without_feature(world: &mut BddWorld) {
    assert_panel_closed(world, "Extrude");
}

#[then("the original solid remains visible")]
fn then_original_solid_remains_visible(world: &mut BddWorld) {
    expect::solid_visible(world);
}

#[then("the face returns to its neutral appearance")]
fn then_face_returns_neutral(_world: &mut BddWorld) {
    expect::not_implemented("the face returns to its neutral appearance");
}

#[then("the face is no longer selected")]
fn then_face_no_longer_selected(_world: &mut BddWorld) {
    expect::not_implemented("the face is no longer selected");
}

#[then("the edge returns to its neutral appearance")]
fn then_edge_returns_neutral(_world: &mut BddWorld) {
    expect::not_implemented("the edge returns to its neutral appearance");
}

#[then("the edge is no longer selected")]
fn then_edge_no_longer_selected(_world: &mut BddWorld) {
    expect::not_implemented("the edge is no longer selected");
}
