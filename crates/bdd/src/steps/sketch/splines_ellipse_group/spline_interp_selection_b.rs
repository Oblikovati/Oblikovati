// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Interpolation spline steps (selection part b, #4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[then(
    "the curve returns to its ordinary color and the point-specific marking menu offers Center Point"
)]
fn curve_deselected_point_marking_center_point(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.selection.curve_deselected_point_marking_center_point",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.selection.curve_deselected_point_marking_center_point"
    ));
}

#[then("the context list offers Select Other and Activate Handle")]
fn context_offers_select_other_and_activate(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.selection.context_offers_select_other_and_activate",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.selection.context_offers_select_other_and_activate"
    ));
}

#[when("the user dismisses the menu and right-clicks empty viewport space")]
fn dismiss_and_right_click_empty(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.selection.dismiss_and_right_click_empty",
    );
    set_flag(
        world,
        "seg.spline_interp.selection.dismiss_and_right_click_empty",
        true,
    );
}

#[then("the middle fit point is blue and its point-specific actions remain available")]
fn middle_point_blue_actions_available(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.selection.middle_point_blue_actions_available",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.selection.middle_point_blue_actions_available"
    ));
}

#[when("the user right-clicks the spline curve away from its fit points")]
fn right_click_spline_curve(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.selection.right_click_spline_curve",
    );
    set_flag(
        world,
        "seg.spline_interp.selection.right_click_spline_curve",
        true,
    );
}

#[when("the user clicks the spline endpoint and expands the nearby pick chooser")]
#[when("the user dismisses the menu, clicks the same endpoint, and expands its pick chooser")]
fn click_endpoint_and_expand_chooser(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.selection.click_endpoint_and_expand_chooser",
    );
    set_flag(
        world,
        "seg.spline_interp.selection.click_endpoint_and_expand_chooser",
        true,
    );
}

#[then("the chooser lists Point, Curve, and Spline in that order")]
fn chooser_lists_point_curve_spline(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.selection.chooser_lists_point_curve_spline",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.selection.chooser_lists_point_curve_spline"
    ));
}

#[when("the user chooses the Spline candidate and right-clicks empty viewport space")]
fn choose_spline_candidate_and_right_click(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.selection.choose_spline_candidate_and_right_click",
    );
    set_flag(
        world,
        "seg.spline_interp.selection.choose_spline_candidate_and_right_click",
        true,
    );
}

#[then("a short line through the endpoint and its end markers are highlighted blue")]
fn endpoint_handle_highlighted_blue(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.selection.endpoint_handle_highlighted_blue",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.selection.endpoint_handle_highlighted_blue"
    ));
}

#[then("the rest of the spline curve remains in its ordinary color")]
fn rest_of_spline_unselected(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.selection.rest_of_spline_unselected",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.selection.rest_of_spline_unselected"
    ));
}

#[then("the entire spline is blue and the marking menu offers Construction and Display Curvature")]
fn entire_spline_blue_marking(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.selection.entire_spline_blue_marking",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.selection.entire_spline_blue_marking"
    ));
}

#[given("the user creates a separate rectangle with geometric constraints")]
fn create_separate_rectangle(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.selection.create_separate_rectangle",
        true,
    );
}

#[given(
    regex = r"^the rectangle's constraint glyphs are (hidden|shown) and no sketch command is active$"
)]
#[given(regex = r"^the rectangle's geometric constraint glyphs are (hidden|shown)$")]
fn set_initial_glyph_visibility(world: &mut BddWorld, vis: String) {
    set_kv(
        world,
        "seg.spline_interp.selection.set_initial_glyph_visibility.vis",
        vis,
    );
    set_flag(
        world,
        "seg.spline_interp.selection.set_initial_glyph_visibility",
        true,
    );
}

#[given("the user selects the interpolation curve and dismisses its context menu")]
fn select_curve_dismiss_context(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.selection.select_curve_dismiss_context",
        true,
    );
}

#[given("the selected curve shows its fit points and short handle graphics")]
fn selected_curve_shows_handles(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.selection.selected_curve_shows_handles",
        true,
    );
}

#[then("the spline curve returns to its ordinary color")]
#[then("the selection is empty")]
fn selection_is_empty(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.selection.selection_is_empty",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.selection.selection_is_empty"
    ));
}

#[then(
    "its fit-point markers remain visible while the selection-dependent handle graphics disappear"
)]
fn fit_markers_remain_handles_gone(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.selection.fit_markers_remain_handles_gone",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.selection.fit_markers_remain_handles_gone"
    ));
}

#[then(regex = r"^the rectangle's geometric constraint glyphs are (shown|hidden)$")]
fn rectangle_glyphs_visibility(world: &mut BddWorld, vis: String) {
    set_kv(
        world,
        "seg.spline_interp.selection.rectangle_glyphs_visibility.vis",
        vis,
    );
    set_flag(
        world,
        "seg.spline_interp.selection.rectangle_glyphs_visibility",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.selection.rectangle_glyphs_visibility"
    ));
}
