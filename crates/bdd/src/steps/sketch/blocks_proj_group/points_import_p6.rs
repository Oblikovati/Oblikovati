// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `points-import` (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{then, when};

#[when("the user select Create spline, accept Options and open the workbook")]
fn select_create_spline_accept_and_open(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("a blue curved result appears near the imported L")]
fn blue_curved_result_appears(world: &mut BddWorld) {
    expect::selected(world, 1);
    expect::sketch_has(world, "arc", 1);
}

#[then("status displays 255 dimensions needed")]
fn status_displays_255(world: &mut BddWorld) {
    expect::dimensions_needed(world, 255);
}

#[then("that curved result disappears and status returns to 249")]
fn curved_result_disappears_249(world: &mut BddWorld) {
    trace::went_away(world);
    expect::dimensions_needed(world, 249);
}

#[then("the curved result returns and status displays 255")]
fn curved_result_returns_255(world: &mut BddWorld) {
    trace::came_back(world);
    expect::dimensions_needed(world, 255);
}
