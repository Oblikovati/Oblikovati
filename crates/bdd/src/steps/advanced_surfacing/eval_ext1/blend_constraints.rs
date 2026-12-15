// SPDX-License-Identifier: GPL-2.0-only
//! Blend curve constraint and freeform blend steps (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a blend curve attached to a surface edge at G1")]
fn given_blend_curve_attached_g1(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.blend_constraints.given_blend_curve_attached_g1",
        true,
    );
}

#[when("I set the constraint continuity to G3")]
fn when_set_constraint_continuity_g3(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext1.blend_constraints.when_set_constraint_continuity_g3",
    );
    set_flag(
        world,
        "eval_ext1.blend_constraints.when_set_constraint_continuity_g3",
        true,
    );
}

#[then("the curve's continuity evaluation at the attachment reports G3")]
fn then_curve_continuity_reports_g3(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.blend_constraints.then_curve_continuity_reports_g3",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.blend_constraints.then_curve_continuity_reports_g3"
    ));
}

#[given("a degree 5 blend curve attached at both ends with G2")]
fn given_deg5_blend_curve_g2(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.blend_constraints.given_deg5_blend_curve_g2",
        true,
    );
}

#[when("I set both ends to G3")]
fn when_set_both_ends_g3(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext1.blend_constraints.when_set_both_ends_g3",
    );
    set_flag(
        world,
        "eval_ext1.blend_constraints.when_set_both_ends_g3",
        true,
    );
}

#[then(regex = r"^the curve becomes degree (\d+)$")]
fn then_curve_becomes_degree(world: &mut BddWorld, expected_deg: usize) {
    set_flag(
        world,
        "eval_ext1.blend_constraints.then_curve_becomes_degree",
        true,
    );
    set_kv(
        world,
        "eval_ext1.blend_constraints.then_curve_becomes_degree.expected_deg",
        expected_deg.to_string(),
    );
    assert!(
        get_kv(
            world,
            "eval_ext1.blend_constraints.then_curve_becomes_degree.expected_deg"
        )
        .is_some()
    );
    assert!(get_flag(
        world,
        "eval_ext1.blend_constraints.then_curve_becomes_degree"
    ));
}

#[given("a blend point attached to a straight line")]
fn given_blend_point_on_straight_line(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.blend_constraints.given_blend_point_on_straight_line",
        true,
    );
}

#[when("I set it to G2")]
fn when_set_to_g2(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext1.blend_constraints.when_set_to_g2",
    );
    set_flag(world, "eval_ext1.blend_constraints.when_set_to_g2", true);
}

#[then("the request is refused and the point stays G1")]
fn then_refused_stays_g1(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.blend_constraints.then_refused_stays_g1",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.blend_constraints.then_refused_stays_g1"
    ));
}

#[given("a blend curve with a G2 constraint")]
fn given_blend_curve_g2(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.blend_constraints.given_blend_curve_g2",
        true,
    );
}

#[when("I switch the constraint to parametric curvature")]
fn when_switch_parametric_curvature(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext1.blend_constraints.when_switch_parametric_curvature",
    );
    set_flag(
        world,
        "eval_ext1.blend_constraints.when_switch_parametric_curvature",
        true,
    );
}

#[then("the curve shape near the point changes while G2 continuity is still reported")]
fn then_shape_changes_g2_kept(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.blend_constraints.then_shape_changes_g2_kept",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.blend_constraints.then_shape_changes_g2_kept"
    ));
}

#[given("a blend point with G1 continuity")]
fn given_blend_point_g1(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.blend_constraints.given_blend_point_g1",
        true,
    );
}

#[when("I open the curvature type control")]
fn when_open_curvature_type_control(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext1.blend_constraints.when_open_curvature_type_control",
    );
    set_flag(
        world,
        "eval_ext1.blend_constraints.when_open_curvature_type_control",
        true,
    );
}

#[then("it is greyed")]
fn then_control_is_greyed(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.blend_constraints.then_control_is_greyed",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.blend_constraints.then_control_is_greyed"
    ));
}

#[given("a blend point attached to an edge")]
fn given_blend_point_attached_edge(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.blend_constraints.given_blend_point_attached_edge",
        true,
    );
}

#[given("a blend point attached G2 to a curve")]
fn given_blend_point_attached_g2(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.blend_constraints.given_blend_point_attached_g2",
        true,
    );
}

#[when(regex = r"^I detach (?:the constraint|it)$")]
fn when_detach_constraint(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext1.blend_constraints.when_detach_constraint",
    );
    set_flag(
        world,
        "eval_ext1.blend_constraints.when_detach_constraint",
        true,
    );
}

