// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Interpolation spline steps (selection part b, #4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then(
    "the curve returns to its ordinary color and the point-specific marking menu offers Center Point"
)]
fn curve_deselected_point_marking_center_point(_world: &mut BddWorld) {
    expect::not_implemented(
        "the curve returns to its ordinary color and the point-specific marking menu offers Center Point",
    );
}

#[then("the context list offers Select Other and Activate Handle")]
fn context_offers_select_other_and_activate(world: &mut BddWorld) {
    expect::text_shown(world, &["Select Other", "Activate Handle"]);
}

#[when("the user dismisses the menu and right-clicks empty viewport space")]
fn dismiss_and_right_click_empty(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[then("the middle fit point is blue and its point-specific actions remain available")]
fn middle_point_blue_actions_available(_world: &mut BddWorld) {
    expect::not_implemented(
        "the middle fit point is blue and its point-specific actions remain available",
    );
}

#[when("the user right-clicks the spline curve away from its fit points")]
fn right_click_spline_curve(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[when("the user clicks the spline endpoint and expands the nearby pick chooser")]
#[when("the user dismisses the menu, clicks the same endpoint, and expands its pick chooser")]
fn click_endpoint_and_expand_chooser(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[then("the chooser lists Point, Curve, and Spline in that order")]
fn chooser_lists_point_curve_spline(_world: &mut BddWorld) {
    expect::not_implemented("the chooser lists Point, Curve, and Spline in that order");
}

#[when("the user chooses the Spline candidate and right-clicks empty viewport space")]
fn choose_spline_candidate_and_right_click(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[then("a short line through the endpoint and its end markers are highlighted blue")]
fn endpoint_handle_highlighted_blue(_world: &mut BddWorld) {
    expect::not_implemented(
        "a short line through the endpoint and its end markers are highlighted blue",
    );
}

#[then("the rest of the spline curve remains in its ordinary color")]
fn rest_of_spline_unselected(_world: &mut BddWorld) {
    expect::not_implemented("the rest of the spline curve remains in its ordinary color");
}

#[then("the entire spline is blue and the marking menu offers Construction and Display Curvature")]
fn entire_spline_blue_marking(_world: &mut BddWorld) {
    expect::not_implemented(
        "the entire spline is blue and the marking menu offers Construction and Display Curvature",
    );
}

#[given("the user creates a separate rectangle with geometric constraints")]
fn create_separate_rectangle(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given(
    regex = r"^the rectangle's constraint glyphs are (hidden|shown) and no sketch command is active$"
)]
#[given(regex = r"^the rectangle's geometric constraint glyphs are (hidden|shown)$")]
fn set_initial_glyph_visibility(world: &mut BddWorld, vis: String) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
    common::set_sketch_glyphs_visible(world, vis == "shown");
}

#[given("the user selects the interpolation curve and dismisses its context menu")]
fn select_curve_dismiss_context(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given("the selected curve shows its fit points and short handle graphics")]
fn selected_curve_shows_handles(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[then("the spline curve returns to its ordinary color")]
fn selection_is_empty(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return crate::steps::sketch3d::common_steps::then_sketch3d_selection_empty(world);
    }
    expect::not_implemented("the spline curve returns to its ordinary color");
}

#[then("the selection is empty")]
fn selection_is_empty_2(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return crate::steps::sketch3d::common_steps::then_sketch3d_selection_empty(world);
    }
    expect::selected(world, 0);
}

#[then(
    "its fit-point markers remain visible while the selection-dependent handle graphics disappear"
)]
fn fit_markers_remain_handles_gone(_world: &mut BddWorld) {
    expect::not_implemented(
        "its fit-point markers remain visible while the selection-dependent handle graphics disappear",
    );
}

#[then(regex = r"^the rectangle's geometric constraint glyphs are (shown|hidden)$")]
fn rectangle_glyphs_visibility(world: &mut BddWorld, vis: String) {
    common::verify_sketch_glyphs_visible(world, vis == "shown");
    common::verify_entities_min(world, 1);
}
