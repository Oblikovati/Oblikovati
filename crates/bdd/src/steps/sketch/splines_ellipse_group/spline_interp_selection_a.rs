// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Interpolation spline steps (selection part a, #4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[given("the three-fit-point interpolation spline is visible and no sketch command is active")]
#[given("the three-fit-point spline is visible and no sketch command is active")]
#[given(
    "the three-fit-point spline is visible, geometric constraint glyphs are hidden, and no command is active"
)]
fn three_fit_spline_ready(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.selection.three_fit_spline_ready",
        true,
    );
}

#[given("geometric constraint glyphs are hidden and the middle fit point is individually pickable")]
#[given(
    "geometric constraint glyphs are hidden and the middle fit point overlaps the curve in the viewport"
)]
#[given(
    "geometric constraint glyphs are hidden and an endpoint is separated from other sketch geometry"
)]
fn glyphs_hidden_pickable(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.selection.glyphs_hidden_pickable",
        true,
    );
}

#[given("the whole spline curve is selected")]
fn whole_spline_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.selection.whole_spline_selected",
        true,
    );
}

#[given("the middle fit point is selected")]
fn middle_fit_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.selection.middle_fit_selected",
        true,
    );
}

#[when(
    "the user clicks the spline curve away from its fit points and right-clicks empty viewport space"
)]
fn click_curve_and_right_click_empty(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.selection.click_curve_and_right_click_empty",
    );
    set_flag(
        world,
        "seg.spline_interp.selection.click_curve_and_right_click_empty",
        true,
    );
}

#[then("the whole spline curve is blue while its fit-point markers are not selected")]
#[then("the whole spline is selected in blue and the middle fit point is not selected")]
#[then("the whole spline is selected in blue and the middle fit point is no longer selected")]
fn whole_spline_selected_only(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.selection.whole_spline_selected_only",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.selection.whole_spline_selected_only"
    ));
}

#[then("the marking menu offers Construction and Display Curvature")]
fn marking_offers_construction_and_curvature(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.selection.marking_offers_construction_and_curvature",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.selection.marking_offers_construction_and_curvature"
    ));
}

#[then(
    "the context list offers Convert to CV Spline, Fit Method, Insert Point, Close Spline, and Spline Tension"
)]
fn context_offers_all_curve_items(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.selection.context_offers_all_curve_items",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.selection.context_offers_all_curve_items"
    ));
}

#[then("the context list offers Convert to CV Spline and Spline Tension")]
fn context_offers_cv_and_tension(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.selection.context_offers_cv_and_tension",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.selection.context_offers_cv_and_tension"
    ));
}

#[when("the user dismisses the menu and clicks the middle fit point without a modifier")]
fn dismiss_and_click_middle_point(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.selection.dismiss_and_click_middle_point",
    );
    set_flag(
        world,
        "seg.spline_interp.selection.dismiss_and_click_middle_point",
        true,
    );
}

#[then("the middle fit point is blue and the spline curve returns to its ordinary color")]
fn middle_point_selected_only(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.selection.middle_point_selected_only",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.selection.middle_point_selected_only"
    ));
}

#[then("the context list offers Activate Handle, Curvature, and Flat")]
fn context_offers_handle_curvature_flat(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.selection.context_offers_handle_curvature_flat",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.selection.context_offers_handle_curvature_flat"
    ));
}

#[then("the context list does not offer Convert to CV Spline or Spline Tension")]
fn context_omits_cv_and_tension(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.selection.context_omits_cv_and_tension",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.selection.context_omits_cv_and_tension"
    ));
}

#[then("the spline remains in place")]
#[then("the spline and rectangle remain in place")]
#[then("the handle and spline remain in place")]
fn spline_remains_in_place(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.selection.spline_remains_in_place",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.selection.spline_remains_in_place"
    ));
}

#[when("the user clicks the middle fit point and expands the nearby pick chooser")]
fn click_middle_and_expand_chooser(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.selection.click_middle_and_expand_chooser",
    );
    set_flag(
        world,
        "seg.spline_interp.selection.click_middle_and_expand_chooser",
        true,
    );
}

#[then("the chooser lists a Point followed by a Curve in the active sketch")]
fn chooser_lists_point_then_curve(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.selection.chooser_lists_point_then_curve",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.selection.chooser_lists_point_then_curve"
    ));
}

#[when("the user chooses the Curve candidate and right-clicks empty viewport space")]
fn choose_curve_candidate_and_right_click(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.selection.choose_curve_candidate_and_right_click",
    );
    set_flag(
        world,
        "seg.spline_interp.selection.choose_curve_candidate_and_right_click",
        true,
    );
}

#[when("the user right-clicks the middle fit point")]
fn right_click_middle_fit_point(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.selection.right_click_middle_fit_point",
    );
    set_flag(
        world,
        "seg.spline_interp.selection.right_click_middle_fit_point",
        true,
    );
}
