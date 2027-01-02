// SPDX-License-Identifier: GPL-2.0-only
//! Immediate Update of the Parameters window, and the update of a model that waits (#4430).

use super::model::open_parameters;
use crate::steps::shell::live_controls;
use crate::world::BddWorld;
use cucumber::{then, when};

const SWITCH: &str = "Immediate Update";
const WAITS: &str = "The model needs an update";

/// Set the switch in the window, and close the window again.
///
/// # Example
/// `turn_immediate_update(world, false)`
pub(in crate::steps::shell) fn turn_immediate_update(world: &mut BddWorld, is_on: bool) {
    open_parameters(world);
    set_switch(world, is_on);
    live_controls::click(world, "button", "Done");
    live_controls::await_absent(world, "text", "Keyword");
}

fn set_switch(world: &mut BddWorld, is_on: bool) {
    let switch = live_controls::await_control(world, "check box", SWITCH);
    if switch.checked != is_on {
        live_controls::click_node(world, &switch);
    }
    live_controls::eventually("mark of the switch", || {
        let shown = live_controls::control(world, "check box", SWITCH)?;
        let message = || format!("expected checked = {is_on}, got {shown:?}");
        (shown.checked == is_on).then_some(()).ok_or_else(message)
    });
}

#[when(expr = "the user removes the mark of Immediate Update")]
fn defer(world: &mut BddWorld) {
    set_switch(world, false);
}

#[when(expr = "the user sets the mark of Immediate Update")]
fn follow(world: &mut BddWorld) {
    set_switch(world, true);
}

#[when("the user updates the model")]
fn update(world: &mut BddWorld) {
    live_controls::click(world, "button", "Update");
}

#[then("the Parameters window says that the model needs an update")]
fn waits(world: &mut BddWorld) {
    let _ = live_controls::await_control(world, "label", WAITS);
}

#[then("the Parameters window does not say that the model needs an update")]
fn waits_no_more(world: &mut BddWorld) {
    live_controls::await_absent(world, "label", WAITS);
}
