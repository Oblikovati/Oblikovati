// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (core_steps part b) (#4306).

use super::stretch_tool;
use crate::world::BddWorld;
use cucumber::when;

#[when(
    "the user clicks empty canvas above and right of that endpoint, then clicks the opposite empty-canvas corner"
)]
fn click_empty_corners(world: &mut BddWorld) {
    stretch_tool::click_corners_around_end(world);
}
