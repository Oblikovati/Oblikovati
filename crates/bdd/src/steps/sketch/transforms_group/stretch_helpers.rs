// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (helpers) (#4306).

use crate::{
    steps::sketch::helpers::{record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::given;

#[given(
    regex = r"^a writable copy of `(fixtures/cad/stretch/[^`]+\.opd)` (?:is open|has been opened) with Sketch1 being edited in RIGHT view$"
)]
fn open_stretch_fixture_right_view(world: &mut BddWorld, relative: String) {
    record_wire(
        world,
        "sketch.tf.stretch_helpers.open_stretch_fixture_right_view",
    );
    set_kv(world, "tf.stretch_helpers.fixture", relative);
    set_flag(
        world,
        "tf.stretch_helpers.open_stretch_fixture_right_view",
        true,
    );
}

#[given(
    regex = r"^a writable copy of `(fixtures/cad/auto-dimension/free-line\.opd)` is open with Sketch1 being edited$"
)]
fn open_free_line_fixture(world: &mut BddWorld, relative: String) {
    record_wire(world, "sketch.tf.stretch_helpers.open_free_line_fixture");
    set_kv(world, "tf.stretch_helpers.fixture", relative);
    set_flag(world, "tf.stretch_helpers.open_free_line_fixture", true);
}
