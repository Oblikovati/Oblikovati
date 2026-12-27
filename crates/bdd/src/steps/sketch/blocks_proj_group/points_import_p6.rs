// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `points-import` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{then, when};

#[when("the user select Create spline, accept Options and open the workbook")]
fn select_create_spline_accept_and_open(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("a blue curved result appears near the imported L")]
fn blue_curved_result_appears(_world: &mut BddWorld) {
    expect::not_implemented("a blue curved result appears near the imported L");
}

#[then("status displays 255 dimensions needed")]
fn status_displays_255(world: &mut BddWorld) {
    expect::dimensions_needed(world, 255);
}

#[then("that curved result disappears and status returns to 249")]
fn curved_result_disappears_249(_world: &mut BddWorld) {
    expect::not_implemented("that curved result disappears and status returns to 249");
}

#[then("the curved result returns and status displays 255")]
fn curved_result_returns_255(_world: &mut BddWorld) {
    expect::not_implemented("the curved result returns and status displays 255");
}
