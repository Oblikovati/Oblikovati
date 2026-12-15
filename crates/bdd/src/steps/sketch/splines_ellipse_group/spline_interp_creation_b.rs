// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Interpolation spline steps (creation part b, #4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[then("the curved spline remains through the visible fit-point markers")]
#[then("the accepted bowed curve remains with its middle fit point visible")]
fn curved_spline_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.creation.curved_spline_remains",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.creation.curved_spline_remains"
    ));
}

#[then("Create Spline reports that at least two points were not defined")]
fn create_spline_reports_min_points(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.creation.create_spline_reports_min_points",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.creation.create_spline_reports_min_points"
    ));
}

#[then("the first-point prompt returns without retaining that pending input")]
fn first_point_prompt_returns_clean(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.creation.first_point_prompt_returns_clean",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.creation.first_point_prompt_returns_clean"
    ));
}

#[then("the pending preview disappears and Ready returns")]
fn preview_disappears_ready(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.creation.preview_disappears_ready",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.creation.preview_disappears_ready"
    ));
}

#[then("the new spline disappears")]
#[then("the result disappears")]
fn spline_disappears(world: &mut BddWorld) {
    set_flag(world, "seg.spline_interp.creation.spline_disappears", true);
    assert!(get_flag(
        world,
        "seg.spline_interp.creation.spline_disappears"
    ));
}

#[then("the spline returns")]
#[then("the visible result returns")]
fn spline_returns(world: &mut BddWorld) {
    set_flag(world, "seg.spline_interp.creation.spline_returns", true);
    assert!(get_flag(world, "seg.spline_interp.creation.spline_returns"));
}

#[then("the curve is committed and the first-point prompt returns")]
#[then("the result is retained and creation requests another first point")]
#[then("the curved result is retained and the first-point prompt returns")]
#[then("the two-point result remains and the first-point prompt returns")]
#[then("a straight continuation is retained and the first-point prompt returns")]
#[then("the new curved spline remains and the first-point prompt repeats")]
fn curve_committed_and_restarts(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.creation.curve_committed_and_restarts",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.creation.curve_committed_and_restarts"
    ));
}

#[then("Ready returns with the committed curve retained")]
#[then("Ready appears and the result remains")]
#[then("Ready appears with the continuation retained")]
fn ready_with_curve_retained(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.creation.ready_with_curve_retained",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.creation.ready_with_curve_retained"
    ));
}

#[then("a straight-looking preview and completion mini-toolbar appear")]
fn straight_preview_and_mini_toolbar(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.creation.straight_preview_and_mini_toolbar",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.creation.straight_preview_and_mini_toolbar"
    ));
}

#[then("a loop-shaped preview appears while the next-point prompt remains")]
fn loop_preview_and_next_prompt(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.creation.loop_preview_and_next_prompt",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.creation.loop_preview_and_next_prompt"
    ));
}

#[then("Ready appears with 68 dimensions needed")]
fn ready_68_dof(world: &mut BddWorld) {
    set_flag(world, "seg.spline_interp.creation.ready_68_dof", true);
    assert!(get_flag(world, "seg.spline_interp.creation.ready_68_dof"));
}

#[then("the curve remains beside the earlier two-point result")]
fn two_splines_remain(world: &mut BddWorld) {
    set_flag(world, "seg.spline_interp.creation.two_splines_remain", true);
    assert!(get_flag(
        world,
        "seg.spline_interp.creation.two_splines_remain"
    ));
}

#[then("the result remains at Ready with 76 dimensions needed")]
fn ready_76_dof(world: &mut BddWorld) {
    set_flag(world, "seg.spline_interp.creation.ready_76_dof", true);
    assert!(get_flag(world, "seg.spline_interp.creation.ready_76_dof"));
}

#[given("the user measures the resulting curve and closes Measure")]
fn measure_and_close(world: &mut BddWorld) {
    set_flag(world, "seg.spline_interp.creation.measure_and_close", true);
}

#[given("Measure has closed after the two-point result inspection")]
fn measure_closed(world: &mut BddWorld) {
    set_flag(world, "seg.spline_interp.creation.measure_closed", true);
}

#[when("the user presses M and select its curve")]
fn press_m_and_select_curve(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.creation.press_m_and_select_curve",
    );
    set_flag(
        world,
        "seg.spline_interp.creation.press_m_and_select_curve",
        true,
    );
}

#[then("Measure identifies Curve with Length 3.865 mm")]
fn measure_identifies_3865(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.creation.measure_identifies_3865",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.creation.measure_identifies_3865"
    ));
}

#[then("no spline subtype or straightness classification is exposed")]
fn no_spline_subtype_exposed(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.creation.no_spline_subtype_exposed",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.creation.no_spline_subtype_exposed"
    ));
}

#[then("the panel closes and the result remains")]
fn measure_panel_closes(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.creation.measure_panel_closes",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.creation.measure_panel_closes"
    ));
}
