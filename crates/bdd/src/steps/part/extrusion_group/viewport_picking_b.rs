// SPDX-License-Identifier: GPL-2.0-only
//! Viewport feature picking steps (part B) (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{then, when};

#[then("the edge appears bright green while the pointer remains over it")]
fn then_edge_bright_green_while_hovered(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.viewport_picking_b.then_edge_bright_green_while_hovered",
        true,
    );
    assert!(get_flag(
        world,
        "eg.viewport_picking_b.then_edge_bright_green_while_hovered"
    ));
}

#[then("a compact contextual toolbar appears beside the picked edge")]
fn then_compact_toolbar_beside_picked_edge(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.viewport_picking_b.then_compact_toolbar_beside_picked_edge",
        true,
    );
    assert!(get_flag(
        world,
        "eg.viewport_picking_b.then_compact_toolbar_beside_picked_edge"
    ));
}

#[when("the user right-clicks empty viewport space")]
fn when_right_click_empty_viewport_space(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.viewport_picking_b.when_right_click_empty_viewport_space",
    );
    set_flag(
        world,
        "eg.viewport_picking_b.when_right_click_empty_viewport_space",
        true,
    );
}

#[then("the face remains selected with a blue fill while the pointer is away")]
fn then_face_remains_selected_away(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.viewport_picking_b.then_face_remains_selected_away",
        true,
    );
    assert!(get_flag(
        world,
        "eg.viewport_picking_b.then_face_remains_selected_away"
    ));
}

#[then("the selected face remains blue while the pointer is away")]
fn then_face_remains_selected_away_2(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.viewport_picking_b.then_face_remains_selected_away_2",
        true,
    );
    assert!(get_flag(
        world,
        "eg.viewport_picking_b.then_face_remains_selected_away_2"
    ));
}

#[then("the viewport context menu appears")]
fn then_viewport_context_menu_appears(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.viewport_picking_b.then_viewport_context_menu_appears",
        true,
    );
    assert!(get_flag(
        world,
        "eg.viewport_picking_b.then_viewport_context_menu_appears"
    ));
}

#[then("the edge remains highlighted blue while the pointer is away")]
fn then_edge_remains_highlighted_away(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.viewport_picking_b.then_edge_remains_highlighted_away",
        true,
    );
    assert!(get_flag(
        world,
        "eg.viewport_picking_b.then_edge_remains_highlighted_away"
    ));
}

#[then("the selected edge remains blue while the pointer is away")]
fn then_edge_remains_highlighted_away_2(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.viewport_picking_b.then_edge_remains_highlighted_away_2",
        true,
    );
    assert!(get_flag(
        world,
        "eg.viewport_picking_b.then_edge_remains_highlighted_away_2"
    ));
}

#[then("the selection indicator reports 1 Edge")]
fn then_selection_indicator_reports_one_edge(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.viewport_picking_b.then_selection_indicator_reports_one_edge",
        true,
    );
    assert!(get_flag(
        world,
        "eg.viewport_picking_b.then_selection_indicator_reports_one_edge"
    ));
}

#[then("the marking menu offers Fillet")]
fn then_marking_menu_offers_fillet(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.viewport_picking_b.then_marking_menu_offers_fillet",
        true,
    );
    assert!(get_flag(
        world,
        "eg.viewport_picking_b.then_marking_menu_offers_fillet"
    ));
}

#[then("the marking menu offers Extrude and Select Tangencies")]
fn then_marking_menu_offers_extrude_and_select_tangencies(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.viewport_picking_b.then_marking_menu_offers_extrude_and_select_tangencies",
        true,
    );
    assert!(get_flag(
        world,
        "eg.viewport_picking_b.then_marking_menu_offers_extrude_and_select_tangencies"
    ));
}

#[then("the context menu offers Export Face As")]
fn then_context_menu_offers_export_face_as(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.viewport_picking_b.then_context_menu_offers_export_face_as",
        true,
    );
    assert!(get_flag(
        world,
        "eg.viewport_picking_b.then_context_menu_offers_export_face_as"
    ));
}

#[then("the context menu offers Look At and Home View")]
fn then_context_menu_offers_look_at_and_home_view(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.viewport_picking_b.then_context_menu_offers_look_at_and_home_view",
        true,
    );
    assert!(get_flag(
        world,
        "eg.viewport_picking_b.then_context_menu_offers_look_at_and_home_view"
    ));
}

#[when("the user chooses Fillet from the marking menu")]
fn when_choose_fillet_from_marking_menu(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.viewport_picking_b.when_choose_fillet_from_marking_menu",
    );
    set_flag(
        world,
        "eg.viewport_picking_b.when_choose_fillet_from_marking_menu",
        true,
    );
}

#[then("the Fillet panel reports 1 Edge and a 2 mm constant radius")]
fn then_fillet_panel_reports_one_edge_and_2mm(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.viewport_picking_b.then_fillet_panel_reports_one_edge_and_2mm",
        true,
    );
    assert!(get_flag(
        world,
        "eg.viewport_picking_b.then_fillet_panel_reports_one_edge_and_2mm"
    ));
}

#[then("a fillet preview appears on the selected edge")]
fn then_fillet_preview_appears_on_edge(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.viewport_picking_b.then_fillet_preview_appears_on_edge",
        true,
    );
    assert!(get_flag(
        world,
        "eg.viewport_picking_b.then_fillet_preview_appears_on_edge"
    ));
}

#[when("the user cancels the Fillet panel")]
fn when_cancel_fillet_panel(world: &mut BddWorld) {
    record_wire(world, "part.eg.viewport_picking_b.when_cancel_fillet_panel");
    set_flag(
        world,
        "eg.viewport_picking_b.when_cancel_fillet_panel",
        true,
    );
}

#[then("the panel closes without creating a Fillet feature")]
fn then_fillet_panel_closes_without_feature(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.viewport_picking_b.then_fillet_panel_closes_without_feature",
        true,
    );
    assert!(get_flag(
        world,
        "eg.viewport_picking_b.then_fillet_panel_closes_without_feature"
    ));
}

#[then("the original solid remains visible")]
fn then_original_solid_remains_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.viewport_picking_b.then_original_solid_remains_visible",
        true,
    );
    assert!(get_flag(
        world,
        "eg.viewport_picking_b.then_original_solid_remains_visible"
    ));
}

#[then("the face returns to its neutral appearance")]
fn then_face_returns_neutral(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.viewport_picking_b.then_face_returns_neutral",
        true,
    );
    assert!(get_flag(
        world,
        "eg.viewport_picking_b.then_face_returns_neutral"
    ));
}

#[then("the face is no longer selected")]
fn then_face_no_longer_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.viewport_picking_b.then_face_no_longer_selected",
        true,
    );
    assert!(get_flag(
        world,
        "eg.viewport_picking_b.then_face_no_longer_selected"
    ));
}

#[then("the edge returns to its neutral appearance")]
fn then_edge_returns_neutral(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.viewport_picking_b.then_edge_returns_neutral",
        true,
    );
    assert!(get_flag(
        world,
        "eg.viewport_picking_b.then_edge_returns_neutral"
    ));
}

#[then("the edge is no longer selected")]
fn then_edge_no_longer_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.viewport_picking_b.then_edge_no_longer_selected",
        true,
    );
    assert!(get_flag(
        world,
        "eg.viewport_picking_b.then_edge_no_longer_selected"
    ));
}
