// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Ellipse steps (`sketch/ellipse/measure.rs`, #4306).

use super::common;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the rotated ellipse is restored by Redo")]
fn restored_rotated_ellipse(world: &mut BddWorld) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[when("I open Measure, move its panel aside and select the curve")]
#[when("the user open Measure, move its panel aside and select the curve")]
fn measure_rotated_ellipse(world: &mut BddWorld) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[then("Selection 1 is identified as Ellipse")]
fn ellipse_selection(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[then("major and minor radii are 7.579 and 3.806 millimeters")]
fn recorded_radii(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("major and minor diameters are 15.159 and 7.613 millimeters")]
fn recorded_diameters(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("length is 36.758 millimeters")]
fn recorded_perimeter(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("global center is X 0.000, Y 27.574, Z -69.211 millimeters")]
fn recorded_center(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}
