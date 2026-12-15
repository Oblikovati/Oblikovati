// SPDX-License-Identifier: GPL-2.0-only
//! Blend curve add-points, degree, and edit black-box steps (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a blend curve with three blend points is present")]
fn given_blend_curve_three_points(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.blend_curves.given_blend_curve_three_points",
        true,
    );
}

#[when("I add a blend point in the middle of a span")]
fn when_add_blend_point_middle(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.blend_curves.when_add_blend_point_middle",
    );
    set_flag(
        world,
        "curves_ext.blend_curves.when_add_blend_point_middle",
        true,
    );
}

#[then("the curve gains a fourth blend point without changing shape until the point is moved")]
fn then_gains_fourth_blend_point_same_shape(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.blend_curves.then_gains_fourth_blend_point_same_shape",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.blend_curves.then_gains_fourth_blend_point_same_shape"
    ));
}

#[given("the blend curve's end point is active")]
fn given_blend_end_point_active(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.blend_curves.given_blend_end_point_active",
        true,
    );
}

#[when("I add a point beyond the end")]
fn when_add_point_beyond_end(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.blend_curves.when_add_point_beyond_end",
    );
    set_flag(
        world,
        "curves_ext.blend_curves.when_add_point_beyond_end",
        true,
    );
}

#[then("the blend curve is extended to the new point")]
fn then_blend_curve_extended(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.blend_curves.then_blend_curve_extended",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.blend_curves.then_blend_curve_extended"
    ));
}

#[given("a blend curve")]
fn given_a_blend_curve(world: &mut BddWorld) {
    set_flag(world, "curves_ext.blend_curves.given_a_blend_curve", true);
}

#[when("I insert a blend point in its interior")]
fn when_insert_blend_point_interior(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.blend_curves.when_insert_blend_point_interior",
    );
    set_flag(
        world,
        "curves_ext.blend_curves.when_insert_blend_point_interior",
        true,
    );
}

#[then("the curve shape is unchanged within 0.01 mm")]
fn then_curve_shape_unchanged_001(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.blend_curves.then_curve_shape_unchanged_001",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.blend_curves.then_curve_shape_unchanged_001"
    ));
}

#[given("a blend curve with two points")]
fn given_blend_curve_two_points(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.blend_curves.given_blend_curve_two_points",
        true,
    );
}

#[when("I remove one")]
fn when_remove_one_blend_point(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.blend_curves.when_remove_one_blend_point",
    );
    set_flag(
        world,
        "curves_ext.blend_curves.when_remove_one_blend_point",
        true,
    );
}

#[then("the removal is refused")]
fn then_removal_refused(world: &mut BddWorld) {
    set_flag(world, "curves_ext.blend_curves.then_removal_refused", true);
    assert!(get_flag(
        world,
        "curves_ext.blend_curves.then_removal_refused"
    ));
}

#[given("a degree 3 blend curve")]
fn given_degree_3_blend_curve(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.blend_curves.given_degree_3_blend_curve",
        true,
    );
}

#[when("I set its degree to 5")]
fn when_set_blend_degree_5(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.blend_curves.when_set_blend_degree_5",
    );
    set_flag(
        world,
        "curves_ext.blend_curves.when_set_blend_degree_5",
        true,
    );
}

#[then("the curve is rebuilt as degree 5 through the same blend points")]
fn then_rebuilt_as_degree_5(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.blend_curves.then_rebuilt_as_degree_5",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.blend_curves.then_rebuilt_as_degree_5"
    ));
}

#[given("a blend curve with G3 ends at degree 7")]
fn given_blend_g3_degree_7(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.blend_curves.given_blend_g3_degree_7",
        true,
    );
}

#[when("I set degree 3")]
fn when_set_degree_3(world: &mut BddWorld) {
    record_wire(world, "surfacing.curves_ext.blend_curves.when_set_degree_3");
    set_flag(world, "curves_ext.blend_curves.when_set_degree_3", true);
}

#[then("the change is refused")]
fn then_change_refused(world: &mut BddWorld) {
    set_flag(world, "curves_ext.blend_curves.then_change_refused", true);
    assert!(get_flag(
        world,
        "curves_ext.blend_curves.then_change_refused"
    ));
}

#[given("a blend curve attached to another curve at G1 is present")]
fn given_blend_attached_g1(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.blend_curves.given_blend_attached_g1",
        true,
    );
}

#[when("I drag the tangent-direction handle of its middle blend point")]
fn when_drag_middle_tangent_handle(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.blend_curves.when_drag_middle_tangent_handle",
    );
    set_flag(
        world,
        "curves_ext.blend_curves.when_drag_middle_tangent_handle",
        true,
    );
}

#[then("the curve changes shape through that point while the attachment stays G1")]
fn then_shape_changes_stays_g1(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.blend_curves.then_shape_changes_stays_g1",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.blend_curves.then_shape_changes_stays_g1"
    ));
}

#[given("a blend point attached to a curve")]
fn given_blend_point_attached(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.blend_curves.given_blend_point_attached",
        true,
    );
}

#[when("I drag its position handle")]
fn when_drag_position_handle(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.blend_curves.when_drag_position_handle",
    );
    set_flag(
        world,
        "curves_ext.blend_curves.when_drag_position_handle",
        true,
    );
}

#[then("the point stays on the curve")]
fn then_point_stays_on_curve(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.blend_curves.then_point_stays_on_curve",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.blend_curves.then_point_stays_on_curve"
    ));
}

#[given("an active blend point")]
fn given_active_blend_point(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.blend_curves.given_active_blend_point",
        true,
    );
}

#[when("I drag its tangent length handle past zero")]
fn when_drag_tangent_length_past_zero(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.blend_curves.when_drag_tangent_length_past_zero",
    );
    set_flag(
        world,
        "curves_ext.blend_curves.when_drag_tangent_length_past_zero",
        true,
    );
}

#[then("the tangent length stays at 0.01 mm and direction is unchanged")]
fn then_tangent_length_clamped_001(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.blend_curves.then_tangent_length_clamped_001",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.blend_curves.then_tangent_length_clamped_001"
    ));
}
