// SPDX-License-Identifier: GPL-2.0-only
//! Make a parameter with the row below the tables.

use super::{choose, write_field};
use crate::steps::shell::live_controls;
use crate::world::BddWorld;
use cucumber::when;

const NAME: &str = "New parameter name";

fn add(world: &mut BddWorld, kind: &str, name: &str) {
    choose(world, "Kind", kind);
    write_field(world, NAME, name);
}

#[when(expr = "the user adds the numeric parameter {string} with the equation {string}")]
fn add_number(world: &mut BddWorld, name: String, equation: String) {
    add(world, "Numeric", &name);
    choose(world, "Unit Type", "From Value");
    write_field(world, "New parameter value", &equation);
    live_controls::click(world, "button", "Add");
}

#[when(expr = "the user adds the {string} parameter {string} with the equation {string}")]
fn add_quantity(world: &mut BddWorld, unit: String, name: String, equation: String) {
    add(world, "Numeric", &name);
    choose(world, "Unit Type", &unit);
    write_field(world, "New parameter value", &equation);
    live_controls::click(world, "button", "Add");
}

#[when(expr = "the user adds the text parameter {string} with the text {string}")]
fn add_text(world: &mut BddWorld, name: String, text: String) {
    add(world, "Text", &name);
    write_field(world, "New parameter value", &text);
    live_controls::click(world, "button", "Add");
}

#[when(expr = "the user adds the true or false parameter {string} with a mark")]
fn add_switch(world: &mut BddWorld, name: String) {
    add(world, "True/False", &name);
    live_controls::click(world, "check box", "value");
    live_controls::click(world, "button", "Add");
}
