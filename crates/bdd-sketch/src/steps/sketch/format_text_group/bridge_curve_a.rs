// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `bridge-curve` (#4306).

use super::bridge_tool::{self, ARCS, End, LINES, RIGHT_ARCS, SPLINES};
use crate::steps::expect;
use crate::steps::sketch::{pick, trace};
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
fn prompt_second_no_connector(world: &mut BddWorld) {
    expect::status(world, &["Select second curve"]);
    trace::is_unchanged(world);
}

#[then("the arc is highlighted and Select second curve appears")]
fn arc_highlighted_and_second(world: &mut BddWorld) {
    bridge_tool::asks_for_second(world);
    let at = bridge_tool::place_near(world, bridge_tool::LOWER_ARC, End::Right);
    pick::has_selection_color(world, at, true);
}

#[then("Select second curve appears and its right endpoint is highlighted")]
fn second_and_right_endpoint_highlighted(world: &mut BddWorld) {
    bridge_tool::asks_for_second(world);
    let at = bridge_tool::end_place(world, bridge_tool::LOWER_ARC, End::Right);
    pick::has_selection_color(world, at, true);
}

#[then("no connector or error dialog is visible")]
fn no_connector_or_error(world: &mut BddWorld) {
    trace::is_unchanged(world);
    expect::no_dialog_except(world, &["Bridge Curve"]);
}

#[then("a connector is committed and Ready returns")]
fn spline_connector_committed(world: &mut BddWorld) {
    bridge_tool::connects(world, SPLINES);
}

#[then("a connector is committed and Ready appears")]
#[then("Ready appears and the long connecting curve is retained")]
fn connector_committed_ready(world: &mut BddWorld) {
    bridge_tool::connects(world, ARCS);
    bridge_tool::keeps_sources(world, "arc");
}

#[then("the interpolation spline changes shape while 41 dimensions are still needed")]
fn fit_spline_changed_and_41_dof(world: &mut BddWorld) {
    bridge_tool::fit_spline_is_changed(world);
    expect::dimensions_needed(world, 41);
}

#[then("Ready returns with the original spline shapes visible")]
fn ready_with_original_splines(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    trace::is_unchanged(world);
}

#[then("no new connector is visible and 112 dimensions are still needed")]
fn no_connector_and_112_dof(world: &mut BddWorld) {
    trace::is_unchanged(world);
    expect::dimensions_needed(world, 112);
}

#[then("the original spline shapes remain with no visible new connector")]
fn original_splines_no_connector(world: &mut BddWorld) {
    trace::is_unchanged(world);
}

#[then("the indicator remains 112 dimensions needed")]
fn indicator_remains_112(world: &mut BddWorld) {
    expect::dimensions_needed(world, 112);
}

#[then("the connector disappears and the earlier interpolation shape returns")]
fn connector_gone_and_shape_restored(world: &mut BddWorld) {
    bridge_tool::is_there(world, false);
    trace::is_reverted(world);
}

#[then("the connector and changed interpolation shape return")]
fn connector_and_changed_shape_return(world: &mut BddWorld) {
    bridge_tool::is_there(world, true);
    trace::came_back(world);
    bridge_tool::fit_spline_is_changed(world);
}

#[then("the MCAD Software returns to Ready and a straight-looking connector spans the gap")]
fn ready_and_straight_connector(world: &mut BddWorld) {
    bridge_tool::connects(world, LINES);
    let places = bridge_tool::connector_places(world);
    let level = places[0][1];
    let is_level = |at: &[f64; 2]| (at[1] - level).abs() < trace::SAME_CM;
    assert!(
        places.iter().all(is_level),
        "connector: expected a level line, got {places:?}"
    );
}

#[then("the original line extents remain visible")]
fn original_lines_remain(world: &mut BddWorld) {
    bridge_tool::keeps_sources(world, "line");
}

#[then("the gap connector disappears")]
#[then("the connecting curve disappears")]
fn connector_disappears(world: &mut BddWorld) {
    bridge_tool::is_there(world, false);
    trace::is_reverted(world);
}

#[then("the gap connector returns")]
#[then("the connecting curve returns")]
#[then("the connector returns")]
fn connector_returns(world: &mut BddWorld) {
    bridge_tool::is_there(world, true);
    trace::came_back(world);
}

#[then("Ready appears with a second connector at the opposite endpoints")]
fn second_connector_appears(world: &mut BddWorld) {
    bridge_tool::connects(world, RIGHT_ARCS);
}

#[then("the earlier connector remains visible")]
fn earlier_connector_remains(world: &mut BddWorld) {
    bridge_tool::keeps_sources(world, "controlPointSpline");
}

#[then("only the second connector disappears")]
fn only_second_connector_disappears(world: &mut BddWorld) {
    bridge_tool::is_there(world, false);
    trace::is_unchanged(world);
}

#[then("the second connector returns")]
fn second_connector_returns(world: &mut BddWorld) {
    bridge_tool::is_there(world, true);
    trace::came_back(world);
}

#[then("generic constraint controls are available")]
fn generic_constraint_controls_available(world: &mut BddWorld) {
    expect::menu_open(world, true);
    expect::text_shown(world, &["Delete", "Hide"]);
}
