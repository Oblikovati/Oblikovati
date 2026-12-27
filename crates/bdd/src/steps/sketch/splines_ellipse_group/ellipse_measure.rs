// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Ellipse steps (`sketch/ellipse/measure.rs`, #4306).

use super::super::measure_tool;
use super::common;
use super::ellipse_draw;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the rotated ellipse is restored by Redo")]
fn restored_rotated_ellipse(world: &mut BddWorld) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[when("I open Measure, move its panel aside and select the curve")]
#[when("the user open Measure, move its panel aside and select the curve")]
fn measure_rotated_ellipse(world: &mut BddWorld) {
    ellipse_draw::measure(world, ellipse_draw::ROTATED);
}

#[then("Selection 1 is identified as Ellipse")]
fn ellipse_selection(world: &mut BddWorld) {
    measure_tool::reports(world, &["Selection 1: Ellipse"]);
}

#[then("major and minor radii are 7.579 and 3.806 millimeters")]
fn recorded_radii(world: &mut BddWorld) {
    measure_tool::reports(world, &["Major Radius 7.579 mm", "Minor Radius 3.806 mm"]);
}

#[then("major and minor diameters are 15.159 and 7.613 millimeters")]
fn recorded_diameters(world: &mut BddWorld) {
    measure_tool::reports(
        world,
        &["Major Diameter 15.159 mm", "Minor Diameter 7.613 mm"],
    );
}

#[then("length is 36.758 millimeters")]
fn recorded_perimeter(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 36.758 mm"]);
}

#[then("global center is X 0.000, Y 27.574, Z -69.211 millimeters")]
fn recorded_center(world: &mut BddWorld) {
    measure_tool::reports(world, &["Center Point (0.000, 27.574, -69.211) mm"]);
}
