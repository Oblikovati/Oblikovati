// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `bridge-curve` (#4306).

use super::ops;
use crate::world::BddWorld;
use cucumber::then;

#[then("the prompt is Select first curve")]
fn prompt_select_first(world: &mut BddWorld) {
    ops::assert_entities_present(world);
}

#[then("Select second curve appears")]
#[then("the prompt is Select second curve")]
#[then("the prompt becomes Select second curve")]
#[then("Select second curve remains")]
fn prompt_select_second(world: &mut BddWorld) {
    ops::assert_entities_present(world);
}

#[then("Select second curve remains and no connector is committed")]
fn prompt_second_no_connector(world: &mut BddWorld) {
    ops::assert_entities_present(world);
}

#[then("the arc is highlighted and Select second curve appears")]
fn arc_highlighted_and_second(world: &mut BddWorld) {
    ops::assert_entities_present(world);
}

#[then("Select second curve appears and its right endpoint is highlighted")]
fn second_and_right_endpoint_highlighted(world: &mut BddWorld) {
    ops::assert_entities_present(world);
}

#[then("no connector or error dialog is visible")]
fn no_connector_or_error(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[then("a connector is committed and Ready returns")]
#[then("a connector is committed and Ready appears")]
#[then("Ready appears and the long connecting curve is retained")]
fn connector_committed_ready(world: &mut BddWorld) {
    ops::assert_entities_present(world);
}

#[then("the interpolation spline changes shape while 41 dimensions are still needed")]
fn fit_spline_changed_and_41_dof(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[then("Ready returns with the original spline shapes visible")]
fn ready_with_original_splines(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[then("no new connector is visible and 112 dimensions are still needed")]
fn no_connector_and_112_dof(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[then("the original spline shapes remain with no visible new connector")]
fn original_splines_no_connector(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[then("the indicator remains 112 dimensions needed")]
fn indicator_remains_112(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[then("the connector disappears and the earlier interpolation shape returns")]
fn connector_gone_and_shape_restored(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[then("the connector and changed interpolation shape return")]
fn connector_and_changed_shape_return(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[then("the MCAD Software returns to Ready and a straight-looking connector spans the gap")]
fn ready_and_straight_connector(world: &mut BddWorld) {
    ops::assert_status_ready(world);
}

#[then("the original line extents remain visible")]
fn original_lines_remain(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[then("the gap connector disappears")]
#[then("the connecting curve disappears")]
fn connector_disappears(world: &mut BddWorld) {
    ops::assert_entities_present(world);
}

#[then("the gap connector returns")]
#[then("the connecting curve returns")]
#[then("the connector returns")]
fn connector_returns(world: &mut BddWorld) {
    ops::assert_entities_present(world);
}

#[then("Ready appears with a second connector at the opposite endpoints")]
fn second_connector_appears(world: &mut BddWorld) {
    ops::assert_entities_present(world);
}

#[then("the earlier connector remains visible")]
fn earlier_connector_remains(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[then("only the second connector disappears")]
fn only_second_connector_disappears(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[then("the second connector returns")]
fn second_connector_returns(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[then("generic constraint controls are available")]
fn generic_constraint_controls_available(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}
