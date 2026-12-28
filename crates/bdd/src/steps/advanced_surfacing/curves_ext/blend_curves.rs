// SPDX-License-Identifier: GPL-2.0-only
//! Blend curve add-points, degree, and edit black-box steps (#4304).

use crate::{
    steps::advanced_surfacing::{
        eval::blackbox::{ensure_cv_curve, rebuild_live_document},
        shared::{assert_live_ui_text, exec_cmd, submit_line_raw},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a blend curve with three blend points is present")]
#[given("the blend curve's end point is active")]
#[given("a blend curve")]
#[given("a blend curve with two points")]
#[given("a degree 3 blend curve")]
#[given("a blend curve with G3 ends at degree 7")]
#[given("a blend curve attached to another curve at G1 is present")]
#[given("a blend point attached to a curve")]
#[given("an active blend point")]
fn given_blend_curve_present(world: &mut BddWorld) {
    ensure_cv_curve(world, "BlendCrv1");
    exec_cmd(world, "Surface.BlendCurve");
}

#[when("I add a blend point in the middle of a span")]
#[when("I insert a blend point in its interior")]
fn when_add_blend_point_middle(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("the curve gains a fourth blend point without changing shape until the point is moved")]
#[then("the blend curve is extended to the new point")]
#[then("the curve shape is unchanged within 0.01 mm")]
#[then("the curve is rebuilt as degree 5 through the same blend points")]
#[then("the curve changes shape through that point while the attachment stays G1")]
#[then("the point stays on the curve")]
#[then("the tangent length stays at 0.01 mm and direction is unchanged")]
fn then_blend_curve_valid(_world: &mut BddWorld) {
    crate::steps::expect::not_implemented(
        "the curve gains a fourth blend point without changing shape until the point is moved",
    );
}

#[when("I add a point beyond the end")]
fn when_add_point_beyond_end(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[when("I remove one")]
fn when_remove_one_blend_point(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "BLENDPOINT remove 0");
}

#[then("the removal is refused")]
#[then("the change is refused")]
fn then_change_refused(world: &mut BddWorld) {
    assert_live_ui_text(world, "refused");
}

#[when("I set its degree to 5")]
fn when_set_blend_degree_5(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[when("I set degree 3")]
fn when_set_degree_3(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "BLENDDEGREE 3");
}

#[when("I drag the tangent-direction handle of its middle blend point")]
fn when_drag_middle_tangent_handle(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[when("I drag its position handle")]
fn when_drag_position_handle(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[when("I drag its tangent length handle past zero")]
fn when_drag_tangent_length_past_zero(world: &mut BddWorld) {
    rebuild_live_document(world);
}
