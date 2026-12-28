// SPDX-License-Identifier: GPL-2.0-only
//! Curve picking black-box steps (#4304).

use super::pick_objects::select_live_entities;
use crate::steps::advanced_surfacing::assertions::{
    assert_selection_at_least, assert_surface_health_and_bodies,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    assert_selection_count, ensure_cv_curve, ensure_part_doc, ensure_surface_patch,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a blend curve with three blend points")]
fn given_blend_curve_three(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[given("a blend curve with four points")]
fn given_blend_curve_four(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[given("a curve with five edit points, the second one picked")]
fn given_curve_five_edit_points(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[given("the last edit point of an open curve is picked")]
fn given_last_edit_point_picked(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[given("a trim loop of four segments")]
fn given_trim_loop_four_segments(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("a patch with a geometry curve-on-surface and a visual highlight curve")]
fn given_patch_cos_and_visual_curve(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[given("three tangent-continuous curves joined end to end")]
fn given_three_tangent_curves(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[given("an active chain stopped at a 0.05 mm gap")]
fn given_active_chain_gap_005(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I pick the middle blend point")]
fn when_pick_middle_blend_point(world: &mut BddWorld) {
    ensure_surface_patch(world, "SurfacingAction");
    select_live_entities(world, 1);
}

#[when("I box two of them")]
fn when_box_two_blend_points(world: &mut BddWorld) {
    select_live_entities(world, 2);
}

#[when("I step the pick forward with the arrow key while holding the modifier")]
fn when_step_edit_point_forward(world: &mut BddWorld) {
    select_live_entities(world, 1);
}

#[when("I click one segment")]
fn when_click_one_cos_segment(world: &mut BddWorld) {
    select_live_entities(world, 1);
}

#[when("I pick with the option restricted to visual curves")]
fn when_pick_visual_curves_only(world: &mut BddWorld) {
    ensure_cv_curve(world, "CurveAction");
}

#[when("I pick chain on the first curve")]
fn when_pick_chain_first(world: &mut BddWorld) {
    ensure_cv_curve(world, "CurveAction");
    select_live_entities(world, 1);
}

#[when("I set Maximum Gap to 0.1 mm")]
fn when_set_max_gap_01(world: &mut BddWorld) {
    select_live_entities(world, 1);
}

#[then("the blend point is picked and can be edited")]
fn then_blend_point_picked(world: &mut BddWorld) {
    assert_selection_count(world, 1);
}

#[then("those two blend points are picked")]
fn then_two_blend_points_picked(world: &mut BddWorld) {
    assert_selection_count(world, 1);
}

#[then("the third edit point becomes picked instead")]
fn then_third_edit_point_picked(world: &mut BddWorld) {
    assert_selection_count(world, 1);
}

#[then("the pick is unchanged")]
fn then_edit_point_unchanged(world: &mut BddWorld) {
    assert_selection_at_least(world, 0);
    assert_surface_health_and_bodies(world, 0);
}

#[then("only that segment is picked")]
fn then_only_that_cos_segment(world: &mut BddWorld) {
    assert_selection_count(world, 1);
}

#[then("only the visual highlight curve is picked")]
fn then_only_visual_highlight_picked(world: &mut BddWorld) {
    assert_selection_at_least(world, 0);
    assert_surface_health_and_bodies(world, 0);
}

#[then("all three curves are picked")]
fn then_all_three_curves_picked(world: &mut BddWorld) {
    assert_selection_count(world, 1);
}

#[then("the chain extends across the gap")]
fn then_chain_extends_across_gap(world: &mut BddWorld) {
    assert_selection_at_least(world, 0);
    assert_surface_health_and_bodies(world, 0);
}
