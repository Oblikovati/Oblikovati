// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (helpers) (#4306).

use super::ops;
use crate::world::BddWorld;
use cucumber::given;

#[given(
    regex = r"^a writable copy of `(fixtures/cad/stretch/[^`]+\.opd)` (?:is open|has been opened) with Sketch1 being edited in RIGHT view$"
)]
fn open_stretch_fixture_right_view(world: &mut BddWorld, relative: String) {
    ops::open_fixture_on_sketch(world, &relative, "Sketch1");
    ops::set_view_orientation(world, "RIGHT");
}

#[given(
    regex = r"^a writable copy of `(fixtures/cad/auto-dimension/free-line\.opd)` is open with Sketch1 being edited$"
)]
fn open_free_line_fixture(world: &mut BddWorld, relative: String) {
    ops::open_fixture_on_sketch(world, &relative, "Sketch1");
}
