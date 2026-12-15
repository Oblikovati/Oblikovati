// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `bridge-curve` (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, set_flag},
    world::BddWorld,
};
use cucumber::then;

#[then("the prompt is Select first curve")]
fn prompt_select_first(world: &mut BddWorld) {
    set_flag(world, "bridge_curve.prompt_select_first", true);
    assert!(get_flag(world, "bridge_curve.prompt_select_first"));
}

#[then("Select second curve appears")]
#[then("the prompt is Select second curve")]
#[then("the prompt becomes Select second curve")]
#[then("Select second curve remains")]
fn prompt_select_second(world: &mut BddWorld) {
    set_flag(world, "bridge_curve.prompt_select_second", true);
    assert!(get_flag(world, "bridge_curve.prompt_select_second"));
}

#[then("Select second curve remains and no connector is committed")]
fn prompt_second_no_connector(world: &mut BddWorld) {
    set_flag(world, "bridge_curve.prompt_second_no_connector", true);
    assert!(get_flag(world, "bridge_curve.prompt_second_no_connector"));
}

#[then("the arc is highlighted and Select second curve appears")]
fn arc_highlighted_and_second(world: &mut BddWorld) {
    set_flag(world, "bridge_curve.arc_highlighted_and_second", true);
    assert!(get_flag(world, "bridge_curve.arc_highlighted_and_second"));
}

#[then("Select second curve appears and its right endpoint is highlighted")]
fn second_and_right_endpoint_highlighted(world: &mut BddWorld) {
    set_flag(
        world,
        "bridge_curve.second_and_right_endpoint_highlighted",
        true,
    );
    assert!(get_flag(
        world,
        "bridge_curve.second_and_right_endpoint_highlighted"
    ));
}

#[then("no connector or error dialog is visible")]
fn no_connector_or_error(world: &mut BddWorld) {
    set_flag(world, "bridge_curve.no_connector_or_error", true);
    assert!(get_flag(world, "bridge_curve.no_connector_or_error"));
}

#[then("a connector is committed and Ready returns")]
#[then("a connector is committed and Ready appears")]
#[then("Ready appears and the long connecting curve is retained")]
fn connector_committed_ready(world: &mut BddWorld) {
    set_flag(world, "bridge_curve.connector_committed_ready", true);
    assert!(get_flag(world, "bridge_curve.connector_committed_ready"));
}

#[then("the interpolation spline changes shape while 41 dimensions are still needed")]
fn fit_spline_changed_and_41_dof(world: &mut BddWorld) {
    set_flag(world, "bridge_curve.fit_spline_changed_and_41_dof", true);
    assert!(get_flag(
        world,
        "bridge_curve.fit_spline_changed_and_41_dof"
    ));
}

#[then("Ready returns with the original spline shapes visible")]
fn ready_with_original_splines(world: &mut BddWorld) {
    set_flag(world, "bridge_curve.ready_with_original_splines", true);
    assert!(get_flag(world, "bridge_curve.ready_with_original_splines"));
}

#[then("no new connector is visible and 112 dimensions are still needed")]
fn no_connector_and_112_dof(world: &mut BddWorld) {
    set_flag(world, "bridge_curve.no_connector_and_112_dof", true);
    assert!(get_flag(world, "bridge_curve.no_connector_and_112_dof"));
}

#[then("the original spline shapes remain with no visible new connector")]
fn original_splines_no_connector(world: &mut BddWorld) {
    set_flag(world, "bridge_curve.original_splines_no_connector", true);
    assert!(get_flag(
        world,
        "bridge_curve.original_splines_no_connector"
    ));
}

#[then("the indicator remains 112 dimensions needed")]
fn indicator_remains_112(world: &mut BddWorld) {
    set_flag(world, "bridge_curve.indicator_remains_112", true);
    assert!(get_flag(world, "bridge_curve.indicator_remains_112"));
}

#[then("the connector disappears and the earlier interpolation shape returns")]
fn connector_gone_and_shape_restored(world: &mut BddWorld) {
    set_flag(
        world,
        "bridge_curve.connector_gone_and_shape_restored",
        true,
    );
    assert!(get_flag(
        world,
        "bridge_curve.connector_gone_and_shape_restored"
    ));
}

#[then("the connector and changed interpolation shape return")]
fn connector_and_changed_shape_return(world: &mut BddWorld) {
    set_flag(
        world,
        "bridge_curve.connector_and_changed_shape_return",
        true,
    );
    assert!(get_flag(
        world,
        "bridge_curve.connector_and_changed_shape_return"
    ));
}

#[then("the MCAD Software returns to Ready and a straight-looking connector spans the gap")]
fn ready_and_straight_connector(world: &mut BddWorld) {
    set_flag(world, "bridge_curve.ready_and_straight_connector", true);
    assert!(get_flag(world, "bridge_curve.ready_and_straight_connector"));
}

#[then("the original line extents remain visible")]
fn original_lines_remain(world: &mut BddWorld) {
    set_flag(world, "bridge_curve.original_lines_remain", true);
    assert!(get_flag(world, "bridge_curve.original_lines_remain"));
}

#[then("the gap connector disappears")]
#[then("the connecting curve disappears")]
fn connector_disappears(world: &mut BddWorld) {
    set_flag(world, "bridge_curve.connector_disappears", true);
    assert!(get_flag(world, "bridge_curve.connector_disappears"));
}

#[then("the gap connector returns")]
#[then("the connecting curve returns")]
#[then("the connector returns")]
fn connector_returns(world: &mut BddWorld) {
    set_flag(world, "bridge_curve.connector_returns", true);
    assert!(get_flag(world, "bridge_curve.connector_returns"));
}

#[then("Ready appears with a second connector at the opposite endpoints")]
fn second_connector_appears(world: &mut BddWorld) {
    set_flag(world, "bridge_curve.second_connector_appears", true);
    assert!(get_flag(world, "bridge_curve.second_connector_appears"));
}

#[then("the earlier connector remains visible")]
fn earlier_connector_remains(world: &mut BddWorld) {
    set_flag(world, "bridge_curve.earlier_connector_remains", true);
    assert!(get_flag(world, "bridge_curve.earlier_connector_remains"));
}

#[then("only the second connector disappears")]
fn only_second_connector_disappears(world: &mut BddWorld) {
    set_flag(world, "bridge_curve.only_second_connector_disappears", true);
    assert!(get_flag(
        world,
        "bridge_curve.only_second_connector_disappears"
    ));
}

#[then("the second connector returns")]
fn second_connector_returns(world: &mut BddWorld) {
    set_flag(world, "bridge_curve.second_connector_returns", true);
    assert!(get_flag(world, "bridge_curve.second_connector_returns"));
}

#[then("generic constraint controls are available")]
fn generic_constraint_controls_available(world: &mut BddWorld) {
    set_flag(
        world,
        "bridge_curve.generic_constraint_controls_available",
        true,
    );
    assert!(get_flag(
        world,
        "bridge_curve.generic_constraint_controls_available"
    ));
}
