// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch rotate (helpers) (#4306).

use super::ops;
use crate::world::BddWorld;
use cucumber::given;

#[given(
    regex = r"^a writable copy of `(fixtures/cad/(?:rotate|stretch|rectangle-two-point)/[^`]+\.opd)` is open with Sketch1 being edited$"
)]
fn open_rotate_fixture_step(world: &mut BddWorld, relative: String) {
    ops::open_fixture_on_sketch(world, &relative, "Sketch1");
}
