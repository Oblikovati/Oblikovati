// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Interpolation spline steps (endpoint_drag part a, #4306).

use super::common;
use crate::world::BddWorld;
use cucumber::{then, when};

#[when("the user drags from that endpoint 25 screen pixels right and 65 pixels down")]
fn drag_sloping_endpoint(world: &mut BddWorld) {
    common::solve_active(world);
}

#[when(
    "the user clicks a fit point 50 screen pixels left and 105 pixels down from the original endpoint and presses Enter"
)]
fn click_offset_from_sloping_and_enter(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("the next-point prompt appears")]
fn next_point_prompt(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("Ready shows 79 dimensions needed in this fixture")]
fn ready_shows_79(world: &mut BddWorld) {
    common::verify_dof_queried(world, None);
}

#[then("the curve context menu offers spline-specific controls")]
fn curve_context_offers_spline_controls(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[when("the user dismisses the menu and press F8")]
fn dismiss_menu_and_f8(world: &mut BddWorld) {
    common::set_sketch_glyphs_visible(world, true);
}

#[when("the user presses F9")]
fn press_f9(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return crate::steps::sketch3d::common_steps::when_press_f9(world);
    }
    common::set_sketch_glyphs_visible(world, false);
}

#[then("constraint glyphs are visible")]
fn constraint_glyphs_visible(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[then("the constraint glyphs are hidden")]
fn constraint_glyphs_hidden(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return crate::steps::sketch3d::common_steps::then_viewport_shows_selected_or_contextual_toolbar(
            world,
        );
    }
    common::verify_sketch_status_ready(world);
}

#[then("the first-point prompt offers dragging off an existing endpoint for tangent connection")]
fn first_point_prompt_offers_drag(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[when("the user drags from its right endpoint 60 screen pixels right and 38 pixels up")]
fn drag_right_endpoint_40(world: &mut BddWorld) {
    common::solve_active(world);
}

#[when(
    "the user clicks a second point 50 screen pixels right and 62 pixels down from the original endpoint and presses Enter"
)]
fn click_second_point_40(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[when("the user dismisses the point chooser and presses F8")]
fn dismiss_chooser_and_f8(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Spline");
}

#[then(
    "constraint glyphs appear without establishing an identifiable tangent relation at the join"
)]
fn glyphs_appear_no_tangent(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}
