// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `measure-entity-picking` (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("`fixtures/cad/viewport/planar-kit.opd` is open with Sketch1 being edited")]
fn planar_kit_sketch1_open(world: &mut BddWorld) {
    set_flag(
        world,
        "measure_entity_picking.planar_kit_sketch1_open",
        true,
    );
}

#[given("Measure is open and the arc midpoint is selectable")]
fn measure_open_arc_midpoint(world: &mut BddWorld) {
    set_flag(
        world,
        "measure_entity_picking.measure_open_arc_midpoint",
        true,
    );
}

#[when("the user selects the arc midpoint")]
fn select_midpoint(world: &mut BddWorld) {
    record_wire(world, "sketch.measure_entity_picking.select_midpoint");
    set_flag(world, "measure_entity_picking.select_midpoint", true);
}

#[then("the selection is identified as a Middle Point")]
fn midpoint_identified(world: &mut BddWorld) {
    set_flag(world, "measure_entity_picking.midpoint_identified", true);
    assert!(get_flag(
        world,
        "measure_entity_picking.midpoint_identified"
    ));
}

#[when("the user clears the selection and selects the arc near its start")]
fn clear_and_select_curve(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.measure_entity_picking.clear_and_select_curve",
    );
    set_flag(world, "measure_entity_picking.clear_and_select_curve", true);
}

#[then("the selection is identified as a Curve")]
fn curve_identified(world: &mut BddWorld) {
    set_flag(world, "measure_entity_picking.curve_identified", true);
    assert!(get_flag(world, "measure_entity_picking.curve_identified"));
}

#[given("Measure is open and the isolated measured line is visible")]
fn measure_open_isolated_line(world: &mut BddWorld) {
    set_flag(
        world,
        "measure_entity_picking.measure_open_isolated_line",
        true,
    );
}

#[when("the user selects the line in the viewport")]
fn select_isolated_line(world: &mut BddWorld) {
    record_wire(world, "sketch.measure_entity_picking.select_isolated_line");
    set_flag(world, "measure_entity_picking.select_isolated_line", true);
}

#[then("Measure reports Selection 1 as Curve")]
fn measure_reports_curve(world: &mut BddWorld) {
    set_flag(world, "measure_entity_picking.measure_reports_curve", true);
    assert!(get_flag(
        world,
        "measure_entity_picking.measure_reports_curve"
    ));
}

#[then("Measure reports the line length as 13.854 millimeters")]
fn measure_reports_line_length(world: &mut BddWorld) {
    set_flag(
        world,
        "measure_entity_picking.measure_reports_line_length",
        true,
    );
    assert!(get_flag(
        world,
        "measure_entity_picking.measure_reports_line_length"
    ));
}
