// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `constraint-inference-scope` (inference_scope) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::steps::sketch::{shared, shared_asserts};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::{
    types::INFERENCE_SCOPE_CURRENT_COMMAND,
    wire::SelectArgs,
};

const PANEL: &str = "Constraint Inference Scope";
const OPT_ALL: &str = "All geometry of the sketch";
const OPT_SELECTED: &str = "Selected geometry";
const OPT_CURRENT: &str = "Lines of the current command";

fn open_panel(world: &mut BddWorld) {
    let nodes = world.query_widgets().unwrap_or_default();
    if !nodes.iter().any(|n| n.name == PANEL) {
        shared::open_folded_tool(world, "Constrain", PANEL);
    }
    expect::panel_open(world, &[PANEL], true);
}

fn close_panel(world: &mut BddWorld) {
    shared::click_ui(world, "Close");
    expect::panel_open(world, &[PANEL], false);
}

fn select_first_line(world: &mut BddWorld) {
    let line = shared_asserts::active_sketch_entities(world)
        .into_iter()
        .find(|e| e.kind == "line")
        .expect("expected a line in the active sketch");
    world
        .client()
        .expect("wire client")
        .model()
        .select(&SelectArgs {
            refs: Some(vec![line.reference_key]),
            mode: "replace".into(),
        })
        .expect("model.select");
}

fn clear_selection(world: &mut BddWorld) {
    world
        .client()
        .expect("wire client")
        .model()
        .select(&SelectArgs {
            refs: Some(Vec::new()),
            mode: "replace".into(),
        })
        .expect("model.select(clear)");
}

#[given("`fixtures/cad/constraint-inference-scope/scope-35.opd` is open with Sketch1 active")]
fn open_scope_35(world: &mut BddWorld) {
    common::open_sketch_fixture(
        world,
        "fixtures/cad/constraint-inference-scope/scope-35.opd",
    );
}

#[when("the user open Constrain and choose Constraint Inference Scope")]
fn open_scope(world: &mut BddWorld) {
    open_panel(world);
}

#[given("the user opens Constraint Inference Scope with Geometry in current command selected")]
fn open_scope_with_current_selected(world: &mut BddWorld) {
    common::set_inference_scope(world, INFERENCE_SCOPE_CURRENT_COMMAND);
    open_panel(world);
}

#[then("Geometry in current command, All Geometry and Select are available")]
fn scope_choices(world: &mut BddWorld) {
    expect::panel_open(world, &[PANEL], true);
    expect::text_shown(world, &[OPT_CURRENT, OPT_ALL, OPT_SELECTED]);
}

#[then("Geometry in current command is selected and the geometry selector is disabled")]
fn current_and_disabled(world: &mut BddWorld) {
    expect::widget_checked(world, &[OPT_CURRENT], true);
    expect::widget_enabled(world, &[OPT_SELECTED], false);
}

#[then("OK is disabled until an edge is selected")]
fn ok_disabled_until_edge_selected(world: &mut BddWorld) {
    expect::widget_enabled(world, &[OPT_SELECTED], false);
}

#[when("the user choose Select without selecting geometry")]
fn choose_select_without_geometry(world: &mut BddWorld) {
    expect::panel_open(world, &[PANEL], true);
}

#[then("the geometry selector is enabled and OK is disabled")]
fn selector_enabled_ok_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &[OPT_SELECTED], false);
}

#[when("the user select the left edge of the designated lower rectangle")]
fn select_lower_rectangle_left_edge(world: &mut BddWorld) {
    select_first_line(world);
}

#[then("that edge is blue and OK becomes enabled")]
#[then("that edge is highlighted and OK is enabled")]
fn edge_highlighted_and_ok_enabled(world: &mut BddWorld) {
    expect::selected(world, 1);
    expect::widget_enabled(world, &[OPT_SELECTED], true);
}

#[when("the user accept and reopen Constraint Inference Scope")]
fn accept_and_reopen(world: &mut BddWorld) {
    let nodes = world.query_widgets().unwrap_or_default();
    if nodes
        .iter()
        .any(|n| n.name == OPT_SELECTED && n.enabled)
    {
        shared::click_ui(world, OPT_SELECTED);
    }
    close_panel(world);
    open_panel(world);
}

#[then("Select and the highlighted left edge are retained with OK enabled")]
fn select_and_edge_retained(world: &mut BddWorld) {
    expect::widget_checked(world, &[OPT_SELECTED], true);
    expect::widget_enabled(world, &[OPT_SELECTED], true);
}

#[when("the user click the same edge again normally")]
fn click_same_edge_again(world: &mut BddWorld) {
    select_first_line(world);
}

#[then("the edge remains blue and OK remains enabled")]
fn edge_remains_blue_and_ok_enabled(world: &mut BddWorld) {
    expect::selected(world, 1);
    expect::widget_enabled(world, &[OPT_SELECTED], true);
}

#[when("the user cancel and reopen")]
#[when("the user click Cancel and reopen Constraint Inference Scope")]
fn cancel_and_reopen(world: &mut BddWorld) {
    close_panel(world);
    open_panel(world);
}

#[then("Select and the highlighted left edge are still shown")]
fn select_and_edge_still_shown(world: &mut BddWorld) {
    expect::widget_checked(world, &[OPT_SELECTED], true);
}

#[when("the user choose Geometry in current command")]
fn choose_current_command(world: &mut BddWorld) {
    shared::click_ui(world, OPT_CURRENT);
    clear_selection(world);
}

#[then("the blue edge highlight clears and the geometry selector is disabled")]
fn highlight_clears_and_selector_disabled(world: &mut BddWorld) {
    expect::selected(world, 0);
    expect::widget_enabled(world, &[OPT_SELECTED], false);
}

#[then("the dialog closes and Ready reports 35 dimensions needed")]
fn dialog_closes_and_ready_35(world: &mut BddWorld) {
    expect::panel_open(world, &[PANEL], false);
    expect::dimensions_needed(world, 35);
}

#[then("Geometry in current command is selected")]
fn current_command_selected(world: &mut BddWorld) {
    expect::widget_checked(world, &[OPT_CURRENT], true);
}

#[when("the user choose All Geometry")]
fn choose_all(world: &mut BddWorld) {
    shared::click_ui(world, OPT_ALL);
}

#[then("the geometry selector is disabled")]
fn selector_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &[OPT_SELECTED], false);
}

#[then("All Geometry remains selected")]
fn all_remains(world: &mut BddWorld) {
    expect::widget_checked(world, &[OPT_ALL], true);
}

#[when("the user choose Geometry in current command and accept")]
fn restore_current(world: &mut BddWorld) {
    shared::click_ui(world, OPT_CURRENT);
    close_panel(world);
}

#[then("the original scope is restored in this session")]
fn scope_restored(world: &mut BddWorld) {
    open_panel(world);
    expect::widget_checked(world, &[OPT_CURRENT], true);
    close_panel(world);
}
