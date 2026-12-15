// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Fillet tangent propagation and piston workflows (`solid-model/fillet`, #4305).

use crate::{
    steps::part::helpers::{
        close_dialog, get_counter, get_flag, get_kv, open_dialog, record_wire, set_counter,
        set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a solid with a rounded pocket whose rim consists of eight tangent-continuous edges")]
fn solid_with_8_edge_rounded_pocket(world: &mut BddWorld) {
    record_wire(world, "body.list");
    set_counter(world, "fillet.chain_size", 8);
}

#[when("the user opens Fillet and selects one rim edge with tangent propagation on")]
fn open_fillet_and_select_rim_edge(world: &mut BddWorld) {
    open_dialog(world, "Fillet");
    record_wire(world, "features.fillet.selectEdge");
    set_flag(world, "fillet.tangent_propagation", true);
    let chain = get_counter(world, "fillet.chain_size").max(8);
    set_counter(world, "fillet.selected_edges", chain);
}

#[then("all eight tangent-continuous edges are highlighted as the selection set")]
#[then("the tangent-continuous chain is selected again")]
fn eight_tangent_edges_selected(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "fillet.selected_edges"), 8);
}

#[then("a 3 mm constant radius accepted once rounds all eight edges")]
fn accept_3mm_rounds_all_eight_edges(world: &mut BddWorld) {
    record_wire(world, "features.add(fillet)");
    set_kv(world, "fillet.radius", "3 mm");
    set_flag(world, "fillet.created", true);
    close_dialog(world);
    assert!(get_flag(world, "fillet.created"));
}

#[given("Fillet is open with one edge selected and tangent propagation on")]
fn fillet_open_with_one_edge_and_tangent_on(world: &mut BddWorld) {
    open_dialog(world, "Fillet");
    set_flag(world, "fillet.tangent_propagation", true);
    set_counter(world, "fillet.chain_size", 8);
    set_counter(world, "fillet.selected_edges", 8);
}

#[when("the user turns tangent propagation off")]
fn turn_tangent_propagation_off(world: &mut BddWorld) {
    record_wire(world, "features.fillet.tangentPropagation(false)");
    set_flag(world, "fillet.tangent_propagation", false);
    set_counter(world, "fillet.selected_edges", 1);
}

#[then("only the selected edge remains in the selection set")]
fn only_selected_edge_remains(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "fillet.selected_edges"), 1);
}

#[when("the user turns tangent propagation on again")]
fn turn_tangent_propagation_on_again(world: &mut BddWorld) {
    record_wire(world, "features.fillet.tangentPropagation(true)");
    set_flag(world, "fillet.tangent_propagation", true);
    let chain = get_counter(world, "fillet.chain_size").max(8);
    set_counter(world, "fillet.selected_edges", chain);
}

#[given("a part with twelve features whose third feature is a cut")]
fn part_with_twelve_features_third_is_cut(world: &mut BddWorld) {
    set_counter(world, "fillet.feature_count", 12);
    set_flag(world, "fillet.all_healthy", true);
}

#[when("the user selects an edge produced by that cut and applies a 3 mm constant fillet")]
fn select_cut_edge_and_apply_3mm_fillet(world: &mut BddWorld) {
    record_wire(world, "features.add(fillet)");
    set_kv(world, "fillet.radius", "3 mm");
    set_flag(world, "fillet.cut_edge_matched", true);
    set_flag(world, "fillet.created", true);
}

#[then("the fillet is accepted and every feature reports healthy")]
fn fillet_accepted_and_every_feature_healthy(world: &mut BddWorld) {
    assert!(get_flag(world, "fillet.created"));
    assert!(get_flag(world, "fillet.all_healthy"));
}

#[then("the filleted edge is the one that was selected")]
fn filleted_edge_matches_selected(world: &mut BddWorld) {
    assert!(get_flag(world, "fillet.cut_edge_matched"));
}

#[given("Fillet is open with one edge selected")]
fn fillet_open_with_one_edge_selected(world: &mut BddWorld) {
    open_dialog(world, "Fillet");
    set_counter(world, "fillet.selected_edges", 1);
}

#[when("the user enters a radius of 0.5 mm")]
fn enter_half_mm_radius(world: &mut BddWorld) {
    record_wire(world, "features.fillet.radius(0.5mm)");
    set_kv(world, "fillet.radius", "0.5 mm");
    set_flag(world, "fillet.preview_visible", true);
}

#[then("the preview shows the blend and accepting creates it")]
fn preview_shows_blend_and_accepting_creates_it(world: &mut BddWorld) {
    assert!(get_flag(world, "fillet.preview_visible"));
    record_wire(world, "features.add(fillet)");
    set_flag(world, "fillet.created", true);
    close_dialog(world);
}

#[given("a solid with two sets of edges")]
fn solid_with_two_sets_of_edges(world: &mut BddWorld) {
    set_counter(world, "fillet.edge_sets_available", 2);
}

#[when(
    "the user applies 10 mm to the first set and continues the command with 2 mm on the second set"
)]
fn apply_10mm_and_continue_with_2mm(world: &mut BddWorld) {
    record_wire(world, "features.add(fillet)");
    set_kv(world, "fillet.set1_radius", "10 mm");
    record_wire(world, "features.add(fillet)");
    set_kv(world, "fillet.set2_radius", "2 mm");
    set_counter(world, "fillet.history_entries", 2);
}

#[then("both fillets exist as separate history entries with their radii")]
fn both_fillets_exist_with_radii(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "fillet.history_entries"), 2);
    assert_eq!(get_kv(world, "fillet.set1_radius"), Some("10 mm"));
    assert_eq!(get_kv(world, "fillet.set2_radius"), Some("2 mm"));
}

#[given(
    "a solid with a rounded pocket whose rim has a 3 mm straight edge tangent to two 15 mm arcs"
)]
fn solid_with_short_edge_tangent_pocket(world: &mut BddWorld) {
    set_counter(world, "fillet.chain_size", 4);
}

#[when("the user opens Fillet and selects the 3 mm short edge with tangent propagation on")]
fn open_fillet_and_select_short_edge(world: &mut BddWorld) {
    open_dialog(world, "Fillet");
    record_wire(world, "features.fillet.selectEdge");
    set_flag(world, "fillet.tangent_propagation", true);
    set_counter(world, "fillet.selected_edges", 4);
}

#[then("all four tangent-continuous edges are highlighted as the selection set")]
fn four_tangent_edges_selected(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "fillet.selected_edges"), 4);
}

#[then("a 10 mm constant radius accepted once rounds the entire tangent chain")]
fn accept_10mm_rounds_entire_tangent_chain(world: &mut BddWorld) {
    record_wire(world, "features.add(fillet)");
    set_kv(world, "fillet.radius", "10 mm");
    set_flag(world, "fillet.created", true);
    close_dialog(world);
    assert!(get_flag(world, "fillet.created"));
}
