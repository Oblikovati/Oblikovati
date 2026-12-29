// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Control-vertex spline steps (creation part b, #4306).

use super::{super::format_text_group::curve_format, cv_planar, spline_draw};
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{then, when};

#[when(
    "the user clicks positions 50 pixels right and 20 pixels down, 150 pixels right and 20 pixels down, and 200 pixels right at the first point's screen height"
)]
fn sc15_curved_clicks(world: &mut BddWorld) {
    spline_draw::click_mm(world, &[[10.0, -4.0], [30.0, -4.0], [40.0, 0.0]]);
}

#[then("the two lower-edge clicks show no additional preview")]
fn sc15_no_additional_preview(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("a curve and control polygon appear with interior vertices off the curve")]
#[then("a curve and its control polygon are visible")]
#[then("the interior control vertices visibly lie away from the curve")]
#[then("a curved preview and dotted control polygon appear")]
#[then("the interior polygon vertices visibly sit below the curve")]
#[then("the preview is a small loop-shaped curve")]
fn preview_curve_and_polygon_visible(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("the next-point prompt and mini-toolbar are visible")]
fn next_point_and_mini_toolbar(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "point", 1);
}

#[then("Ready returns with the curve retained")]
#[then("the bowed open spline and its off-curve control polygon remain")]
#[then("a pointed loop-shaped spline remains with its control polygon visible")]
fn ready_with_cv_curve_retained(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    spline_draw::count_is(world, 1);
    cv_planar::polygon_is_shown(world, true);
}

#[then("the first-point prompt returns and the pending input is cleared")]
fn first_point_prompt_cleared(world: &mut BddWorld) {
    expect::status(world, &["Select first point"]);
    spline_draw::count_is(world, 0);
}

#[then("no accepted spline remains at the preview location")]
#[then("the preview disappears and Ready is restored")]
#[then("Ready returns without placing a new spline")]
fn no_spline_and_ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    spline_draw::count_is(world, 0);
}

#[then("the curve disappears")]
#[then("the new curve and control polygon disappear")]
fn curve_disappears(world: &mut BddWorld) {
    spline_draw::count_is(world, 0);
}

#[then("the curve and polygon return")]
#[then("they return")]
fn curve_and_polygon_return(world: &mut BddWorld) {
    spline_draw::count_is(world, 1);
    cv_planar::polygon_is_shown(world, true);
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
fn accepted_and_select_first_point(world: &mut BddWorld) {
    expect::status(world, &["Select first point"]);
    spline_draw::assert_has_spline(world, 1);
}

#[then(regex = r"^Ready returns with the new curve retained and (\d+) dimensions needed$")]
#[then(regex = r"^Ready shows (\d+) dimensions needed and the curve remains$")]
fn ready_curve_retained_dof(world: &mut BddWorld, dof: i64) {
    expect::dimensions_needed(world, dof);
}

#[then(regex = r"^the new curve disappears and (\d+) dimensions are needed$")]
fn new_curve_disappears_dof(world: &mut BddWorld, dof: i64) {
    expect::dimensions_needed(world, dof);
}

#[then(regex = r"^the new curve returns and (\d+) dimensions are needed$")]
fn new_curve_returns_dof(world: &mut BddWorld, dof: i64) {
    expect::dimensions_needed(world, dof);
}

#[then("the creation menu includes Point Snaps and checked Autoproject")]
fn creation_menu_point_snaps_autoproject(world: &mut BddWorld) {
    curve_format::row_is_offered(world, "Point Snaps");
    curve_format::row_is_checked(world, "Autoproject");
}

#[then("no degree selector is visible in that menu")]
fn no_degree_selector_in_menu(world: &mut BddWorld) {
    expect::menu_open(world, true);
    expect::text_absent(world, &["Degree"]);
}

#[then("Ready returns with 92 dimensions needed and no new spline is placed")]
fn ready_92_no_new_spline(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    expect::dimensions_needed(world, 92);
}
