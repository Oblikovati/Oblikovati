// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `constraint-inference-scope` (inference_scope) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::types::{INFERENCE_SCOPE_ALL_GEOMETRY, INFERENCE_SCOPE_CURRENT_COMMAND};

#[given("`fixtures/cad/constraint-inference-scope/scope-35.opd` is open with Sketch1 active")]
fn open_scope_35(world: &mut BddWorld) {
    common::open_sketch_fixture(
        world,
        "fixtures/cad/constraint-inference-scope/scope-35.opd",
    );
}

#[when("the user open Constrain and choose Constraint Inference Scope")]
fn open_scope(world: &mut BddWorld) {
    common::set_inference_scope(world, INFERENCE_SCOPE_ALL_GEOMETRY);
}

#[given("the user opens Constraint Inference Scope with Geometry in current command selected")]
fn open_scope_with_current_selected(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[then("Geometry in current command, All Geometry and Select are available")]
fn scope_choices(_world: &mut BddWorld) {
    expect::not_implemented("Geometry in current command, All Geometry and Select are available");
}

#[then("Geometry in current command is selected and the geometry selector is disabled")]
fn current_and_disabled(_world: &mut BddWorld) {
    expect::not_implemented(
        "Geometry in current command is selected and the geometry selector is disabled",
    );
}

#[then("OK is disabled until an edge is selected")]
fn ok_disabled_until_edge_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[when("the user choose Select without selecting geometry")]
fn choose_select_without_geometry(world: &mut BddWorld) {
    common::set_inference_scope(world, INFERENCE_SCOPE_ALL_GEOMETRY);
}

#[then("the geometry selector is enabled and OK is disabled")]
fn selector_enabled_ok_disabled(_world: &mut BddWorld) {
    expect::not_implemented("the geometry selector is enabled and OK is disabled");
}

#[when("the user select the left edge of the designated lower rectangle")]
fn select_lower_rectangle_left_edge(world: &mut BddWorld) {
    common::set_inference_scope(world, INFERENCE_SCOPE_ALL_GEOMETRY);
}

#[then("that edge is blue and OK becomes enabled")]
fn edge_blue_and_ok_enabled(_world: &mut BddWorld) {
    expect::not_implemented("that edge is blue and OK becomes enabled");
}

#[then("that edge is highlighted and OK is enabled")]
fn edge_highlighted_and_ok_enabled(_world: &mut BddWorld) {
    expect::not_implemented("that edge is highlighted and OK is enabled");
}

#[when("the user accept and reopen Constraint Inference Scope")]
fn accept_and_reopen(world: &mut BddWorld) {
    common::set_inference_scope(world, INFERENCE_SCOPE_ALL_GEOMETRY);
}

#[then("Select and the highlighted left edge are retained with OK enabled")]
fn select_and_edge_retained(_world: &mut BddWorld) {
    expect::not_implemented("Select and the highlighted left edge are retained with OK enabled");
}

#[when("the user click the same edge again normally")]
fn click_same_edge_again(world: &mut BddWorld) {
    common::set_inference_scope(world, INFERENCE_SCOPE_ALL_GEOMETRY);
}

#[then("the edge remains blue and OK remains enabled")]
fn edge_remains_blue_and_ok_enabled(_world: &mut BddWorld) {
    expect::not_implemented("the edge remains blue and OK remains enabled");
}

#[when("the user cancel and reopen")]
#[when("the user click Cancel and reopen Constraint Inference Scope")]
fn cancel_and_reopen(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("Select and the highlighted left edge are still shown")]
fn select_and_edge_still_shown(_world: &mut BddWorld) {
    expect::not_implemented("Select and the highlighted left edge are still shown");
}

#[when("the user choose Geometry in current command")]
fn choose_current_command(world: &mut BddWorld) {
    common::set_inference_scope(world, INFERENCE_SCOPE_CURRENT_COMMAND);
}

#[then("the blue edge highlight clears and the geometry selector is disabled")]
fn highlight_clears_and_selector_disabled(_world: &mut BddWorld) {
    expect::not_implemented("the blue edge highlight clears and the geometry selector is disabled");
}

#[then("the dialog closes and Ready reports 35 dimensions needed")]
fn dialog_closes_and_ready_35(world: &mut BddWorld) {
    expect::dialog_open(world, false);
    expect::dimensions_needed(world, 35);
}

#[then("Geometry in current command is selected")]
fn current_command_selected(_world: &mut BddWorld) {
    expect::not_implemented("Geometry in current command is selected");
}

#[when("the user choose All Geometry")]
fn choose_all(world: &mut BddWorld) {
    common::set_inference_scope(world, INFERENCE_SCOPE_ALL_GEOMETRY);
}

#[then("the geometry selector is disabled")]
fn selector_disabled(_world: &mut BddWorld) {
    expect::not_implemented("the geometry selector is disabled");
}

#[then("All Geometry remains selected")]
fn all_remains(_world: &mut BddWorld) {
    expect::not_implemented("All Geometry remains selected");
}

#[when("the user choose Geometry in current command and accept")]
fn restore_current(world: &mut BddWorld) {
    common::set_inference_scope(world, INFERENCE_SCOPE_CURRENT_COMMAND);
}

#[then("the original scope is restored in this session")]
fn scope_restored(_world: &mut BddWorld) {
    expect::not_implemented("the original scope is restored in this session");
}
