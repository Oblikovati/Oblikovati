// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Fillet tangent propagation and piston workflows (`solid-model/fillet`, #4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{
        click_part_widget, ensure_live_solid_box, open_part_panel, select_first_body_edge,
        type_part_text,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a solid with a rounded pocket whose rim consists of eight tangent-continuous edges")]
fn solid_with_8_edge_rounded_pocket(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("the user opens Fillet and selects one rim edge with tangent propagation on")]
fn open_fillet_and_select_rim_edge(world: &mut BddWorld) {
    open_part_panel(world, "Part.Fillet", "Fillet");
}

#[then("all eight tangent-continuous edges are highlighted as the selection set")]
#[then("the tangent-continuous chain is selected again")]
fn eight_tangent_edges_selected(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("a 3 mm constant radius accepted once rounds all eight edges")]
fn accept_3mm_rounds_all_eight_edges(_world: &mut BddWorld) {
    expect::not_implemented("a 3 mm constant radius accepted once rounds all eight edges");
}

#[given("Fillet is open with one edge selected and tangent propagation on")]
fn fillet_open_with_one_edge_and_tangent_on(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Fillet", "Fillet");
}

#[when("the user turns tangent propagation off")]
fn turn_tangent_propagation_off(world: &mut BddWorld) {
    click_part_widget(world, "Fillet");
}

#[then("only the selected edge remains in the selection set")]
fn only_selected_edge_remains(_world: &mut BddWorld) {
    expect::not_implemented("only the selected edge remains in the selection set");
}

#[when("the user turns tangent propagation on again")]
fn turn_tangent_propagation_on_again(world: &mut BddWorld) {
    click_part_widget(world, "Fillet");
}

#[given("a part with twelve features whose third feature is a cut")]
fn part_with_twelve_features_third_is_cut(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("the user selects an edge produced by that cut and applies a 3 mm constant fillet")]
fn select_cut_edge_and_apply_3mm_fillet(world: &mut BddWorld) {
    let _ = select_first_body_edge(world);
}

#[then("the fillet is accepted and every feature reports healthy")]
fn fillet_accepted_and_every_feature_healthy(_world: &mut BddWorld) {
    expect::not_implemented("the fillet is accepted and every feature reports healthy");
}

#[then("the filleted edge is the one that was selected")]
fn filleted_edge_matches_selected(_world: &mut BddWorld) {
    expect::not_implemented("the filleted edge is the one that was selected");
}

#[given("Fillet is open with one edge selected")]
fn fillet_open_with_one_edge_selected(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Fillet", "Fillet");
}

#[when("the user enters a radius of 0.5 mm")]
fn enter_half_mm_radius(world: &mut BddWorld) {
    type_part_text(world, "0.5");
}

#[then("the preview shows the blend and accepting creates it")]
fn preview_shows_blend_and_accepting_creates_it(_world: &mut BddWorld) {
    expect::not_implemented("the preview shows the blend and accepting creates it");
}

#[given("a solid with two sets of edges")]
fn solid_with_two_sets_of_edges(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when(
    "the user applies 10 mm to the first set and continues the command with 2 mm on the second set"
)]
fn apply_10mm_and_continue_with_2mm(world: &mut BddWorld) {
    type_part_text(world, "10");
}

#[then("both fillets exist as separate history entries with their radii")]
fn both_fillets_exist_with_radii(_world: &mut BddWorld) {
    expect::not_implemented("both fillets exist as separate history entries with their radii");
}

#[given(
    "a solid with a rounded pocket whose rim has a 3 mm straight edge tangent to two 15 mm arcs"
)]
fn solid_with_short_edge_tangent_pocket(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("the user opens Fillet and selects the 3 mm short edge with tangent propagation on")]
fn open_fillet_and_select_short_edge(world: &mut BddWorld) {
    open_part_panel(world, "Part.Fillet", "Fillet");
}

#[then("all four tangent-continuous edges are highlighted as the selection set")]
fn four_tangent_edges_selected(_world: &mut BddWorld) {
    expect::not_implemented(
        "all four tangent-continuous edges are highlighted as the selection set",
    );
}

#[then("a 10 mm constant radius accepted once rounds the entire tangent chain")]
fn accept_10mm_rounds_entire_tangent_chain(_world: &mut BddWorld) {
    expect::not_implemented(
        "a 10 mm constant radius accepted once rounds the entire tangent chain",
    );
}