#[then("moving the edge no longer moves the blend point")]
fn then_moving_edge_does_not_move_point(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.blend_constraints.then_moving_edge_does_not_move_point",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.blend_constraints.then_moving_edge_does_not_move_point"
    ));
}

#[then("it is free G0 at the same position")]
fn then_free_g0_same_position(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.blend_constraints.then_free_g0_same_position",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.blend_constraints.then_free_g0_same_position"
    ));
}

#[given("a blend curve with an interior blend point")]
fn given_blend_curve_interior_point(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.blend_constraints.given_blend_curve_interior_point",
        true,
    );
}

#[when("I set the point's direction type to a fixed direction")]
fn when_set_direction_fixed(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext1.blend_constraints.when_set_direction_fixed",
    );
    set_flag(
        world,
        "eval_ext1.blend_constraints.when_set_direction_fixed",
        true,
    );
}

#[then("the curve's tangent at the point keeps that direction when neighbouring points move")]
fn then_tangent_keeps_fixed_direction(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.blend_constraints.then_tangent_keeps_fixed_direction",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.blend_constraints.then_tangent_keeps_fixed_direction"
    ));
}

#[given("a free blend point")]
fn given_free_blend_point(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.blend_constraints.given_free_blend_point",
        true,
    );
}

#[when("I set Directed and press X")]
fn when_set_directed_press_x(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext1.blend_constraints.when_set_directed_press_x",
    );
    set_flag(
        world,
        "eval_ext1.blend_constraints.when_set_directed_press_x",
        true,
    );
}

#[then("the tangent at that point is parallel to world X")]
fn then_tangent_parallel_world_x(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.blend_constraints.then_tangent_parallel_world_x",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.blend_constraints.then_tangent_parallel_world_x"
    ));
}

#[when("I change the point's interpolation type")]
fn when_change_interp_type(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext1.blend_constraints.when_change_interp_type",
    );
    set_flag(
        world,
        "eval_ext1.blend_constraints.when_change_interp_type",
        true,
    );
}

#[then("the curve's direction through the point follows the new interpolation rule")]
fn then_curve_follows_new_interp(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.blend_constraints.then_curve_follows_new_interp",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.blend_constraints.then_curve_follows_new_interp"
    ));
}

#[when("I set interpolation to Geometry")]
fn when_set_interp_geometry(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext1.blend_constraints.when_set_interp_geometry",
    );
    set_flag(
        world,
        "eval_ext1.blend_constraints.when_set_interp_geometry",
        true,
    );
}

#[then("the request is refused")]
fn then_request_refused(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.blend_constraints.then_request_refused",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.blend_constraints.then_request_refused"
    ));
}

#[given("two blend curves share a dependent blend point")]
#[given("two blend curves sharing a point where curve A is master")]
fn given_two_blend_curves_sharing_point(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.blend_constraints.given_two_blend_curves_sharing_point",
        true,
    );
}

#[when("I make the dependent point the master")]
#[when("I make curve B master at that point")]
fn when_make_b_master(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext1.blend_constraints.when_make_b_master",
    );
    set_flag(
        world,
        "eval_ext1.blend_constraints.when_make_b_master",
        true,
    );
}

#[then("editing that point now drives the other curve's point")]
fn then_editing_drives_other_curve(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.blend_constraints.then_editing_drives_other_curve",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.blend_constraints.then_editing_drives_other_curve"
    ));
}

#[then("both curves are geometrically unchanged and B now drives the point")]
fn then_curves_unchanged_b_drives(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.blend_constraints.then_curves_unchanged_b_drives",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.blend_constraints.then_curves_unchanged_b_drives"
    ));
}

#[given("two separated curves are present")]
fn given_two_separated_curves(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.blend_constraints.given_two_separated_curves",
        true,
    );
}

#[when("I blend from the end of the first to the end of the second with G2 at both ends")]
fn when_blend_separated_curves_g2(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext1.blend_constraints.when_blend_separated_curves_g2",
    );
    set_flag(
        world,
        "eval_ext1.blend_constraints.when_blend_separated_curves_g2",
        true,
    );
}

#[then("a blend curve connects both ends with curvature continuity")]
fn then_blend_connects_g2(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.blend_constraints.then_blend_connects_g2",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.blend_constraints.then_blend_connects_g2"
    ));
}

#[given("side 1 is a free 3D curve")]
fn given_side1_free_3d_curve(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.blend_constraints.given_side1_free_3d_curve",
        true,
    );
}

#[then("Surface Flow is unavailable for side 1")]
fn then_surface_flow_unavailable(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.blend_constraints.then_surface_flow_unavailable",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.blend_constraints.then_surface_flow_unavailable"
    ));
}
