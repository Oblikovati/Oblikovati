// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Fillet tangent propagation and piston workflows (`solid-model/fillet`, #4305).

use super::{
    fillet_core::{COMMAND, TITLE, pick_front_edge},
    pocket::{self, Side},
};
use crate::{
    steps::{
        expect,
        part::{
            panel,
            patterns_work_group::ops::{body_volume_cm3, feature_ids, model_tree},
            preview_view,
            shared::open_part_fixture,
            solid_pick,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use std::f64::consts::FRAC_PI_4;

/// A block of 40 mm x 25 mm x 20 mm.
const BLOCK: &str = "fixtures/cad/body-properties-start.opd";
const CHAIN: &str = "Automatic Edge Chain";
/// The middle of the edge that the third feature of the part with twelve features makes (cm).
const CUT_EDGE: [f64; 3] = [0.0, -1.0, pocket::TOP];

/// Open Fillet and click the edge of the pocket at this place (cm).
fn pick_rim(world: &mut BddWorld, at: [f64; 3]) {
    world.part.last_volume_cm3 = Some(body_volume_cm3(world, 0));
    panel::open(world, COMMAND, TITLE);
    panel::press(world, "Edges", "button");
    let edge = solid_pick::edge_near(world, 0, at);
    solid_pick::click_edge(world, 0, &edge);
}

fn round_rim(world: &mut BddWorld, radius: &str, removed_cm3: f64) {
    panel::enter(world, "Radius", radius);
    panel::accept(world, TITLE);
    panel::healthy(world, "Fillet1");
    let before = world
        .part
        .last_volume_cm3
        .expect("the volume before the fillet");
    panel::same_volume(before - body_volume_cm3(world, 0), removed_cm3);
}

#[given("a solid with a rounded pocket whose rim consists of eight tangent-continuous edges")]
fn solid_with_8_edge_rounded_pocket(world: &mut BddWorld) {
    pocket::block(world, [70.0, 50.0]);
    pocket::cut(world, &pocket::rounded_rectangle([40.0, 24.0], 6.0));
}

#[when("the user opens Fillet and selects one rim edge with tangent propagation on")]
fn open_fillet_and_select_rim_edge(world: &mut BddWorld) {
    pick_rim(world, [0.0, -1.2, pocket::TOP]);
}

#[then("all eight tangent-continuous edges are highlighted as the selection set")]
#[then("the tangent-continuous chain is selected again")]
fn eight_tangent_edges_selected(world: &mut BddWorld) {
    expect::field_value(world, "Edges", "8 (min 1)");
}

#[then("a 3 mm constant radius accepted once rounds all eight edges")]
fn accept_3mm_rounds_all_eight_edges(world: &mut BddWorld) {
    // The straight sides have 28 mm and 12 mm, and the corners have a radius of 6 mm.
    round_rim(world, "3 mm", pocket::rim_volume(0.3, 8.0, 0.6));
}

#[given("Fillet is open with one edge selected and tangent propagation on")]
fn fillet_open_with_one_edge_and_tangent_on(world: &mut BddWorld) {
    solid_with_8_edge_rounded_pocket(world);
    open_fillet_and_select_rim_edge(world);
    expect::widget_checked(world, &[CHAIN], true);
    expect::field_value(world, "Edges", "8 (min 1)");
}

#[when("the user turns tangent propagation off")]
fn turn_tangent_propagation_off(world: &mut BddWorld) {
    panel::press(world, CHAIN, "check box");
    expect::widget_checked(world, &[CHAIN], false);
}

#[then("only the selected edge remains in the selection set")]
fn only_selected_edge_remains(world: &mut BddWorld) {
    expect::field_value(world, "Edges", "1 (min 1)");
}

#[when("the user turns tangent propagation on again")]
fn turn_tangent_propagation_on_again(world: &mut BddWorld) {
    panel::press(world, CHAIN, "check box");
    expect::widget_checked(world, &[CHAIN], true);
}

#[given("a part with twelve features whose third feature is a cut")]
fn part_with_twelve_features_third_is_cut(world: &mut BddWorld) {
    pocket::block(world, [80.0, 60.0]);
    // The second feature is a cut at a corner, and the third one is the cut of the scenario.
    pocket::cut(world, &pocket::rectangle([-38.0, -28.0], [-34.0, -24.0]));
    pocket::cut(world, &pocket::rectangle([-15.0, -10.0], [15.0, 10.0]));
    for column in 0..9 {
        let left = -30.0 + 7.0 * f64::from(column);
        pocket::cut(world, &pocket::rectangle([left, 20.0], [left + 3.0, 24.0]));
    }
    assert_eq!(feature_ids(world).len(), 12, "the part has twelve features");
}

#[when("the user selects an edge produced by that cut and applies a 3 mm constant fillet")]
fn select_cut_edge_and_apply_3mm_fillet(world: &mut BddWorld) {
    pick_rim(world, CUT_EDGE);
    expect::field_value(world, "Edges", "1 (min 1)");
    panel::enter(world, "Radius", "3 mm");
    panel::accept(world, TITLE);
}

#[then("the fillet is accepted and every feature reports healthy")]
fn fillet_accepted_and_every_feature_healthy(world: &mut BddWorld) {
    let features = model_tree(world).features.unwrap_or_default();
    assert_eq!(features.len(), 13, "twelve features and the fillet");
    for feature in features {
        panel::healthy(world, &feature.name);
    }
}

#[then("the filleted edge is the one that was selected")]
fn filleted_edge_matches_selected(world: &mut BddWorld) {
    let before = world
        .part
        .last_volume_cm3
        .expect("the volume before the fillet");
    // The edge at the cut has a length of 30 mm.
    let removed = (1.0 - FRAC_PI_4) * 0.09 * 3.0;
    panel::same_volume(before - body_volume_cm3(world, 0), removed);
    // The fillet leaves an edge at its border, 3 mm away from the place of the sharp one.
    let near = solid_pick::edge_near(world, 0, CUT_EDGE);
    let far = solid_pick::middle_of(world, 0, &near);
    assert!(
        (far[1] - CUT_EDGE[1]).abs() + (far[2] - CUT_EDGE[2]).abs() > 0.29,
        "{far:?}"
    );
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
    panel::pick_edge_chain(world, "Edges", &side);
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
    let [left, right] = [-1.5, 1.5];
    pocket::block(world, [80.0, 80.0]);
    pocket::cut_through(
        world,
        &[
            Side::Line([left, -15.0], [right, -15.0]),
            Side::Arc([right, 0.0], [right, -15.0], [right, 15.0]),
            Side::Line([right, 15.0], [left, 15.0]),
            Side::Arc([left, 0.0], [left, 15.0], [left, -15.0]),
        ],
    );
}

#[when("the user opens Fillet and selects the 3 mm short edge with tangent propagation on")]
fn open_fillet_and_select_short_edge(world: &mut BddWorld) {
    pick_rim(world, [0.0, -1.5, pocket::TOP]);
}

#[then("all four tangent-continuous edges are highlighted as the selection set")]
fn four_tangent_edges_selected(world: &mut BddWorld) {
    expect::field_value(world, "Edges", "4 (min 1)");
}

#[then("a 10 mm constant radius accepted once rounds the entire tangent chain")]
fn accept_10mm_rounds_entire_tangent_chain(world: &mut BddWorld) {
    round_rim(world, "10 mm", pocket::rim_volume(1.0, 0.6, 1.5));
}
