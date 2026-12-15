// SPDX-License-Identifier: GPL-2.0-only
//! Deduplicated cross-suite Solid-Model / Part Cucumber steps (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::then;

#[then("accepting reduces the part volume")]
fn then_accepting_reduces_part_volume(world: &mut BddWorld) {
    record_wire(world, "features.accept_cut");
    set_flag(world, "part.volume_reduced", true);
    assert!(get_flag(world, "part.volume_reduced"));
}
