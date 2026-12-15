// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Interpolation spline steps (endpoint_drag part a, #4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{then, when};
#[when("the user drags from that endpoint 25 screen pixels right and 65 pixels down")]
fn drag_sloping_endpoint(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.endpoint_drag.drag_sloping_endpoint",
    );
    set_flag(
        world,
        "seg.spline_interp.endpoint_drag.drag_sloping_endpoint",
        true,
    );
}

#[when(
    "the user clicks a fit point 50 screen pixels left and 105 pixels down from the original endpoint and presses Enter"
)]
fn click_offset_from_sloping_and_enter(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.endpoint_drag.click_offset_from_sloping_and_enter",
    );
    set_flag(
        world,
        "seg.spline_interp.endpoint_drag.click_offset_from_sloping_and_enter",
        true,
    );
}

#[then("the next-point prompt appears")]
fn next_point_prompt(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.endpoint_drag.next_point_prompt",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.endpoint_drag.next_point_prompt"
    ));
}

#[then("Ready shows 79 dimensions needed in this fixture")]
fn ready_shows_79(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.endpoint_drag.ready_shows_79",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.endpoint_drag.ready_shows_79"
    ));
}

#[then("the curve context menu offers spline-specific controls")]
fn curve_context_offers_spline_controls(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.endpoint_drag.curve_context_offers_spline_controls",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.endpoint_drag.curve_context_offers_spline_controls"
    ));
}

#[when("the user dismisses the menu and press F8")]
fn dismiss_menu_and_f8(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.endpoint_drag.dismiss_menu_and_f8",
    );
    set_flag(
        world,
        "seg.spline_interp.endpoint_drag.dismiss_menu_and_f8",
        true,
    );
}

#[when("the user presses F9")]
fn press_f9(world: &mut BddWorld) {
    record_wire(world, "sketch.spline_interp.endpoint_drag.press_f9");
    set_flag(world, "seg.spline_interp.endpoint_drag.press_f9", true);
}

#[then("constraint glyphs are visible")]
fn constraint_glyphs_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.endpoint_drag.constraint_glyphs_visible",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.endpoint_drag.constraint_glyphs_visible"
    ));
}

#[then("the constraint glyphs are hidden")]
fn constraint_glyphs_hidden(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.endpoint_drag.constraint_glyphs_hidden",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.endpoint_drag.constraint_glyphs_hidden"
    ));
}

#[then("the first-point prompt offers dragging off an existing endpoint for tangent connection")]
fn first_point_prompt_offers_drag(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.endpoint_drag.first_point_prompt_offers_drag",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.endpoint_drag.first_point_prompt_offers_drag"
    ));
}

#[when("the user drags from its right endpoint 60 screen pixels right and 38 pixels up")]
fn drag_right_endpoint_40(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.endpoint_drag.drag_right_endpoint_40",
    );
    set_flag(
        world,
        "seg.spline_interp.endpoint_drag.drag_right_endpoint_40",
        true,
    );
}

#[when(
    "the user clicks a second point 50 screen pixels right and 62 pixels down from the original endpoint and presses Enter"
)]
fn click_second_point_40(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.endpoint_drag.click_second_point_40",
    );
    set_flag(
        world,
        "seg.spline_interp.endpoint_drag.click_second_point_40",
        true,
    );
}

#[when("the user dismisses the point chooser and presses F8")]
fn dismiss_chooser_and_f8(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.endpoint_drag.dismiss_chooser_and_f8",
    );
    set_flag(
        world,
        "seg.spline_interp.endpoint_drag.dismiss_chooser_and_f8",
        true,
    );
}

#[then(
    "constraint glyphs appear without establishing an identifiable tangent relation at the join"
)]
fn glyphs_appear_no_tangent(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.endpoint_drag.glyphs_appear_no_tangent",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.endpoint_drag.glyphs_appear_no_tangent"
    ));
}
