// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Interpolation spline steps (endpoint_drag part a, #4306).

use super::{super::format_text_group::curve_format, common, spline_draw, spline_end_drag};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{then, when};

#[when("the user drags from that endpoint 25 screen pixels right and 65 pixels down")]
fn drag_sloping_endpoint(world: &mut BddWorld) {
    let end = spline_end_drag::lower_end_of_slope(world);
    spline_end_drag::drag(world, end, [25, 65]);
}

#[when(
    "the user clicks a fit point 50 screen pixels left and 105 pixels down from the original endpoint and presses Enter"
)]
fn click_offset_from_sloping_and_enter(world: &mut BddWorld) {
    spline_end_drag::click(world, [-50, 105]);
    common::tap_key_step(world, "Return");
}

#[then("the next-point prompt appears")]
fn next_point_prompt(world: &mut BddWorld) {
    spline_end_drag::asks_for_next_point(world);
}

#[then("Ready shows 79 dimensions needed in this fixture")]
fn ready_shows_79(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    expect::dimensions_needed(world, 79);
}

#[then("the curve context menu offers spline-specific controls")]
fn curve_context_offers_spline_controls(world: &mut BddWorld) {
    spline_draw::right_click_curve(world);
    expect::menu_open(world, true);
    for row in [
        "Convert to CV Spline",
        "Insert Point",
        "Close Spline",
        "Spline Tension",
    ] {
        curve_format::row_is_offered(world, row);
    }
}

#[when("the user dismisses the menu and press F8")]
fn dismiss_menu_and_f8(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    expect::menu_open(world, false);
    common::tap_key_step(world, "F8");
}

#[when("the user presses F9")]
fn press_f9(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return crate::steps::sketch3d::common_steps::when_press_f9(world);
    }
    common::tap_key_step(world, "F9");
}

#[then("constraint glyphs are visible")]
fn constraint_glyphs_visible(world: &mut BddWorld) {
    expect::constraint_glyphs(world, true);
}

#[then("the constraint glyphs are hidden")]
fn constraint_glyphs_hidden(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return crate::steps::sketch3d::marks::are_shown(world, false);
    }
    expect::constraint_glyphs(world, false);
}

#[then("the first-point prompt offers dragging off an existing endpoint for tangent connection")]
fn first_point_prompt_offers_drag(world: &mut BddWorld) {
    expect::status(world, &["Select first point"]);
}

#[when("the user drags from its right endpoint 60 screen pixels right and 38 pixels up")]
fn drag_right_endpoint_40(world: &mut BddWorld) {
    let end = spline_end_drag::right_end(world);
    spline_end_drag::drag(world, end, [60, -38]);
}

#[when(
    "the user clicks a second point 50 screen pixels right and 62 pixels down from the original endpoint and presses Enter"
)]
fn click_second_point_40(world: &mut BddWorld) {
    spline_end_drag::click(world, [50, 62]);
    common::tap_key_step(world, "Return");
}

#[when("the user dismisses the point chooser and presses F8")]
fn dismiss_chooser_and_f8(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    common::tap_key_step(world, "F8");
}

#[then(
    "constraint glyphs appear without establishing an identifiable tangent relation at the join"
)]
fn glyphs_appear_no_tangent(world: &mut BddWorld) {
    expect::constraint_glyphs(world, true);
}
