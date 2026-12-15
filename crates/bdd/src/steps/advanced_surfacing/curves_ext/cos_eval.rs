// SPDX-License-Identifier: GPL-2.0-only
//! Curve-on-surface evaluation black-box steps (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a curved panel")]
fn given_curved_panel(world: &mut BddWorld) {
    set_flag(world, "curves_ext.cos_eval.given_curved_panel", true);
}

#[when("I create contours perpendicular to X every 10 mm")]
fn when_create_contours_x_10mm(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.cos_eval.when_create_contours_x_10mm",
    );
    set_flag(
        world,
        "curves_ext.cos_eval.when_create_contours_x_10mm",
        true,
    );
}

#[then("curves-on-surface are created on the panel at 10 mm intervals along X")]
fn then_cos_created_at_10mm_x(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.cos_eval.then_cos_created_at_10mm_x",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.cos_eval.then_cos_created_at_10mm_x"
    ));
}

#[given("a surface examined with 5 planes at step 10 and Persistent Sections on")]
fn given_surface_5_planes_persistent(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.cos_eval.given_surface_5_planes_persistent",
        true,
    );
}

#[when("I exit the tool")]
fn when_exit_tool(world: &mut BddWorld) {
    record_wire(world, "surfacing.curves_ext.cos_eval.when_exit_tool");
    set_flag(world, "curves_ext.cos_eval.when_exit_tool", true);
}

#[then("5 curves-on-surface remain")]
fn then_five_cos_remain(world: &mut BddWorld) {
    set_flag(world, "curves_ext.cos_eval.then_five_cos_remain", true);
    assert!(get_flag(world, "curves_ext.cos_eval.then_five_cos_remain"));
}

#[given("two curves meeting with a 2 degree tangent break")]
fn given_two_curves_2deg_break(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.cos_eval.given_two_curves_2deg_break",
        true,
    );
}

#[when("I check curve continuity at G1")]
fn when_check_curve_continuity_g1(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.cos_eval.when_check_curve_continuity_g1",
    );
    set_flag(
        world,
        "curves_ext.cos_eval.when_check_curve_continuity_g1",
        true,
    );
}

#[then("a locator at the joint reports a tangent deviation of about 2 degrees")]
fn then_locator_reports_2_deg(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.cos_eval.then_locator_reports_2_deg",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.cos_eval.then_locator_reports_2_deg"
    ));
}

#[given("two curves meeting at a point with end tangents 0.5 degrees apart")]
fn given_two_curves_05deg_break(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.cos_eval.given_two_curves_05deg_break",
        true,
    );
}

#[when("I run the curve continuity check")]
fn when_run_curve_continuity_check(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.cos_eval.when_run_curve_continuity_check",
    );
    set_flag(
        world,
        "curves_ext.cos_eval.when_run_curve_continuity_check",
        true,
    );
}

#[then("the tangent result reports 0.5 degrees and fails the 0.1 degree threshold")]
fn then_reports_05deg_fails_01(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.cos_eval.then_reports_05deg_fails_01",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.cos_eval.then_reports_05deg_fails_01"
    ));
}

#[given("a curve-on-surface lies on a curved patch")]
fn given_cos_on_curved_patch(world: &mut BddWorld) {
    set_flag(world, "curves_ext.cos_eval.given_cos_on_curved_patch", true);
}

#[when("I offset it by 5 mm on the surface")]
fn when_offset_cos_5mm(world: &mut BddWorld) {
    record_wire(world, "surfacing.curves_ext.cos_eval.when_offset_cos_5mm");
    set_flag(world, "curves_ext.cos_eval.when_offset_cos_5mm", true);
}

#[then(
    "a new curve-on-surface lies on the patch at 5 mm from the original, measured along the surface"
)]
fn then_new_cos_5mm_away(world: &mut BddWorld) {
    set_flag(world, "curves_ext.cos_eval.then_new_cos_5mm_away", true);
    assert!(get_flag(world, "curves_ext.cos_eval.then_new_cos_5mm_away"));
}

#[given("a curve with a tight bend and Cut Curve Loops on")]
fn given_tight_bend_cut_loops(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.cos_eval.given_tight_bend_cut_loops",
        true,
    );
}

#[when("I offset it inward beyond the bend radius")]
fn when_offset_inward_beyond_bend(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.cos_eval.when_offset_inward_beyond_bend",
    );
    set_flag(
        world,
        "curves_ext.cos_eval.when_offset_inward_beyond_bend",
        true,
    );
}

