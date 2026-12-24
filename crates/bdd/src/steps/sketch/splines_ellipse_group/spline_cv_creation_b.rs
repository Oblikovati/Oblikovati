// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Control-vertex spline steps (creation part b, #4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{then, when};

#[when(
    "the user clicks positions 50 pixels right and 20 pixels down, 150 pixels right and 20 pixels down, and 200 pixels right at the first point's screen height"
)]
fn sc15_curved_clicks(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[then("the two lower-edge clicks show no additional preview")]
fn sc15_no_additional_preview(_world: &mut BddWorld) {
    expect::not_implemented("the two lower-edge clicks show no additional preview");
}

#[then("a curve and control polygon appear with interior vertices off the curve")]
#[then("a curve and its control polygon are visible")]
#[then("the interior control vertices visibly lie away from the curve")]
#[then("a curved preview and dotted control polygon appear")]
#[then("the interior polygon vertices visibly sit below the curve")]
#[then("the preview is a small loop-shaped curve")]
fn preview_curve_and_polygon_visible(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the next-point prompt and mini-toolbar are visible")]
fn next_point_and_mini_toolbar(_world: &mut BddWorld) {
    expect::not_implemented("the next-point prompt and mini-toolbar are visible");
}

#[then("Ready returns with the curve retained")]
#[then("the bowed open spline and its off-curve control polygon remain")]
#[then("a pointed loop-shaped spline remains with its control polygon visible")]
fn ready_with_cv_curve_retained(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the first-point prompt returns and the pending input is cleared")]
fn first_point_prompt_cleared(_world: &mut BddWorld) {
    expect::not_implemented("the first-point prompt returns and the pending input is cleared");
}

#[then("no accepted spline remains at the preview location")]
#[then("the preview disappears and Ready is restored")]
#[then("Ready returns without placing a new spline")]
fn no_spline_and_ready(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the curve disappears")]
#[then("the new curve and control polygon disappear")]
fn curve_disappears(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the curve and polygon return")]
#[then("they return")]
fn curve_and_polygon_return(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("Select first point is displayed")]
#[then("Select first point remains")]
fn select_first_point_shown(world: &mut BddWorld) {
    expect::status(world, &["Select first point"]);
}

#[then("the menu closes while Select first point remains")]
fn select_first_point_shown_2(world: &mut BddWorld) {
    expect::menu_open(world, false);
    expect::status(world, &["Select first point"]);
}

#[then("the result is accepted and Select first point returns")]
#[then("Select first point returns with the curve accepted")]
#[then("the curve is accepted and Select first point returns")]
fn accepted_and_select_first_point(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then(regex = r"^Ready returns with the new curve retained and (\d+) dimensions needed$")]
#[then(regex = r"^Ready shows (\d+) dimensions needed and the curve remains$")]
fn ready_curve_retained_dof(world: &mut BddWorld, dof: usize) {
    common::verify_dof_within_bound(world, dof);
}

#[then(regex = r"^the new curve disappears and (\d+) dimensions are needed$")]
fn new_curve_disappears_dof(world: &mut BddWorld, dof: usize) {
    common::verify_dof_within_bound(world, dof);
}

#[then(regex = r"^the new curve returns and (\d+) dimensions are needed$")]
fn new_curve_returns_dof(world: &mut BddWorld, dof: usize) {
    common::verify_dof_within_bound(world, dof);
}

#[then("the creation menu includes Point Snaps and checked Autoproject")]
fn creation_menu_point_snaps_autoproject(_world: &mut BddWorld) {
    expect::not_implemented("the creation menu includes Point Snaps and checked Autoproject");
}

#[then("no degree selector is visible in that menu")]
fn no_degree_selector_in_menu(_world: &mut BddWorld) {
    expect::not_implemented("no degree selector is visible in that menu");
}

#[then("Ready returns with 92 dimensions needed and no new spline is placed")]
fn ready_92_no_new_spline(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns with 92 dimensions needed and no new spline is placed");
}
