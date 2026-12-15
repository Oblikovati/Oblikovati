// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch rotate (helpers) (#4306).

use crate::{
    steps::sketch::helpers::{record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::given;

#[given(
    regex = r"^a writable copy of `(fixtures/cad/(?:rotate|stretch|rectangle-two-point)/[^`]+\.opd)` is open with Sketch1 being edited$"
)]
fn open_rotate_fixture_step(world: &mut BddWorld, relative: String) {
    record_wire(world, "sketch.tf.rotate_helpers.open_rotate_fixture_step");
    set_kv(world, "tf.rotate_helpers.fixture", relative);
    set_flag(world, "tf.rotate_helpers.open_rotate_fixture_step", true);
}
