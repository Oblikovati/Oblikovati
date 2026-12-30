// SPDX-License-Identifier: GPL-2.0-only
//! The windows that open from the menu of a parameter.

use super::{choose, write_field};
use crate::steps::shell::{live_controls, shared};
use crate::world::BddWorld;
use cucumber::when;

fn await_window(world: &BddWorld, title: &str) {
    let _ = live_controls::await_control(world, "button", "OK");
    crate::steps::expect::panel_open(world, &[title], true);
}

fn accept(world: &mut BddWorld) {
    live_controls::click(world, "button", "OK");
    live_controls::await_absent(world, "button", "OK");
}

#[when(expr = "the user makes a list of the values {string}")]
fn write_values(world: &mut BddWorld, values: String) {
    await_window(world, "Value List Editor");
    let field = live_controls::await_control(world, "text", "Values");
    live_controls::click_node(world, &field);
    super::write_focused(world, &values);
    accept(world);
}

#[when(expr = "the user sets a {string} tolerance of {string} with the {string} size")]
fn write_tolerance(world: &mut BddWorld, kind: String, upper: String, size: String) {
    await_window(world, "Tolerance");
    choose(world, "Type", &kind);
    let field = live_controls::await_control(world, "text", "Upper");
    live_controls::click_node(world, &field);
    super::write_focused(world, &upper);
    shared::tap_key(world, "Tab");
    choose(world, "Evaluated Size", &size);
    accept(world);
}

#[when(expr = "the user sets the property format {string} with the units {string}")]
fn write_format(world: &mut BddWorld, precision: String, units: String) {
    await_window(world, "Custom Property Format");
    choose(world, "Format", &precision);
    write_field(world, "Units", &units);
    accept(world);
}
