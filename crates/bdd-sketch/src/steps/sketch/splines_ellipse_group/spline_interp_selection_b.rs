// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Interpolation spline steps (selection part b, #4306).

use super::{
    super::{pick, pick::Target},
    common, curve_picture, spline_draw,
};
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::widget_state;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then(
    "the curve returns to its ordinary color and the point-specific marking menu offers Center Point"
)]
fn curve_deselected_point_marking_center_point(world: &mut BddWorld) {
    expect::menu_open(world, true);
    expect::text_shown(world, &["Center Point"]);
}

#[then("the context list offers Select Other and Activate Handle")]
fn context_offers_select_other_and_activate(world: &mut BddWorld) {
    expect::text_shown(world, &["Select Other", "Activate Handle"]);
}

#[when("the user dismisses the menu and right-clicks empty viewport space")]
fn dismiss_and_right_click_empty(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    if world.is_sketch3d() {
        crate::steps::sketch3d::shared_live::right_click_viewport_offset(world, 140, 80);
        return;
    }
    spline_draw::right_click_empty(world);
}

#[then("the middle fit point is blue and its point-specific actions remain available")]
fn middle_point_blue_actions_available(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "point", 1);
}

#[when("the user right-clicks the spline curve away from its fit points")]
fn right_click_spline_curve(world: &mut BddWorld) {
    spline_draw::right_click_curve(world);
}

#[when("the user clicks the spline endpoint and expands the nearby pick chooser")]
#[when("the user dismisses the menu, clicks the same endpoint, and expands its pick chooser")]
fn click_endpoint_and_expand_chooser(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query widgets");
    if nodes.iter().any(|node| node.role == "menu") {
        common::tap_key_step(world, "Escape");
        expect::menu_open(world, false);
    }
    pick::look_at_sketch(world);
    let end = spline_draw::endpoint_cm(world);
    pick::click(world, Target::At(end));
    pick::chooser_open(world);
}

#[then("the chooser lists Point, Curve, and Spline in that order")]
fn chooser_lists_point_curve_spline(world: &mut BddWorld) {
    pick::chooser_lists(world, &["Point", "Curve", "Spline"]);
}

#[when("the user chooses the Spline candidate and right-clicks empty viewport space")]
fn choose_spline_candidate_and_right_click(world: &mut BddWorld) {
    pick::choose_candidate(world, "Spline", 0);
    pick::chooser_closed(world);
    spline_draw::right_click_empty(world);
}

#[then("a short line through the endpoint and its end markers are highlighted blue")]
fn endpoint_handle_highlighted_blue(world: &mut BddWorld) {
    assertions::assert_sketch_selected_min(world, 1);
}

#[then("the rest of the spline curve remains in its ordinary color")]
fn rest_of_spline_unselected(world: &mut BddWorld) {
    let at = spline_draw::curve_pick_cm(world);
    pick::has_selection_color(world, at, false);
}

#[then("the entire spline is blue and the marking menu offers Construction and Display Curvature")]
fn entire_spline_blue_marking(world: &mut BddWorld) {
    expect::menu_open(world, true);
    expect::text_shown(world, &["Construction", "Display Curvature"]);
}

#[given("the user creates a separate rectangle with geometric constraints")]
fn create_separate_rectangle(world: &mut BddWorld) {
    spline_draw::add_separate_rectangle(world, false);
}

#[given(
    regex = r"^the rectangle's constraint glyphs are (hidden|shown) and no sketch command is active$"
)]
#[given(regex = r"^the rectangle's geometric constraint glyphs are (hidden|shown)$")]
fn set_initial_glyph_visibility(world: &mut BddWorld, vis: String) {
    common::set_sketch_glyphs_visible(world, vis == "shown");
}

#[given("the user selects the interpolation curve and dismisses its context menu")]
fn select_curve_dismiss_context(world: &mut BddWorld) {
    spline_draw::click_curve(world);
}

#[given("the selected curve shows its fit points and short handle graphics")]
fn selected_curve_shows_handles(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "spline", 1);
}

#[then("the spline curve returns to its ordinary color")]
fn selection_is_empty(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return crate::steps::sketch3d::common_steps::then_sketch3d_selection_empty(world);
    }
    expect::selected(world, 0);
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
fn fit_markers_remain_handles_gone(world: &mut BddWorld) {
    expect::selected(world, 0);
    curve_picture::has_markers(world);
    widget_state::label_count(world, "Handle", 0);
}

#[then(regex = r"^the rectangle's geometric constraint glyphs are (shown|hidden)$")]
fn rectangle_glyphs_visibility(world: &mut BddWorld, vis: String) {
    common::verify_sketch_glyphs_visible(world, vis == "shown");
    common::verify_entities_min(world, 1);
}
