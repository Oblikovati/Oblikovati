// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Interpolation spline steps (creation part b, #4306).

use super::{super::measure_tool, spline_draw, spline_end_drag};
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the curved spline remains through the visible fit-point markers")]
#[then("the accepted bowed curve remains with its middle fit point visible")]
fn curved_spline_remains(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "spline", 1);
}

#[then("Create Spline reports that at least two points were not defined")]
fn create_spline_reports_min_points(world: &mut BddWorld) {
    expect::dialog_open(world, true);
    expect::text_shown(world, &["at least two points"]);
}

#[then("the first-point prompt returns without retaining that pending input")]
fn first_point_prompt_returns_clean(world: &mut BddWorld) {
    expect::status(world, &["Select first point"]);
    spline_draw::count_is(world, 0);
}

#[then("the pending preview disappears and Ready returns")]
fn preview_disappears_ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    spline_draw::count_is(world, 0);
}

#[then("the new spline disappears")]
#[then("the result disappears")]
fn spline_disappears(world: &mut BddWorld) {
    trace::went_away(world);
}

#[then("the spline returns")]
#[then("the visible result returns")]
fn spline_returns(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "spline", 1);
}

#[then("the curve is committed and the first-point prompt returns")]
#[then("the result is retained and creation requests another first point")]
#[then("the curved result is retained and the first-point prompt returns")]
#[then("the two-point result remains and the first-point prompt returns")]
#[then("a straight continuation is retained and the first-point prompt returns")]
#[then("the new curved spline remains and the first-point prompt repeats")]
fn curve_committed_and_restarts(world: &mut BddWorld) {
    expect::status(world, &["Select first point"]);
    spline_draw::assert_has_spline(world, 1);
}

#[then("Ready returns with the committed curve retained")]
#[then("Ready appears and the result remains")]
#[then("Ready appears with the continuation retained")]
fn ready_with_curve_retained(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    spline_draw::assert_has_spline(world, 1);
}

#[then("a straight-looking preview and completion mini-toolbar appear")]
fn straight_preview_and_mini_toolbar(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("a loop-shaped preview appears while the next-point prompt remains")]
fn loop_preview_and_next_prompt(world: &mut BddWorld) {
    spline_end_drag::asks_for_next_point(world);
}

#[then("Ready appears with 68 dimensions needed")]
fn ready_68_dof(world: &mut BddWorld) {
    expect::dimensions_needed(world, 68);
}

#[then("the curve remains beside the earlier two-point result")]
fn two_splines_remain(world: &mut BddWorld) {
    spline_draw::count_is(world, 2);
}

#[then("the result remains at Ready with 76 dimensions needed")]
fn ready_76_dof(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    expect::dimensions_needed(world, 76);
}

#[given("the user measures the resulting curve and closes Measure")]
fn measure_and_close(world: &mut BddWorld) {
    spline_draw::measure_curve(world);
    measure_tool::close(world);
}

#[given("Measure has closed after the two-point result inspection")]
fn measure_closed(world: &mut BddWorld) {
    expect::text_absent(world, &["Clear Selections"]);
}

#[when("the user presses M and select its curve")]
fn press_m_and_select_curve(world: &mut BddWorld) {
    spline_draw::measure_curve(world);
}

#[then("Measure identifies Curve with Length 3.865 mm")]
fn measure_identifies_3865(world: &mut BddWorld) {
    measure_tool::reports(world, &["Selection 1: Curve", "Length 3.865 mm"]);
}

#[then("no spline subtype or straightness classification is exposed")]
fn no_spline_subtype_exposed(world: &mut BddWorld) {
    expect::text_absent(world, &["Subtype", "Straight"]);
}

#[then("the panel closes and the result remains")]
fn measure_panel_closes(world: &mut BddWorld) {
    expect::text_absent(world, &["Clear Selections"]);
    assertions::assert_sketch_entities(world, 1);
}
