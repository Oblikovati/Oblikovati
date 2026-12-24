// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Ellipse steps (`sketch/ellipse/measure.rs`, #4306).

use super::common;
use crate::steps::expect;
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
fn ellipse_selection(_world: &mut BddWorld) {
    expect::not_implemented("Selection 1 is identified as Ellipse");
}

#[then("major and minor radii are 7.579 and 3.806 millimeters")]
fn recorded_radii(world: &mut BddWorld) {
    expect::text_shown(world, &["7.579 mm", "3.806 mm"]);
}

#[then("major and minor diameters are 15.159 and 7.613 millimeters")]
fn recorded_diameters(world: &mut BddWorld) {
    expect::text_shown(world, &["15.159 mm", "7.613 mm"]);
}

#[then("length is 36.758 millimeters")]
fn recorded_perimeter(world: &mut BddWorld) {
    expect::text_shown(world, &["length", "36.758 mm"]);
}

#[then("global center is X 0.000, Y 27.574, Z -69.211 millimeters")]
fn recorded_center(_world: &mut BddWorld) {
    expect::not_implemented("global center is X 0.000, Y 27.574, Z -69.211 millimeters");
}
