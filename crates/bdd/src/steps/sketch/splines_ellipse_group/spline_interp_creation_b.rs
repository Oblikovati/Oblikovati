// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Interpolation spline steps (creation part b, #4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the curved spline remains through the visible fit-point markers")]
#[then("the accepted bowed curve remains with its middle fit point visible")]
fn curved_spline_remains(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("Create Spline reports that at least two points were not defined")]
fn create_spline_reports_min_points(_world: &mut BddWorld) {
    expect::not_implemented("Create Spline reports that at least two points were not defined");
}

#[then("the first-point prompt returns without retaining that pending input")]
fn first_point_prompt_returns_clean(_world: &mut BddWorld) {
    expect::not_implemented("the first-point prompt returns without retaining that pending input");
}

#[then("the pending preview disappears and Ready returns")]
fn preview_disappears_ready(_world: &mut BddWorld) {
    expect::not_implemented("the pending preview disappears and Ready returns");
}

#[then("the new spline disappears")]
#[then("the result disappears")]
fn spline_disappears(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the spline returns")]
#[then("the visible result returns")]
fn spline_returns(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the curve is committed and the first-point prompt returns")]
#[then("the result is retained and creation requests another first point")]
#[then("the curved result is retained and the first-point prompt returns")]
#[then("the two-point result remains and the first-point prompt returns")]
#[then("a straight continuation is retained and the first-point prompt returns")]
#[then("the new curved spline remains and the first-point prompt repeats")]
fn curve_committed_and_restarts(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("Ready returns with the committed curve retained")]
#[then("Ready appears and the result remains")]
#[then("Ready appears with the continuation retained")]
fn ready_with_curve_retained(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("a straight-looking preview and completion mini-toolbar appear")]
fn straight_preview_and_mini_toolbar(_world: &mut BddWorld) {
    expect::not_implemented("a straight-looking preview and completion mini-toolbar appear");
}

#[then("a loop-shaped preview appears while the next-point prompt remains")]
fn loop_preview_and_next_prompt(_world: &mut BddWorld) {
    expect::not_implemented("a loop-shaped preview appears while the next-point prompt remains");
}

#[then("Ready appears with 68 dimensions needed")]
fn ready_68_dof(world: &mut BddWorld) {
    expect::dimensions_needed(world, 68);
}

#[then("the curve remains beside the earlier two-point result")]
fn two_splines_remain(_world: &mut BddWorld) {
    expect::not_implemented("the curve remains beside the earlier two-point result");
}

#[then("the result remains at Ready with 76 dimensions needed")]
fn ready_76_dof(_world: &mut BddWorld) {
    expect::not_implemented("the result remains at Ready with 76 dimensions needed");
}

#[given("the user measures the resulting curve and closes Measure")]
fn measure_and_close(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given("Measure has closed after the two-point result inspection")]
fn measure_closed(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[when("the user presses M and select its curve")]
fn press_m_and_select_curve(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[then("Measure identifies Curve with Length 3.865 mm")]
fn measure_identifies_3865(world: &mut BddWorld) {
    expect::text_shown(world, &["Curve with Length", "3.865 mm"]);
}

#[then("no spline subtype or straightness classification is exposed")]
fn no_spline_subtype_exposed(_world: &mut BddWorld) {
    expect::not_implemented("no spline subtype or straightness classification is exposed");
}

#[then("the panel closes and the result remains")]
fn measure_panel_closes(_world: &mut BddWorld) {
    expect::not_implemented("the panel closes and the result remains");
}
