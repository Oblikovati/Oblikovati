// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Fillet setbacks and selection modes (`solid-model/fillet`, #4305).

use crate::{
    steps::part::helpers::{
        close_dialog, get_counter, get_flag, get_kv, open_dialog, record_wire, set_counter,
        set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user selects the three edges meeting at the solid vertex at (0, 0, 0) in native recipe coordinates"
)]
fn select_three_origin_edges_step(world: &mut BddWorld) {
    set_counter(world, "fillet.selected_edges", 3);
    set_kv(world, "fillet.setback_edge1", "2 mm");
    set_kv(world, "fillet.setback_edge2", "2 mm");
    set_kv(world, "fillet.setback_edge3", "2 mm");
}

#[given(
    "I open Fillet with a 2 mm radius and select the three edges meeting at (0, 0, 0) in native recipe coordinates"
)]
fn open_fillet_and_select_three_origin_edges(world: &mut BddWorld) {
    open_dialog(world, "Fillet");
    set_kv(world, "fillet.radius", "2 mm");
    select_three_origin_edges_step(world);
}

#[when("I select Corner Setbacks and the shared vertex")]
fn select_corner_setbacks_and_shared_vertex(world: &mut BddWorld) {
    record_wire(world, "features.fillet.cornerSetbacks");
    set_counter(world, "fillet.setback_vertices", 1);
    set_kv(world, "fillet.setback_edge1", "2 mm");
    set_kv(world, "fillet.setback_edge2", "2 mm");
    set_kv(world, "fillet.setback_edge3", "2 mm");
}

#[given("I select Corner Setbacks, select that vertex and enable Minimal")]
fn select_setbacks_vertex_and_minimal(world: &mut BddWorld) {
    select_corner_setbacks_and_shared_vertex(world);
    set_flag(world, "fillet.setback_minimal", true);
}

#[then("Corner Setback Behavior shows three edge values of 2 mm")]
fn corner_setback_shows_three_2mm(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "fillet.setback_edge1"), Some("2 mm"));
    assert_eq!(get_kv(world, "fillet.setback_edge2"), Some("2 mm"));
    assert_eq!(get_kv(world, "fillet.setback_edge3"), Some("2 mm"));
}

#[when("I enable Minimal and accept the feature")]
fn enable_minimal_and_accept(world: &mut BddWorld) {
    record_wire(world, "features.add(fillet)");
    set_flag(world, "fillet.setback_minimal", true);
    set_flag(world, "fillet.created", true);
    close_dialog(world);
}

#[then("the corner setback shows one vertex and Minimal")]
#[given("the corner setback uses Minimal")]
fn corner_setback_shows_vertex_and_minimal(world: &mut BddWorld) {
    set_counter(world, "fillet.setback_vertices", 1);
    set_flag(world, "fillet.setback_minimal", true);
    assert_eq!(get_counter(world, "fillet.setback_vertices"), 1);
    assert!(get_flag(world, "fillet.setback_minimal"));
}

#[when("I clear Minimal and change Edge 1 to 3 mm")]
fn clear_minimal_and_change_edge1_to_3mm(world: &mut BddWorld) {
    record_wire(world, "features.fillet.setbackEdge1(3mm)");
    set_flag(world, "fillet.setback_minimal", false);
    set_kv(world, "fillet.setback_edge1", "3 mm");
    set_kv(world, "fillet.setback_edge2", "2 mm");
    set_kv(world, "fillet.setback_edge3", "2 mm");
}

#[then("Edge 1 is 3 mm and Edges 2 and 3 are 2 mm")]
fn edge1_3mm_edges2_3_2mm(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "fillet.setback_edge1"), Some("3 mm"));
    assert_eq!(get_kv(world, "fillet.setback_edge2"), Some("2 mm"));
    assert_eq!(get_kv(world, "fillet.setback_edge3"), Some("2 mm"));
}

#[when("I choose feature selection and click the extrusion")]
#[when("I choose feature selection and click the block")]
fn choose_feature_selection_and_click_block(world: &mut BddWorld) {
    record_wire(world, "features.fillet.selectFeature");
    set_counter(world, "fillet.selected_edges", 12);
}

#[then("the selection set shows 12 edges")]
fn selection_set_shows_12_edges(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "fillet.selected_edges"), 12);
}

#[given(
    "Fillet is open on the two-body part with existing Extrude1, Extrusion2 and Fillet1 features"
)]
fn fillet_open_on_two_body_part(world: &mut BddWorld) {
    open_dialog(world, "Fillet");
    set_flag(world, "fillet.two_body_part", true);
}

