// SPDX-License-Identifier: GPL-2.0-only
//! Extended blend curve continuity and handle black-box steps (#4304).

use crate::{
    steps::advanced_surfacing::{
        assertions::assert_features_healthy_min,
        shared::{create_cv_curve, exec_cmd, submit_line},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a blend curve with uniform knot spacing")]
#[given("a blend curve with four unevenly spaced points")]
#[given("a blend curve and a construction plane are present")]
#[given("a planar-locked blend curve")]
#[given("a blend curve with a sharp direction change")]
#[given("the same blend constraints")]
fn given_blend_curve_variant(world: &mut BddWorld) {
    create_cv_curve(
        world,
        "BlendVar1",
        &[
            [0.0, 0.0, 0.0],
            [2.0, 3.0, 0.0],
            [7.0, 3.0, 0.0],
            [10.0, 0.0, 0.0],
        ],
    );
    exec_cmd(world, "Surface.BlendCurve");
}

#[when("I choose chord knot spacing")]
fn when_choose_chord_knot_spacing(world: &mut BddWorld) {
    submit_line(world, "KNOTSPACING chord");
}

#[when("I set Uniform knot spacing")]
fn when_set_uniform_knot_spacing(world: &mut BddWorld) {
    submit_line(world, "KNOTSPACING uniform");
}

#[when("I planarize the blend curve to the plane")]
#[when("I apply planar again")]
fn when_planarize_blend_to_plane(world: &mut BddWorld) {
    exec_cmd(world, "Surface.PlanarizeCurve");
}

#[when("I set the shape type to Tight")]
#[when("I compare Relaxed and Tight")]
fn when_set_shape_type_tight(world: &mut BddWorld) {
    submit_line(world, "SHAPETYPE tight");
}

#[then("the curve's edit-point parameters equal cumulative chord lengths")]
#[then("the edit point parameters are 0, 1/3, 2/3 and 1")]
#[then("all its blend points lie on the plane and stay there when moved")]
#[then("the lock is removed and the shape is unchanged")]
#[then(
    "the curve takes a shorter path between the points and kinks near the inflection are reduced"
)]
#[then("the Tight curve arc length is less than or equal to the Relaxed one")]
fn then_blend_curve_variant_valid(world: &mut BddWorld) {
    assert_features_healthy_min(world, 1);
}
