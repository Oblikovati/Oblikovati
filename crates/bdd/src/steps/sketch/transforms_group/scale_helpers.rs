// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch scale (helpers) (#4306).

use crate::{
    steps::sketch::helpers::{record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::given;

#[given(
    regex = r"^a writable copy of `(fixtures/cad/(?:scale|dimension-expression)/[^`]+\.opd)` is open with (?:Sketch1|its sketch) being edited(?: in RIGHT view)?$"
)]
fn open_scale_fixture_step(world: &mut BddWorld, relative: String) {
    record_wire(world, "sketch.tf.scale_helpers.open_scale_fixture_step");
    set_kv(world, "tf.scale_helpers.fixture", relative);
    set_flag(world, "tf.scale_helpers.open_scale_fixture_step", true);
}

#[given(
    regex = r#"^the native part "(fixtures/cad/scale/[^"]+\.opd)" is open with its sketch being edited$"#
)]
fn open_native_scale_part_step(world: &mut BddWorld, relative: String) {
    record_wire(world, "sketch.tf.scale_helpers.open_native_scale_part_step");
    set_kv(world, "tf.scale_helpers.fixture", relative);
    set_flag(world, "tf.scale_helpers.open_native_scale_part_step", true);
}