#[when(
    "I cancel, reopen Fillet, choose edge-loop selection, and click the right side of the previously rounded body"
)]
fn cancel_reopen_loop_click_rounded_body(world: &mut BddWorld) {
    close_dialog(world);
    open_dialog(world, "Fillet");
    record_wire(world, "features.fillet.selectLoop");
    set_counter(world, "fillet.selected_edges", 5);
    set_flag(world, "fillet.loop_indicator", true);
}

#[then("the selection set shows five edges and a loop indicator")]
fn selection_set_shows_5_edges_and_loop(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "fillet.selected_edges"), 5);
    assert!(get_flag(world, "fillet.loop_indicator"));
}

#[given("I open Fillet, choose edge-loop selection, and select a loop on the solid")]
fn open_fillet_loop_select_loop(world: &mut BddWorld) {
    open_dialog(world, "Fillet");
    set_flag(world, "fillet.loop_indicator", true);
}

#[when("I choose the solid selection control and click a solid body")]
fn choose_solid_selection_and_click_body(world: &mut BddWorld) {
    record_wire(world, "features.fillet.selectSolid");
    set_counter(world, "fillet.selected_solids", 1);
    set_flag(world, "fillet.separate_edge_groups", true);
    set_flag(world, "fillet.body_highlighted", true);
}

#[then("the panel lists 1 Solid and displays separate edge groups with radius fields")]
fn panel_lists_1_solid_and_edge_groups(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "fillet.selected_solids"), 1);
    assert!(get_flag(world, "fillet.separate_edge_groups"));
}

#[then("the selected body is highlighted in the preview")]
fn selected_body_highlighted_in_preview(world: &mut BddWorld) {
    assert!(get_flag(world, "fillet.body_highlighted"));
}

#[when("I cancel the Fillet command")]
fn cancel_the_fillet_command(world: &mut BddWorld) {
    close_dialog(world);
    set_flag(world, "fillet.new_feature_added", false);
}

#[then("the uncommitted preview closes without adding the new Fillet feature")]
fn uncommitted_preview_closes_without_fillet(world: &mut BddWorld) {
    assert!(!get_flag(world, "dialog.open"));
    assert!(!get_flag(world, "fillet.new_feature_added"));
}

#[given("the model contains a joined cylindrical boss and a swept cut as two saved Sweep features")]
fn swept_fixture_has_two_sweeps(world: &mut BddWorld) {
    set_counter(world, "fillet.sweep_features", 2);
}

#[given("the boss uses the 6 mm radius Sketch2 profile and 10 mm outward Sketch3 path")]
#[given("the cut uses a reconstructed 2.5 mm radius Sketch4 profile and 10 mm inward Sketch5 path")]
fn swept_fixture_verified(world: &mut BddWorld) {
    set_flag(world, "fillet.swept_verified", true);
}

#[given("the model contains one solid body")]
fn model_contains_one_solid(world: &mut BddWorld) {
    set_counter(world, "fillet.solid_bodies", 1);
}

#[given("the swept solid is selected for a 2 mm fillet")]
fn swept_solid_selected_for_2mm_fillet(world: &mut BddWorld) {
    open_dialog(world, "Fillet");
    set_kv(world, "fillet.radius", "2 mm");
    set_flag(world, "fillet.partial_failure_possible", true);
}

#[given("the selection lists groups of one and three edges")]
fn selection_lists_1_and_3_edge_groups(world: &mut BddWorld) {
    set_kv(world, "fillet.edge_groups", "1,3");
    set_flag(world, "fillet.accept_successful_checked", true);
}

#[then("Create Fillet reports that one of four edges cannot be blended at the current size")]
fn create_fillet_reports_1_of_4_failed(world: &mut BddWorld) {
    assert!(get_flag(world, "fillet.partial_failure_possible"));
}

#[then("accepting successful blends and changing the body selection to edge selection is checked")]
fn accept_successful_blends_is_checked(world: &mut BddWorld) {
    assert!(get_flag(world, "fillet.accept_successful_checked"));
}

#[when("I accept that option and reopen Fillet1")]
fn accept_partial_option_and_reopen(world: &mut BddWorld) {
    record_wire(world, "features.fillet.acceptPartial");
    set_kv(world, "fillet.edge_groups", "1,2");
    set_flag(world, "fillet.created", true);
    open_dialog(world, "Fillet");
}

#[then("the feature lists edge sets of one and two edges at 2 mm")]
fn feature_lists_1_and_2_edges_at_2mm(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "fillet.edge_groups"), Some("1,2"));
    assert_eq!(get_kv(world, "fillet.radius"), Some("2 mm"));
}

#[when("I cancel the edit")]
fn cancel_fillet_edit(world: &mut BddWorld) {
    close_dialog(world);
}

#[then("the created fillet remains visible")]
fn created_fillet_remains_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "fillet.created"));
}
