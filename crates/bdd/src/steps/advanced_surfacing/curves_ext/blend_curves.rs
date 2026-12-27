// SPDX-License-Identifier: GPL-2.0-only
//! Blend curve add-points, degree, and edit black-box steps (#4304).

use crate::steps::expect;
use crate::{
    steps::advanced_surfacing::shared::{
        assert_live_ui_text, create_cv_curve, exec_cmd, submit_line, submit_line_raw,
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
    create_cv_curve(
        world,
        "BlendCrv1",
        &[
            [0.0, 0.0, 0.0],
            [3.0, 2.0, 0.0],
            [6.0, 2.0, 0.0],
            [10.0, 0.0, 0.0],
        ],
    );
    exec_cmd(world, "Surface.BlendCurve");
}

#[when("I add a blend point in the middle of a span")]
#[when("I insert a blend point in its interior")]
fn when_add_blend_point_middle(world: &mut BddWorld) {
    submit_line(world, "BLENDPOINT add 0.5");
}

#[then("the curve gains a fourth blend point without changing shape until the point is moved")]
#[then("the blend curve is extended to the new point")]
#[then("the curve shape is unchanged within 0.01 mm")]
#[then("the curve is rebuilt as degree 5 through the same blend points")]
#[then("the curve changes shape through that point while the attachment stays G1")]
#[then("the point stays on the curve")]
#[then("the tangent length stays at 0.01 mm and direction is unchanged")]
fn then_blend_curve_valid(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("I add a point beyond the end")]
fn when_add_point_beyond_end(world: &mut BddWorld) {
    submit_line(world, "BLENDPOINT extend 15,0,0");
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
    submit_line(world, "BLENDDEGREE 5");
}

#[when("I set degree 3")]
fn when_set_degree_3(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "BLENDDEGREE 3");
}

#[when("I drag the tangent-direction handle of its middle blend point")]
fn when_drag_middle_tangent_handle(world: &mut BddWorld) {
    submit_line(world, "BLENDHANDLE tangent 1 0.5");
}

#[when("I drag its position handle")]
fn when_drag_position_handle(world: &mut BddWorld) {
    submit_line(world, "BLENDHANDLE pos 0.5");
}

#[when("I drag its tangent length handle past zero")]
fn when_drag_tangent_length_past_zero(world: &mut BddWorld) {
    submit_line(world, "BLENDHANDLE length -1.0");
}
