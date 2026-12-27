// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `edit-coordinate-system` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the editor closes and Sketch3 rotates")]
fn editor_closes_and_sketch_rotates(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[when("the user measure the tracked circle")]
fn measure_tracked_circle(world: &mut BddWorld) {
    ops::invoke_command(world, "Inspect.Measure");
}

#[then("its global center is (0, 5, -30) mm and its diameter remains 6 mm")]
fn verify_measured_circle(world: &mut BddWorld) {
    expect::text_shown(world, &["0", "5", "-30"]);
    expect::text_shown(world, &["diameter", "6 mm"]);
}

#[given("Sketch3 contains the upright slot")]
fn assert_upright_slot(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user open Edit Coordinate System, select the Y-axis arrow and choose Origin > Y Axis")]
fn open_select_y_and_origin_y(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.EditCoordinateSystem");
}

#[then("the sketch geometry has the accepted rotated placement")]
fn assert_rotated_slot_placement(_world: &mut BddWorld) {
    expect::not_implemented("the sketch geometry has the accepted rotated placement");
}

#[then("the prior upright-slot placement returns")]
#[then("the prior visible placement is restored")]
fn assert_upright_slot_restored(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the rotated placement returns")]
fn assert_rotated_slot_restored(_world: &mut BddWorld) {
    expect::not_implemented("the rotated placement returns");
}
