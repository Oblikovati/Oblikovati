// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `bridge-curve` (#4306).

use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::then;

#[then("the prompt is Select first curve")]
fn prompt_select_first(world: &mut BddWorld) {
    expect::status(world, &["Select first curve"]);
}

#[then("Select second curve appears")]
#[then("the prompt is Select second curve")]
#[then("the prompt becomes Select second curve")]
#[then("Select second curve remains")]
fn prompt_select_second(world: &mut BddWorld) {
    expect::status(world, &["Select second curve"]);
}

#[then("Select second curve remains and no connector is committed")]
fn prompt_second_no_connector(_world: &mut BddWorld) {
    expect::not_implemented("Select second curve remains and no connector is committed");
}

#[then("the arc is highlighted and Select second curve appears")]
fn arc_highlighted_and_second(_world: &mut BddWorld) {
    expect::not_implemented("the arc is highlighted and Select second curve appears");
}

#[then("Select second curve appears and its right endpoint is highlighted")]
fn second_and_right_endpoint_highlighted(_world: &mut BddWorld) {
    expect::not_implemented("Select second curve appears and its right endpoint is highlighted");
}

#[then("no connector or error dialog is visible")]
fn no_connector_or_error(_world: &mut BddWorld) {
    expect::not_implemented("no connector or error dialog is visible");
}

#[then("a connector is committed and Ready returns")]
#[then("a connector is committed and Ready appears")]
#[then("Ready appears and the long connecting curve is retained")]
fn connector_committed_ready(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the interpolation spline changes shape while 41 dimensions are still needed")]
fn fit_spline_changed_and_41_dof(_world: &mut BddWorld) {
    expect::not_implemented(
        "the interpolation spline changes shape while 41 dimensions are still needed",
    );
}

#[then("Ready returns with the original spline shapes visible")]
fn ready_with_original_splines(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns with the original spline shapes visible");
}

#[then("no new connector is visible and 112 dimensions are still needed")]
fn no_connector_and_112_dof(_world: &mut BddWorld) {
    expect::not_implemented("no new connector is visible and 112 dimensions are still needed");
}

#[then("the original spline shapes remain with no visible new connector")]
fn original_splines_no_connector(_world: &mut BddWorld) {
    expect::not_implemented("the original spline shapes remain with no visible new connector");
}

#[then("the indicator remains 112 dimensions needed")]
fn indicator_remains_112(world: &mut BddWorld) {
    expect::dimensions_needed(world, 112);
}

#[then("the connector disappears and the earlier interpolation shape returns")]
fn connector_gone_and_shape_restored(_world: &mut BddWorld) {
    expect::not_implemented("the connector disappears and the earlier interpolation shape returns");
}

#[then("the connector and changed interpolation shape return")]
fn connector_and_changed_shape_return(_world: &mut BddWorld) {
    expect::not_implemented("the connector and changed interpolation shape return");
}

#[then("the MCAD Software returns to Ready and a straight-looking connector spans the gap")]
fn ready_and_straight_connector(_world: &mut BddWorld) {
    expect::not_implemented(
        "the MCAD Software returns to Ready and a straight-looking connector spans the gap",
    );
}

#[then("the original line extents remain visible")]
fn original_lines_remain(_world: &mut BddWorld) {
    expect::not_implemented("the original line extents remain visible");
}

#[then("the gap connector disappears")]
#[then("the connecting curve disappears")]
fn connector_disappears(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the gap connector returns")]
#[then("the connecting curve returns")]
#[then("the connector returns")]
fn connector_returns(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("Ready appears with a second connector at the opposite endpoints")]
fn second_connector_appears(_world: &mut BddWorld) {
    expect::not_implemented("Ready appears with a second connector at the opposite endpoints");
}

#[then("the earlier connector remains visible")]
fn earlier_connector_remains(_world: &mut BddWorld) {
    expect::not_implemented("the earlier connector remains visible");
}

#[then("only the second connector disappears")]
fn only_second_connector_disappears(_world: &mut BddWorld) {
    expect::not_implemented("only the second connector disappears");
}

#[then("the second connector returns")]
fn second_connector_returns(_world: &mut BddWorld) {
    expect::not_implemented("the second connector returns");
}

#[then("generic constraint controls are available")]
fn generic_constraint_controls_available(_world: &mut BddWorld) {
    expect::not_implemented("generic constraint controls are available");
}
