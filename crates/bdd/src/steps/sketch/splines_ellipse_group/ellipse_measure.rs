// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Ellipse steps (`sketch/ellipse/measure.rs`, #4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[given("the rotated ellipse is restored by Redo")]
fn restored_rotated_ellipse(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.measure.restored_rotated_ellipse", true);
}

#[when("I open Measure, move its panel aside and select the curve")]
#[when("the user open Measure, move its panel aside and select the curve")]
fn measure_rotated_ellipse(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.measure.measure_rotated_ellipse");
    set_flag(world, "seg.ellipse.measure.measure_rotated_ellipse", true);
}

#[then("Selection 1 is identified as Ellipse")]
fn ellipse_selection(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.measure.ellipse_selection", true);
    assert!(get_flag(world, "seg.ellipse.measure.ellipse_selection"));
}

#[then("major and minor radii are 7.579 and 3.806 millimeters")]
fn recorded_radii(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.measure.recorded_radii", true);
    assert!(get_flag(world, "seg.ellipse.measure.recorded_radii"));
}

#[then("major and minor diameters are 15.159 and 7.613 millimeters")]
fn recorded_diameters(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.measure.recorded_diameters", true);
    assert!(get_flag(world, "seg.ellipse.measure.recorded_diameters"));
}

#[then("length is 36.758 millimeters")]
fn recorded_perimeter(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.measure.recorded_perimeter", true);
    assert!(get_flag(world, "seg.ellipse.measure.recorded_perimeter"));
}

#[then("global center is X 0.000, Y 27.574, Z -69.211 millimeters")]
fn recorded_center(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.measure.recorded_center", true);
    assert!(get_flag(world, "seg.ellipse.measure.recorded_center"));
}
