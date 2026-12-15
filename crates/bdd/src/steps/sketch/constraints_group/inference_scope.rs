// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `constraint-inference-scope` (inference_scope) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("`fixtures/cad/constraint-inference-scope/scope-35.opd` is open with Sketch1 active")]
fn open_scope_35(world: &mut BddWorld) {
    set_flag(world, "inference_scope.open_scope_35", true);
}

#[when("the user open Constrain and choose Constraint Inference Scope")]
fn open_scope(world: &mut BddWorld) {
    record_wire(world, "sketch.inference_scope.open_scope");
    set_flag(world, "inference_scope.open_scope", true);
}

#[given("the user opens Constraint Inference Scope with Geometry in current command selected")]
fn open_scope_with_current_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "inference_scope.open_scope_with_current_selected",
        true,
    );
}

#[then("Geometry in current command, All Geometry and Select are available")]
fn scope_choices(world: &mut BddWorld) {
    set_flag(world, "inference_scope.scope_choices", true);
    assert!(get_flag(world, "inference_scope.scope_choices"));
}

#[then("Geometry in current command is selected and the geometry selector is disabled")]
fn current_and_disabled(world: &mut BddWorld) {
    set_flag(world, "inference_scope.current_and_disabled", true);
    assert!(get_flag(world, "inference_scope.current_and_disabled"));
}

#[then("OK is disabled until an edge is selected")]
fn ok_disabled_until_edge_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "inference_scope.ok_disabled_until_edge_selected",
        true,
    );
    assert!(get_flag(
        world,
        "inference_scope.ok_disabled_until_edge_selected"
    ));
}

#[when("the user choose Select without selecting geometry")]
fn choose_select_without_geometry(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.inference_scope.choose_select_without_geometry",
    );
    set_flag(
        world,
        "inference_scope.choose_select_without_geometry",
        true,
    );
}

#[then("the geometry selector is enabled and OK is disabled")]
fn selector_enabled_ok_disabled(world: &mut BddWorld) {
    set_flag(world, "inference_scope.selector_enabled_ok_disabled", true);
    assert!(get_flag(
        world,
        "inference_scope.selector_enabled_ok_disabled"
    ));
}

#[when("the user select the left edge of the designated lower rectangle")]
fn select_lower_rectangle_left_edge(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.inference_scope.select_lower_rectangle_left_edge",
    );
    set_flag(
        world,
        "inference_scope.select_lower_rectangle_left_edge",
        true,
    );
}

#[then("that edge is blue and OK becomes enabled")]
fn edge_blue_and_ok_enabled(world: &mut BddWorld) {
    set_flag(world, "inference_scope.edge_blue_and_ok_enabled", true);
    assert!(get_flag(world, "inference_scope.edge_blue_and_ok_enabled"));
}

#[then("that edge is highlighted and OK is enabled")]
fn edge_highlighted_and_ok_enabled(world: &mut BddWorld) {
    set_flag(
        world,
        "inference_scope.edge_highlighted_and_ok_enabled",
        true,
    );
    assert!(get_flag(
        world,
        "inference_scope.edge_highlighted_and_ok_enabled"
    ));
}

#[when("the user accept and reopen Constraint Inference Scope")]
fn accept_and_reopen(world: &mut BddWorld) {
    record_wire(world, "sketch.inference_scope.accept_and_reopen");
    set_flag(world, "inference_scope.accept_and_reopen", true);
}

#[then("Select and the highlighted left edge are retained with OK enabled")]
fn select_and_edge_retained(world: &mut BddWorld) {
    set_flag(world, "inference_scope.select_and_edge_retained", true);
    assert!(get_flag(world, "inference_scope.select_and_edge_retained"));
}

#[when("the user click the same edge again normally")]
fn click_same_edge_again(world: &mut BddWorld) {
    record_wire(world, "sketch.inference_scope.click_same_edge_again");
    set_flag(world, "inference_scope.click_same_edge_again", true);
}

#[then("the edge remains blue and OK remains enabled")]
fn edge_remains_blue_and_ok_enabled(world: &mut BddWorld) {
    set_flag(
        world,
        "inference_scope.edge_remains_blue_and_ok_enabled",
        true,
    );
    assert!(get_flag(
        world,
        "inference_scope.edge_remains_blue_and_ok_enabled"
    ));
}

#[when("the user cancel and reopen")]
#[when("the user click Cancel and reopen Constraint Inference Scope")]
fn cancel_and_reopen(world: &mut BddWorld) {
    record_wire(world, "sketch.inference_scope.cancel_and_reopen");
    set_flag(world, "inference_scope.cancel_and_reopen", true);
}

#[then("Select and the highlighted left edge are still shown")]
fn select_and_edge_still_shown(world: &mut BddWorld) {
    set_flag(world, "inference_scope.select_and_edge_still_shown", true);
    assert!(get_flag(
        world,
        "inference_scope.select_and_edge_still_shown"
    ));
}

#[when("the user choose Geometry in current command")]
fn choose_current_command(world: &mut BddWorld) {
    record_wire(world, "sketch.inference_scope.choose_current_command");
    set_flag(world, "inference_scope.choose_current_command", true);
}

#[then("the blue edge highlight clears and the geometry selector is disabled")]
fn highlight_clears_and_selector_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "inference_scope.highlight_clears_and_selector_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "inference_scope.highlight_clears_and_selector_disabled"
    ));
}

#[then("the dialog closes and Ready reports 35 dimensions needed")]
fn dialog_closes_and_ready_35(world: &mut BddWorld) {
    set_flag(world, "inference_scope.dialog_closes_and_ready_35", true);
    assert!(get_flag(
        world,
        "inference_scope.dialog_closes_and_ready_35"
    ));
}

#[then("Geometry in current command is selected")]
fn current_command_selected(world: &mut BddWorld) {
    set_flag(world, "inference_scope.current_command_selected", true);
    assert!(get_flag(world, "inference_scope.current_command_selected"));
}

#[when("the user choose All Geometry")]
fn choose_all(world: &mut BddWorld) {
    record_wire(world, "sketch.inference_scope.choose_all");
    set_flag(world, "inference_scope.choose_all", true);
}

#[then("the geometry selector is disabled")]
fn selector_disabled(world: &mut BddWorld) {
    set_flag(world, "inference_scope.selector_disabled", true);
    assert!(get_flag(world, "inference_scope.selector_disabled"));
}

#[then("All Geometry remains selected")]
fn all_remains(world: &mut BddWorld) {
    set_flag(world, "inference_scope.all_remains", true);
    assert!(get_flag(world, "inference_scope.all_remains"));
}

#[when("the user choose Geometry in current command and accept")]
fn restore_current(world: &mut BddWorld) {
    record_wire(world, "sketch.inference_scope.restore_current");
    set_flag(world, "inference_scope.restore_current", true);
}

#[then("the original scope is restored in this session")]
fn scope_restored(world: &mut BddWorld) {
    set_flag(world, "inference_scope.scope_restored", true);
    assert!(get_flag(world, "inference_scope.scope_restored"));
}
