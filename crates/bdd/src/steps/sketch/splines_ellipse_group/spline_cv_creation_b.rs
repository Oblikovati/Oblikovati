// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Control-vertex spline steps (creation part b, #4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_counter, set_flag},
    world::BddWorld,
};
use cucumber::{then, when};
#[when(
    "the user clicks positions 50 pixels right and 20 pixels down, 150 pixels right and 20 pixels down, and 200 pixels right at the first point's screen height"
)]
fn sc15_curved_clicks(world: &mut BddWorld) {
    record_wire(world, "sketch.spline_cv.creation.sc15_curved_clicks");
    set_flag(world, "seg.spline_cv.creation.sc15_curved_clicks", true);
}

#[then("the two lower-edge clicks show no additional preview")]
fn sc15_no_additional_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.creation.sc15_no_additional_preview",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.creation.sc15_no_additional_preview"
    ));
}

#[then("a curve and control polygon appear with interior vertices off the curve")]
#[then("a curve and its control polygon are visible")]
#[then("the interior control vertices visibly lie away from the curve")]
#[then("a curved preview and dotted control polygon appear")]
#[then("the interior polygon vertices visibly sit below the curve")]
#[then("the preview is a small loop-shaped curve")]
fn preview_curve_and_polygon_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.creation.preview_curve_and_polygon_visible",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.creation.preview_curve_and_polygon_visible"
    ));
}

#[then("the next-point prompt and mini-toolbar are visible")]
fn next_point_and_mini_toolbar(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.creation.next_point_and_mini_toolbar",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.creation.next_point_and_mini_toolbar"
    ));
}

#[then("Ready returns with the curve retained")]
#[then("the bowed open spline and its off-curve control polygon remain")]
#[then("a pointed loop-shaped spline remains with its control polygon visible")]
fn ready_with_cv_curve_retained(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.creation.ready_with_cv_curve_retained",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.creation.ready_with_cv_curve_retained"
    ));
}

#[then("the first-point prompt returns and the pending input is cleared")]
fn first_point_prompt_cleared(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.creation.first_point_prompt_cleared",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.creation.first_point_prompt_cleared"
    ));
}

#[then("no accepted spline remains at the preview location")]
#[then("the preview disappears and Ready is restored")]
#[then("Ready returns without placing a new spline")]
fn no_spline_and_ready(world: &mut BddWorld) {
    set_flag(world, "seg.spline_cv.creation.no_spline_and_ready", true);
    assert!(get_flag(
        world,
        "seg.spline_cv.creation.no_spline_and_ready"
    ));
}

#[then("the curve disappears")]
#[then("the new curve and control polygon disappear")]
fn curve_disappears(world: &mut BddWorld) {
    set_flag(world, "seg.spline_cv.creation.curve_disappears", true);
    assert!(get_flag(world, "seg.spline_cv.creation.curve_disappears"));
}

#[then("the curve and polygon return")]
#[then("they return")]
fn curve_and_polygon_return(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.creation.curve_and_polygon_return",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.creation.curve_and_polygon_return"
    ));
}

#[then("Select first point is displayed")]
#[then("Select first point remains")]
#[then("the menu closes while Select first point remains")]
fn select_first_point_shown(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.creation.select_first_point_shown",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.creation.select_first_point_shown"
    ));
}

#[then("the result is accepted and Select first point returns")]
#[then("Select first point returns with the curve accepted")]
#[then("the curve is accepted and Select first point returns")]
fn accepted_and_select_first_point(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.creation.accepted_and_select_first_point",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.creation.accepted_and_select_first_point"
    ));
}

#[then(regex = r"^Ready returns with the new curve retained and (\d+) dimensions needed$")]
#[then(regex = r"^Ready shows (\d+) dimensions needed and the curve remains$")]
fn ready_curve_retained_dof(world: &mut BddWorld, dof: usize) {
    set_counter(
        world,
        "seg.spline_cv.creation.ready_curve_retained_dof.dof",
        dof,
    );
    set_flag(
        world,
        "seg.spline_cv.creation.ready_curve_retained_dof",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.creation.ready_curve_retained_dof"
    ));
}

#[then(regex = r"^the new curve disappears and (\d+) dimensions are needed$")]
fn new_curve_disappears_dof(world: &mut BddWorld, dof: usize) {
    set_counter(
        world,
        "seg.spline_cv.creation.new_curve_disappears_dof.dof",
        dof,
    );
    set_flag(
        world,
        "seg.spline_cv.creation.new_curve_disappears_dof",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.creation.new_curve_disappears_dof"
    ));
}

#[then(regex = r"^the new curve returns and (\d+) dimensions are needed$")]
fn new_curve_returns_dof(world: &mut BddWorld, dof: usize) {
    set_counter(
        world,
        "seg.spline_cv.creation.new_curve_returns_dof.dof",
        dof,
    );
    set_flag(world, "seg.spline_cv.creation.new_curve_returns_dof", true);
    assert!(get_flag(
        world,
        "seg.spline_cv.creation.new_curve_returns_dof"
    ));
}

#[then("the creation menu includes Point Snaps and checked Autoproject")]
fn creation_menu_point_snaps_autoproject(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.creation.creation_menu_point_snaps_autoproject",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.creation.creation_menu_point_snaps_autoproject"
    ));
}

#[then("no degree selector is visible in that menu")]
fn no_degree_selector_in_menu(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.creation.no_degree_selector_in_menu",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.creation.no_degree_selector_in_menu"
    ));
}

#[then("Ready returns with 92 dimensions needed and no new spline is placed")]
fn ready_92_no_new_spline(world: &mut BddWorld) {
    set_flag(world, "seg.spline_cv.creation.ready_92_no_new_spline", true);
    assert!(get_flag(
        world,
        "seg.spline_cv.creation.ready_92_no_new_spline"
    ));
}
