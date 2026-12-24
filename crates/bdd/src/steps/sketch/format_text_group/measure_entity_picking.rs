// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `measure-entity-picking` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("`fixtures/cad/viewport/planar-kit.opd` is open with Sketch1 being edited")]
fn planar_kit_sketch1_open(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/viewport/planar-kit.opd");
}

#[given("Measure is open and the arc midpoint is selectable")]
fn measure_open_arc_midpoint(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user selects the arc midpoint")]
fn select_midpoint(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("the selection is identified as a Middle Point")]
fn midpoint_identified(_world: &mut BddWorld) {
    expect::not_implemented("the selection is identified as a Middle Point");
}

#[when("the user clears the selection and selects the arc near its start")]
fn clear_and_select_curve(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("the selection is identified as a Curve")]
fn curve_identified(_world: &mut BddWorld) {
    expect::not_implemented("the selection is identified as a Curve");
}

#[given("Measure is open and the isolated measured line is visible")]
fn measure_open_isolated_line(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user selects the line in the viewport")]
fn select_isolated_line(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("Measure reports Selection 1 as Curve")]
fn measure_reports_curve(_world: &mut BddWorld) {
    expect::not_implemented("Measure reports Selection 1 as Curve");
}

#[then("Measure reports the line length as 13.854 millimeters")]
fn measure_reports_line_length(_world: &mut BddWorld) {
    expect::not_implemented("Measure reports the line length as 13.854 millimeters");
}
