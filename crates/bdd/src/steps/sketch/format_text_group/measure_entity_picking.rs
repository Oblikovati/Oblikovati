// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `measure-entity-picking` (#4306).

use super::super::{
    measure_tool,
    pick::{self, Target},
};
use super::ops;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("`fixtures/cad/viewport/planar-kit.opd` is open with Sketch1 being edited")]
fn planar_kit_sketch1_open(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/viewport/planar-kit.opd");
}

#[given("Measure is open and the arc midpoint is selectable")]
fn measure_open_arc_midpoint(world: &mut BddWorld) {
    measure_tool::open(world);
}

#[when("the user selects the arc midpoint")]
fn select_midpoint(world: &mut BddWorld) {
    pick::click(world, Target::Arc);
}

#[then("the selection is identified as a Middle Point")]
fn midpoint_identified(world: &mut BddWorld) {
    measure_tool::reports(world, &["Selection 1: Middle Point"]);
}

#[when("the user clears the selection and selects the arc near its start")]
fn clear_and_select_curve(world: &mut BddWorld) {
    measure_tool::clear(world);
    pick::click(world, Target::ArcNearStart);
}

#[then("the selection is identified as a Curve")]
fn curve_identified(world: &mut BddWorld) {
    measure_tool::reports(world, &["Selection 1: Curve"]);
}

#[given("Measure is open and the isolated measured line is visible")]
fn measure_open_isolated_line(world: &mut BddWorld) {
    measure_tool::open(world);
}

#[when("the user selects the line in the viewport")]
fn select_isolated_line(world: &mut BddWorld) {
    pick::click(world, Target::Line);
}

#[then("Measure reports Selection 1 as Curve")]
fn measure_reports_curve(world: &mut BddWorld) {
    measure_tool::reports(world, &["Selection 1: Curve"]);
}

#[then("Measure reports the line length as 13.854 millimeters")]
fn measure_reports_line_length(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 13.854 mm"]);
}
