// SPDX-License-Identifier: GPL-2.0-only
//! Chamfer and Fillet with an edge that the user clicks in the view (#4305, #4432).

use crate::{
    steps::{
        expect,
        part::{
            dressup_group::{chamfer_core, fillet_core},
            panel, preview_view, solid_pick,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use std::f64::consts::PI;

const EDGES: &str = "Edges";
const ONE: &str = "1 (min 1)";
const FILLET: &str = "Fillet1";
/// The upper front edge of the fixture is as long as its rectangle (cm).
const EDGE_CM: f64 = 4.0;
const RADIUS_CM: f64 = 0.2;

#[given("Chamfer is open in equal-distance mode with a valid distance")]
fn given_chamfer_is_open(world: &mut BddWorld) {
    panel::open(world, chamfer_core::COMMAND, chamfer_core::TITLE);
    panel::choice_is(world, "Mode", "EqualDistance");
    panel::field_holds(world, "Distance", "2 mm");
    panel::field_holds(world, EDGES, "0 (min 1)");
}

#[when("the user clicks an eligible block edge")]
fn when_click_block_edge(world: &mut BddWorld) {
    let edge = solid_pick::edge_toward(world, 0, fillet_core::UPPER_FRONT);
    panel::pick_edges(world, EDGES, &[edge]);
}

#[then("the edge remains selected in the tool")]
#[then("the field reports 1 Edge")]
fn then_edge_is_selected(world: &mut BddWorld) {
    panel::field_holds(world, EDGES, ONE);
}

#[then("a bevel preview appears")]
#[then("the selected region and preview are highlighted in the viewport")]
fn then_edge_preview_is_visible(world: &mut BddWorld) {
    preview_view::shown(world);
}

#[then("the model can be updated by accepting the preview")]
fn then_commit_chamfer_preview(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
    panel::accept(world, chamfer_core::TITLE);
    panel::healthy(world, "Chamfer1");
}

#[given("the user opens Fillet with its edge selector empty")]
fn given_open_fillet_empty(world: &mut BddWorld) {
    panel::open(world, fillet_core::COMMAND, fillet_core::TITLE);
    panel::field_holds(world, EDGES, "0 (min 1)");
}

#[given("the user opens Fillet with its edge selector empty and sets a 2 mm radius")]
fn given_open_fillet_with_radius(world: &mut BddWorld) {
    given_open_fillet_empty(world);
    panel::enter(world, "Radius", "2 mm");
}

#[given("the fixture's upper front edge is visible and eligible")]
fn given_upper_front_edge_is_eligible(world: &mut BddWorld) {
    expect::solid_visible(world);
    let edge = solid_pick::edge_toward(world, 0, fillet_core::UPPER_FRONT);
    let length = solid_pick::straight_length(world, 0, &edge);
    // tol:metric
    assert!(
        (length - EDGE_CM).abs() < 1.0e-6,
        "upper front edge: expected {EDGE_CM} cm, got {length} cm"
    );
}

#[when("the user clicks that edge")]
#[when("the user picks that edge")]
fn when_pick_upper_front_edge(world: &mut BddWorld) {
    fillet_core::pick_front_edge(world);
}

#[given("the user opens Fillet, sets a 2 mm radius and selects the fixture's upper front edge")]
fn given_fillet_with_radius_and_edge(world: &mut BddWorld) {
    given_open_fillet_with_radius(world);
    when_pick_upper_front_edge(world);
}

#[given("Fillet displays a valid preview")]
#[then("the feature preview reflects the selected geometry and current parameters")]
fn then_fillet_is_previewed(world: &mut BddWorld) {
    panel::field_holds(world, EDGES, ONE);
    panel::field_holds(world, "Radius", "2 mm");
    preview_view::shown(world);
}

#[when("the user confirms the feature")]
fn when_confirm_fillet(world: &mut BddWorld) {
    panel::accept(world, fillet_core::TITLE);
}

#[then("the preview is committed to the model")]
fn then_fillet_is_committed(world: &mut BddWorld) {
    panel::healthy(world, FILLET);
    let removed = (1.0 - PI / 4.0) * RADIUS_CM * RADIUS_CM * EDGE_CM;
    panel::volume_near(world, super::extrude_ops::BLOCK_CM3 - removed);
}

#[then("a feature entry appears in the model browser")]
fn then_fillet_is_in_browser(world: &mut BddWorld) {
    expect::browser_rows(world, &[FILLET], true);
}
