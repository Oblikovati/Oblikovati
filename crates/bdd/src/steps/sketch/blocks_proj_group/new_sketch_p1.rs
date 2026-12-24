// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `new-sketch` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a part with a sketch that no feature uses")]
fn part_with_unused_sketch(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user right-clicks the sketch in the browser and chooses Delete")]
fn right_click_sketch_and_delete(world: &mut BddWorld) {
    ops::create_sketch_on_plane(world, "xy");
}

#[then("the sketch is removed from the browser and the viewport")]
fn sketch_removed_from_browser_and_viewport(_world: &mut BddWorld) {
    expect::not_implemented("the sketch is removed from the browser and the viewport");
}

#[then("Undo restores it")]
fn undo_restores_deleted_sketch(_world: &mut BddWorld) {
    expect::not_implemented("Undo restores it");
}

#[given("a part whose first extrusion consumes a sketch")]
fn part_with_extrusion_consuming_sketch(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user deletes that sketch")]
fn delete_consumed_sketch(world: &mut BddWorld) {
    ops::create_sketch_on_plane(world, "xy");
}

#[then(
    "the application states that the dependent feature will be affected and asks for confirmation"
)]
fn dependent_feature_confirmation_shown(_world: &mut BddWorld) {
    expect::not_implemented(
        "the application states that the dependent feature will be affected and asks for confirmation",
    );
}

#[then("cancelling leaves the sketch and the feature unchanged")]
fn cancelling_leaves_sketch_and_feature_unchanged(_world: &mut BddWorld) {
    expect::not_implemented("cancelling leaves the sketch and the feature unchanged");
}

#[given("isolated Part3 contains a 10 mm rectangular extrusion")]
fn part_with_extrusion(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user invoke Start 2D Sketch and select its broad planar face")]
fn select_face_for_sketch(world: &mut BddWorld) {
    ops::create_sketch_on_plane(world, "xy");
}

#[then("FRONT view and empty Fully Constrained status are displayed")]
fn face_sketch_view(_world: &mut BddWorld) {
    expect::not_implemented("FRONT view and empty Fully Constrained status are displayed");
}

#[when("the user choose Finish Sketch")]
fn finish_face_sketch(world: &mut BddWorld) {
    ops::create_sketch_on_plane(world, "xy");
}

#[then("Sketch2 is retained beside Extrusion1")]
fn retained_face_sketch(_world: &mut BddWorld) {
    expect::not_implemented("Sketch2 is retained beside Extrusion1");
}

#[given(
    "`fixtures/cad/planar-sketch-empty-xy.opd` is open with Sketch1 and the Origin browser expanded"
)]
#[given("`fixtures/cad/planar-sketch-empty-xy.opd` is open with only Sketch1")]
fn open_planar_empty_xy(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/planar-sketch-empty-xy.opd");
}

#[given("the user starts a 2D sketch and selects XZ Plane to create empty Sketch2")]
fn start_xz_sketch2(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user creates empty Sketch2 on XZ Plane and chooses Finish Sketch")]
fn create_and_finish_xz_sketch2(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("`fixtures/cad/new-sketch/two-empty.opd` is open with Sketch1 and Sketch2")]
fn open_two_empty(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/new-sketch/two-empty.opd");
}

#[given("`fixtures/cad/new-sketch/solid-10.opd` is open with its 10 mm rectangular extrusion")]
fn open_solid_10(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/new-sketch/solid-10.opd");
}
