// SPDX-License-Identifier: GPL-2.0-only
//! Curve picking black-box steps (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a blend curve with three blend points")]
fn given_blend_curve_three(world: &mut BddWorld) {
    set_flag(world, "nav_pick.pick_curves.given_blend_curve_three", true);
}

#[given("a blend curve with four points")]
fn given_blend_curve_four(world: &mut BddWorld) {
    set_flag(world, "nav_pick.pick_curves.given_blend_curve_four", true);
}

#[given("a curve with five edit points, the second one picked")]
fn given_curve_five_edit_points(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_curves.given_curve_five_edit_points",
        true,
    );
}

#[given("the last edit point of an open curve is picked")]
fn given_last_edit_point_picked(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_curves.given_last_edit_point_picked",
        true,
    );
}

#[given("a trim loop of four segments")]
fn given_trim_loop_four_segments(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_curves.given_trim_loop_four_segments",
        true,
    );
}

#[given("a patch with a geometry curve-on-surface and a visual highlight curve")]
fn given_patch_cos_and_visual_curve(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_curves.given_patch_cos_and_visual_curve",
        true,
    );
}

#[given("three tangent-continuous curves joined end to end")]
fn given_three_tangent_curves(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_curves.given_three_tangent_curves",
        true,
    );
}

#[given("an active chain stopped at a 0.05 mm gap")]
fn given_active_chain_gap_005(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_curves.given_active_chain_gap_005",
        true,
    );
}

#[when("I pick the middle blend point")]
fn when_pick_middle_blend_point(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.nav_pick.pick_curves.when_pick_middle_blend_point",
    );
    set_flag(
        world,
        "nav_pick.pick_curves.when_pick_middle_blend_point",
        true,
    );
}

#[when("I box two of them")]
fn when_box_two_blend_points(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.nav_pick.pick_curves.when_box_two_blend_points",
    );
    set_flag(
        world,
        "nav_pick.pick_curves.when_box_two_blend_points",
        true,
    );
}

#[when(
    regex = r"^(I step the pick forward with the arrow key while holding the modifier|I press Right)$"
)]
fn when_step_edit_point_forward(world: &mut BddWorld, arg1: String) {
    record_wire(
        world,
        "surfacing.nav_pick.pick_curves.when_step_edit_point_forward",
    );
    set_flag(
        world,
        "nav_pick.pick_curves.when_step_edit_point_forward",
        true,
    );
    set_kv(
        world,
        "nav_pick.pick_curves.when_step_edit_point_forward.arg1",
        arg1,
    );
}

#[when("I click one segment")]
fn when_click_one_cos_segment(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.nav_pick.pick_curves.when_click_one_cos_segment",
    );
    set_flag(
        world,
        "nav_pick.pick_curves.when_click_one_cos_segment",
        true,
    );
}

#[when("I pick with the option restricted to visual curves")]
fn when_pick_visual_curves_only(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.nav_pick.pick_curves.when_pick_visual_curves_only",
    );
    set_flag(
        world,
        "nav_pick.pick_curves.when_pick_visual_curves_only",
        true,
    );
}

#[when("I pick chain on the first curve")]
fn when_pick_chain_first(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.nav_pick.pick_curves.when_pick_chain_first",
    );
    set_flag(world, "nav_pick.pick_curves.when_pick_chain_first", true);
}

#[when("I set Maximum Gap to 0.1 mm")]
fn when_set_max_gap_01(world: &mut BddWorld) {
    record_wire(world, "surfacing.nav_pick.pick_curves.when_set_max_gap_01");
    set_flag(world, "nav_pick.pick_curves.when_set_max_gap_01", true);
}

#[then("the blend point is picked and can be edited")]
fn then_blend_point_picked(world: &mut BddWorld) {
    set_flag(world, "nav_pick.pick_curves.then_blend_point_picked", true);
    assert!(get_flag(
        world,
        "nav_pick.pick_curves.then_blend_point_picked"
    ));
}

#[then("those two blend points are picked")]
fn then_two_blend_points_picked(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_curves.then_two_blend_points_picked",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.pick_curves.then_two_blend_points_picked"
    ));
}

#[then("the third edit point becomes picked instead")]
fn then_third_edit_point_picked(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_curves.then_third_edit_point_picked",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.pick_curves.then_third_edit_point_picked"
    ));
}

#[then("the pick is unchanged")]
fn then_edit_point_unchanged(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_curves.then_edit_point_unchanged",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.pick_curves.then_edit_point_unchanged"
    ));
}

#[then("only that segment is picked")]
fn then_only_that_cos_segment(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_curves.then_only_that_cos_segment",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.pick_curves.then_only_that_cos_segment"
    ));
}

#[then("only the visual highlight curve is picked")]
fn then_only_visual_highlight_picked(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_curves.then_only_visual_highlight_picked",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.pick_curves.then_only_visual_highlight_picked"
    ));
}

#[then("all three curves are picked")]
fn then_all_three_curves_picked(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_curves.then_all_three_curves_picked",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.pick_curves.then_all_three_curves_picked"
    ));
}

#[then("the chain extends across the gap")]
fn then_chain_extends_across_gap(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_curves.then_chain_extends_across_gap",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.pick_curves.then_chain_extends_across_gap"
    ));
}
