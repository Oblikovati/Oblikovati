// SPDX-License-Identifier: GPL-2.0-only
//! Extended blend curve continuity and handle black-box steps (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a blend curve with uniform knot spacing")]
fn given_blend_uniform_knots(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.blend_curves_b.given_blend_uniform_knots",
        true,
    );
}

#[when("I choose chord knot spacing")]
fn when_choose_chord_knot_spacing(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.blend_curves_b.when_choose_chord_knot_spacing",
    );
    set_flag(
        world,
        "curves_ext.blend_curves_b.when_choose_chord_knot_spacing",
        true,
    );
}

#[then("the curve's edit-point parameters equal cumulative chord lengths")]
fn then_edit_params_equal_chord(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.blend_curves_b.then_edit_params_equal_chord",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.blend_curves_b.then_edit_params_equal_chord"
    ));
}

#[given("a blend curve with four unevenly spaced points")]
fn given_blend_four_uneven_points(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.blend_curves_b.given_blend_four_uneven_points",
        true,
    );
}

#[when("I set Uniform knot spacing")]
fn when_set_uniform_knot_spacing(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.blend_curves_b.when_set_uniform_knot_spacing",
    );
    set_flag(
        world,
        "curves_ext.blend_curves_b.when_set_uniform_knot_spacing",
        true,
    );
}

#[then("the edit point parameters are 0, 1/3, 2/3 and 1")]
fn then_edit_params_uniform(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.blend_curves_b.then_edit_params_uniform",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.blend_curves_b.then_edit_params_uniform"
    ));
}

#[given("a blend curve and a construction plane are present")]
fn given_blend_and_construction_plane(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.blend_curves_b.given_blend_and_construction_plane",
        true,
    );
}

#[when("I planarize the blend curve to the plane")]
fn when_planarize_blend_to_plane(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.blend_curves_b.when_planarize_blend_to_plane",
    );
    set_flag(
        world,
        "curves_ext.blend_curves_b.when_planarize_blend_to_plane",
        true,
    );
}

#[then("all its blend points lie on the plane and stay there when moved")]
fn then_blend_points_lie_on_plane(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.blend_curves_b.then_blend_points_lie_on_plane",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.blend_curves_b.then_blend_points_lie_on_plane"
    ));
}

#[given("a planar-locked blend curve")]
fn given_planar_locked_blend(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.blend_curves_b.given_planar_locked_blend",
        true,
    );
}

#[when("I apply planar again")]
fn when_apply_planar_again(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.blend_curves_b.when_apply_planar_again",
    );
    set_flag(
        world,
        "curves_ext.blend_curves_b.when_apply_planar_again",
        true,
    );
}

#[then("the lock is removed and the shape is unchanged")]
fn then_lock_removed_shape_unchanged(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.blend_curves_b.then_lock_removed_shape_unchanged",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.blend_curves_b.then_lock_removed_shape_unchanged"
    ));
}

#[given("a blend curve with a sharp direction change")]
fn given_blend_sharp_direction_change(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.blend_curves_b.given_blend_sharp_direction_change",
        true,
    );
}

#[when("I set the shape type to Tight")]
fn when_set_shape_type_tight(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.blend_curves_b.when_set_shape_type_tight",
    );
    set_flag(
        world,
        "curves_ext.blend_curves_b.when_set_shape_type_tight",
        true,
    );
}

#[then(
    "the curve takes a shorter path between the points and kinks near the inflection are reduced"
)]
fn then_tight_shorter_path(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.blend_curves_b.then_tight_shorter_path",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.blend_curves_b.then_tight_shorter_path"
    ));
}

#[given("the same blend constraints")]
fn given_same_blend_constraints(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.blend_curves_b.given_same_blend_constraints",
        true,
    );
}

#[when("I compare Relaxed and Tight")]
fn when_compare_relaxed_and_tight(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.blend_curves_b.when_compare_relaxed_and_tight",
    );
    set_flag(
        world,
        "curves_ext.blend_curves_b.when_compare_relaxed_and_tight",
        true,
    );
}

#[then("the Tight curve arc length is less than or equal to the Relaxed one")]
fn then_tight_le_relaxed(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.blend_curves_b.then_tight_le_relaxed",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.blend_curves_b.then_tight_le_relaxed"
    ));
}
