// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Interpolation spline steps (selection part a, #4306).

use super::{
    super::{pick, primitives_group::rect_tool},
    common, spline_draw,
};
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the three-fit-point interpolation spline is visible and no sketch command is active")]
#[given("the three-fit-point spline is visible and no sketch command is active")]
fn three_fit_spline_ready(world: &mut BddWorld) {
    rect_tool::leave(world);
    assertions::assert_sketch_kind(world, "spline", 1);
    pick::look_at_sketch(world);
}

#[given(
    "the three-fit-point spline is visible, geometric constraint glyphs are hidden, and no command is active"
)]
fn three_fit_spline_ready_glyphs_hidden(world: &mut BddWorld) {
    rect_tool::leave(world);
    common::set_sketch_glyphs_visible(world, false);
    assertions::assert_sketch_kind(world, "spline", 1);
    pick::look_at_sketch(world);
}

#[given("geometric constraint glyphs are hidden and the middle fit point is individually pickable")]
#[given(
    "geometric constraint glyphs are hidden and the middle fit point overlaps the curve in the viewport"
)]
#[given(
    "geometric constraint glyphs are hidden and an endpoint is separated from other sketch geometry"
)]
fn glyphs_hidden_pickable(world: &mut BddWorld) {
    common::set_sketch_glyphs_visible(world, false);
    pick::look_at_sketch(world);
}

#[given("the whole spline curve is selected")]
fn whole_spline_selected(world: &mut BddWorld) {
    spline_draw::click_curve(world);
}

#[given("the middle fit point is selected")]
fn middle_fit_selected(world: &mut BddWorld) {
    spline_draw::click_middle_point(world);
}

#[when(
    "the user clicks the spline curve away from its fit points and right-clicks empty viewport space"
)]
fn click_curve_and_right_click_empty(world: &mut BddWorld) {
    spline_draw::click_curve(world);
    spline_draw::right_click_empty(world);
}

#[then("the whole spline curve is blue while its fit-point markers are not selected")]
#[then("the whole spline is selected in blue and the middle fit point is not selected")]
#[then("the whole spline is selected in blue and the middle fit point is no longer selected")]
fn whole_spline_selected_only(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[then("the marking menu offers Construction and Display Curvature")]
fn marking_offers_construction_and_curvature(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return crate::steps::sketch3d::common_steps::then_marking_menu_construction_and_curvature(
            world,
        );
    }
    expect::text_shown(world, &["Construction", "Display Curvature"]);
}

#[then(
    "the context list offers Convert to CV Spline, Fit Method, Insert Point, Close Spline, and Spline Tension"
)]
fn context_offers_all_curve_items(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Convert to CV Spline",
            "Fit Method",
            "Insert Point",
            "Close Spline",
            "Spline Tension",
        ],
    );
}

#[then("the context list offers Convert to CV Spline and Spline Tension")]
fn context_offers_cv_and_tension(world: &mut BddWorld) {
    expect::text_shown(world, &["Convert to CV Spline", "Spline Tension"]);
}

#[when("the user dismisses the menu and clicks the middle fit point without a modifier")]
fn dismiss_and_click_middle_point(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    spline_draw::click_middle_point(world);
}

#[then("the middle fit point is blue and the spline curve returns to its ordinary color")]
fn middle_point_selected_only(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[then("the context list offers Activate Handle, Curvature, and Flat")]
fn context_offers_handle_curvature_flat(world: &mut BddWorld) {
    expect::text_shown(world, &["Activate Handle", "Curvature", "Flat"]);
}

#[then("the context list does not offer Convert to CV Spline or Spline Tension")]
fn context_omits_cv_and_tension(world: &mut BddWorld) {
    expect::text_absent(world, &["Convert to CV Spline", "Spline Tension"]);
}

#[then("the spline remains in place")]
#[then("the spline and rectangle remain in place")]
#[then("the handle and spline remain in place")]
fn spline_remains_in_place(world: &mut BddWorld) {
    if world.is_sketch3d() {
        let sid = crate::steps::sketch3d::shared_live::active_sketch3d_index(world);
        let count = crate::steps::sketch3d::shared_live::sketch3d_entities(world, sid)
            .iter()
            .filter(|e| {
                e.kind == oblikovati_api::types::SKETCH3_D_ENTITY_SPLINE.0.as_ref()
                    || e.kind
                        == oblikovati_api::types::SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE
                            .0
                            .as_ref()
            })
            .count();
        assert!(count >= 1, "expected at least 1 3D spline, got {count}");
        return;
    }
    assertions::assert_sketch_kind(world, "spline", 1);
}

#[when("the user clicks the middle fit point and expands the nearby pick chooser")]
fn click_middle_and_expand_chooser(world: &mut BddWorld) {
    spline_draw::click_middle_point(world);
    pick::chooser_open(world);
}

#[then("the chooser lists a Point followed by a Curve in the active sketch")]
fn chooser_lists_point_then_curve(world: &mut BddWorld) {
    pick::chooser_lists(world, &["Point", "Curve"]);
}

#[when("the user chooses the Curve candidate and right-clicks empty viewport space")]
fn choose_curve_candidate_and_right_click(world: &mut BddWorld) {
    pick::choose_candidate(world, "Curve", 0);
    pick::chooser_closed(world);
    spline_draw::right_click_empty(world);
}

#[when("the user right-clicks the middle fit point")]
fn right_click_middle_fit_point(world: &mut BddWorld) {
    spline_draw::right_click_middle_point(world);
}
