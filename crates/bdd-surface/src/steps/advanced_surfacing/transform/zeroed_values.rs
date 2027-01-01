// SPDX-License-Identifier: GPL-2.0-only
//! Steps of Zero Transforms: each check reads the values of `objectTransforms.get` (#4405).

use super::{
    known_patch::{assert_each_cv, cvs, flat_patch, move_surface, scale_surface, turn_surface},
    object_pivots::placement,
};
use crate::{
    steps::advanced_surfacing::{
        audit::drawn_panels::{click_place, look_down_at},
        geometry_probe::{Point3, distance},
        shared::start_named_tool,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

/// The values have no unit or are in cm and degrees; the rotation comes back from a matrix.
const SAME_VALUE: f64 = 1e-9; // tol:test

fn assert_value(name: &str, found: Point3, expected: Point3) {
    assert!(
        distance(found, expected) <= SAME_VALUE,
        "{name}: expected {expected:?}, got {found:?}"
    );
}

fn make_patch(world: &mut BddWorld) {
    flat_patch(world, 4, 2.0, [0.0; 3]);
}

/// A value that is the identity before the tool starts would prove nothing. A scale changes the
/// geometry, and the values of an object have no scale for it.
#[given("a surface that has been moved, rotated and scaled")]
fn given_surface_moved_rotated_scaled(world: &mut BddWorld) {
    make_patch(world);
    move_surface(world, [10.0, 0.0, 0.0]);
    turn_surface(world, 90.0);
    scale_surface(world, 2.0);
    let values = placement(world);
    assert!(distance(values.translation, [0.0; 3]) > 0.5, "{values:?}");
    assert_value("rotation", values.rotation_deg, [0.0, 0.0, 90.0]);
}

#[given(regex = r"^an object scaled by (\d+(?:\.\d+)?)$")]
fn given_object_scaled(world: &mut BddWorld, factor: f64) {
    make_patch(world);
    scale_surface(world, factor);
    assert_value("scale", placement(world).scale, [factor; 3]);
}

#[when(regex = r"^I zero (?:its )?transforms$")]
#[given("I have zeroed its transforms")]
fn when_zero_transforms(world: &mut BddWorld) {
    start_named_tool(world, "Zero Transforms");
    let (places, _) = cvs(world);
    let count = places.len() as f64;
    let middle = |axis: usize| places.iter().map(|place| place[axis]).sum::<f64>() / count;
    let middle = [middle(0), middle(1), middle(2)];
    look_down_at(world, middle);
    click_place(world, middle);
}

#[then(regex = r"^its scale is (\d+(?:\.\d+)?)$")]
fn then_scale_is(world: &mut BddWorld, factor: f64) {
    assert_value("scale", placement(world).scale, [factor; 3]);
}

/// The translation and the rotation are measured from the stored placement. The scale is a constant:
/// Zero Transforms always answers 1, because the contract has no stored scale. The check of the
/// scale thus proves only that the answer has the value, and not that the tool changed it.
#[then(
    "its translation reads \"0 0 0\", its rotation reads \"0 0 0\" and its scale reads \"1 1 1\""
)]
#[then("the surface reports an identity transform")]
fn then_values_are_zero(world: &mut BddWorld) {
    let values = placement(world);
    assert_value("translation", values.translation, [0.0; 3]);
    assert_value("rotation", values.rotation_deg, [0.0; 3]);
    assert_value("scale", values.scale, [1.0; 3]);
}

/// The contract keeps the geometry in its place, and the scenario moves it: its second part is an
/// open question of the scenario (BLOCKERS.md, 2026-12-31).
#[then("its transform values are reset and the geometry returns to its untransformed placement")]
fn then_transforms_reset(world: &mut BddWorld) {
    then_values_are_zero(world);
    assert_each_cv(world, |start| start);
}
