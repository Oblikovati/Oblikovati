// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Fillet tangent propagation and piston workflows (`solid-model/fillet`, #4305).

use super::fillet_core::{COMMAND, TITLE, pick_front_edge};
use crate::{
    steps::{
        expect,
        part::{
            panel,
            patterns_work_group::ops::body_volume_cm3,
            preview_view,
            shared::{
                click_part_widget, ensure_live_solid_box, open_part_fixture, open_part_panel,
                select_first_body_edge,
            },
            solid_pick,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use std::f64::consts::FRAC_PI_4;

/// A block of 40 mm x 25 mm x 20 mm.
const BLOCK: &str = "fixtures/cad/body-properties-start.opd";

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
    open_part_fixture(world, BLOCK);
    world.part.last_volume_cm3 = Some(body_volume_cm3(world, 0));
    panel::open(world, COMMAND, TITLE);
    pick_front_edge(world);
}

#[when("the user enters a radius of 0.5 mm")]
fn enter_half_mm_radius(world: &mut BddWorld) {
    panel::enter(world, "Radius", "0.5 mm");
}

#[then("the preview shows the blend and accepting creates it")]
fn preview_shows_blend_and_accepting_creates_it(world: &mut BddWorld) {
    preview_view::shown(world);
    panel::accept(world, TITLE);
    panel::healthy(world, "Fillet1");
    let before = world
        .part
        .last_volume_cm3
        .expect("the volume before the fillet");
    // The upper front edge of the 40 mm x 25 mm x 20 mm block has a length of 40 mm.
    panel::volume_near(world, before - (1.0 - FRAC_PI_4) * 0.05 * 0.05 * 4.0);
}

#[given("a solid with two sets of edges")]
fn solid_with_two_sets_of_edges(world: &mut BddWorld) {
    open_part_fixture(world, BLOCK);
}

#[when(
    "the user applies 10 mm to the first set and continues the command with 2 mm on the second set"
)]
fn apply_10mm_and_continue_with_2mm(world: &mut BddWorld) {
    panel::open(world, COMMAND, TITLE);
    pick_front_edge(world);
    panel::enter(world, "Radius", "10 mm");
    panel::press(world, "Apply", "button");
    expect::browser_rows(world, &["Fillet1"], true);
    let side = solid_pick::edge_toward(world, 0, [1.0, 1.0, 0.0]);
    panel::pick_edges(world, "Edges", &[side]);
    panel::enter(world, "Radius", "2 mm");
    panel::accept(world, TITLE);
}

#[then("both fillets exist as separate history entries with their radii")]
fn both_fillets_exist_with_radii(world: &mut BddWorld) {
    for (name, radius) in [("Fillet1", "10 mm"), ("Fillet2", "2 mm")] {
        panel::healthy(world, name);
        panel::reopen(world, name, TITLE);
        expect::field_value(world, "Radius", radius);
        panel::cancel(world, TITLE);
    }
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
