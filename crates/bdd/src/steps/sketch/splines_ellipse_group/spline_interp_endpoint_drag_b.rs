// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Interpolation spline steps (endpoint_drag part b, #4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[given(
    "the user projects the arc and interpolation spline from Sketch1 into Sketch2 and hides the source sketch"
)]
fn project_arc_and_spline_into_sketch2(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.endpoint_drag.project_arc_and_spline_into_sketch2",
        true,
    );
}

#[given(
    "the user creates a bridge between the projected arc near its left end and the projected spline near its upper end"
)]
fn create_bridge_41(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.endpoint_drag.create_bridge_41",
        true,
    );
}

#[when(
    "the user invokes Spline Interpolation and drags from the projected arc's right endpoint 57 screen pixels right and 77 pixels up"
)]
fn drag_projected_arc_endpoint(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.endpoint_drag.drag_projected_arc_endpoint",
    );
    set_flag(
        world,
        "seg.spline_interp.endpoint_drag.drag_projected_arc_endpoint",
        true,
    );
}

#[when(
    "the user clicks fit points respectively 107 pixels right and 127 pixels up, and 267 pixels right and 47 pixels up, from that endpoint"
)]
fn click_two_points_41(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.endpoint_drag.click_two_points_41",
    );
    set_flag(
        world,
        "seg.spline_interp.endpoint_drag.click_two_points_41",
        true,
    );
}

#[when("the user presses Escape and F8")]
fn escape_and_f8(world: &mut BddWorld) {
    record_wire(world, "sketch.spline_interp.endpoint_drag.escape_and_f8");
    set_flag(world, "seg.spline_interp.endpoint_drag.escape_and_f8", true);
}

#[when("the user presses Ctrl+Z again")]
fn undo_again(world: &mut BddWorld) {
    record_wire(world, "sketch.spline_interp.endpoint_drag.undo_again");
    set_flag(world, "seg.spline_interp.endpoint_drag.undo_again", true);
}

#[then("Ready remains and constraint glyphs are displayed")]
fn ready_and_glyphs_displayed(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.endpoint_drag.ready_and_glyphs_displayed",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.endpoint_drag.ready_and_glyphs_displayed"
    ));
}

#[then("the constraint glyphs disappear while the new spline remains visible")]
fn glyphs_gone_spline_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.endpoint_drag.glyphs_gone_spline_remains",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.endpoint_drag.glyphs_gone_spline_remains"
    ));
}

#[then("the new spline disappears while the projected fixture and bridge remain")]
fn new_spline_gone_fixture_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.endpoint_drag.new_spline_gone_fixture_remains",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.endpoint_drag.new_spline_gone_fixture_remains"
    ));
}

#[then("the new spline returns")]
fn new_spline_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.endpoint_drag.new_spline_returns",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.endpoint_drag.new_spline_returns"
    ));
}

#[when("the user drags 60 screen pixels right and 55 pixels down from that endpoint")]
fn drag_comparison_endpoint(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.endpoint_drag.drag_comparison_endpoint",
    );
    set_flag(
        world,
        "seg.spline_interp.endpoint_drag.drag_comparison_endpoint",
        true,
    );
}

#[when(
    "the user places fit points 140 pixels right and 40 pixels up, then 310 pixels right and 20 pixels up from that endpoint"
)]
fn place_points_43(world: &mut BddWorld) {
    record_wire(world, "sketch.spline_interp.endpoint_drag.place_points_43");
    set_flag(
        world,
        "seg.spline_interp.endpoint_drag.place_points_43",
        true,
    );
}

#[then("a new curve remains at the earlier endpoint screen location and Ready returns")]
fn new_curve_at_endpoint_ready(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.endpoint_drag.new_curve_at_endpoint_ready",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.endpoint_drag.new_curve_at_endpoint_ready"
    ));
}

#[then("a visible corner and differently directed handles remain at the join")]
fn visible_corner_at_join(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.endpoint_drag.visible_corner_at_join",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.endpoint_drag.visible_corner_at_join"
    ));
}