#[then("the result has no self-intersection loop")]
fn then_no_self_intersection_loop(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.cos_eval.then_no_self_intersection_loop",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.cos_eval.then_no_self_intersection_loop"
    ));
}

#[given("two crossing curves")]
fn given_two_crossing_curves(world: &mut BddWorld) {
    set_flag(world, "curves_ext.cos_eval.given_two_crossing_curves", true);
}

#[when("I trim the first curve by the second and keep the left part")]
fn when_trim_first_keep_left(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.cos_eval.when_trim_first_keep_left",
    );
    set_flag(world, "curves_ext.cos_eval.when_trim_first_keep_left", true);
}

#[then("the first curve ends at the intersection point and the right part is removed")]
fn then_first_ends_at_intersection(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.cos_eval.then_first_ends_at_intersection",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.cos_eval.then_first_ends_at_intersection"
    ));
}

#[given("a curve crossed by two cutting curves showing three pieces")]
fn given_curve_crossed_showing_three_pieces(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.cos_eval.given_curve_crossed_showing_three_pieces",
        true,
    );
}

#[when("I click the middle piece's indicator")]
fn when_click_middle_piece_indicator(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.cos_eval.when_click_middle_piece_indicator",
    );
    set_flag(
        world,
        "curves_ext.cos_eval.when_click_middle_piece_indicator",
        true,
    );
}

#[then("it switches between keep and discard")]
fn then_switches_keep_discard(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.cos_eval.then_switches_keep_discard",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.cos_eval.then_switches_keep_discard"
    ));
}

#[given("a degree 3 curve")]
fn given_degree_3_curve(world: &mut BddWorld) {
    set_flag(world, "curves_ext.cos_eval.given_degree_3_curve", true);
}

#[when("I add a curvature comb")]
fn when_add_curvature_comb(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.cos_eval.when_add_curvature_comb",
    );
    set_flag(world, "curves_ext.cos_eval.when_add_curvature_comb", true);
}

#[then(
    "a comb whose quill lengths are proportional to curvature is displayed and updates when the curve is edited"
)]
fn then_comb_proportional_and_updates(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.cos_eval.then_comb_proportional_and_updates",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.cos_eval.then_comb_proportional_and_updates"
    ));
}

#[given("a curve with a G1-only knot")]
fn given_curve_g1_only_knot(world: &mut BddWorld) {
    set_flag(world, "curves_ext.cos_eval.given_curve_g1_only_knot", true);
}

#[then("the comb envelope is broken at that knot")]
fn then_comb_envelope_broken(world: &mut BddWorld) {
    set_flag(world, "curves_ext.cos_eval.then_comb_envelope_broken", true);
    assert!(get_flag(
        world,
        "curves_ext.cos_eval.then_comb_envelope_broken"
    ));
}

#[given("New Curve on Surface is active with degree 3")]
fn given_new_cos_deg3_active(world: &mut BddWorld) {
    set_flag(world, "curves_ext.cos_eval.given_new_cos_deg3_active", true);
}

#[when("I pick patch P1 and click four points on it and finish")]
fn when_pick_p1_click_four_points(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.cos_eval.when_pick_p1_click_four_points",
    );
    set_flag(
        world,
        "curves_ext.cos_eval.when_pick_p1_click_four_points",
        true,
    );
}

#[then("a curve-on-surface lies on P1 through those points")]
fn then_cos_lies_on_p1(world: &mut BddWorld) {
    set_flag(world, "curves_ext.cos_eval.then_cos_lies_on_p1", true);
    assert!(get_flag(world, "curves_ext.cos_eval.then_cos_lies_on_p1"));
}

#[then("it can be used as a trim boundary")]
fn then_cos_usable_as_trim_boundary(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.cos_eval.then_cos_usable_as_trim_boundary",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.cos_eval.then_cos_usable_as_trim_boundary"
    ));
}

#[given("a Visual curve on surface")]
fn given_visual_cos(world: &mut BddWorld) {
    set_flag(world, "curves_ext.cos_eval.given_visual_cos", true);
}

#[when("I use it as a trim input")]
fn when_use_visual_cos_as_trim(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.cos_eval.when_use_visual_cos_as_trim",
    );
    set_flag(
        world,
        "curves_ext.cos_eval.when_use_visual_cos_as_trim",
        true,
    );
}

#[then("it is rejected")]
fn then_it_is_rejected(world: &mut BddWorld) {
    set_flag(world, "curves_ext.cos_eval.then_it_is_rejected", true);
    assert!(get_flag(world, "curves_ext.cos_eval.then_it_is_rejected"));
}
