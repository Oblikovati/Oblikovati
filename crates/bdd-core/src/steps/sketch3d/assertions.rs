// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire and AccessKit assertions for 3D Sketch BDD steps (#4431).

use crate::steps::sketch3d::shared_live::{active_sketch3d_index, sketch3d_entities};
use crate::world::BddWorld;

/// Assert the active 3D sketch contains at least `min` entities of wire `kind`.
pub fn assert_sketch3d_kind(world: &BddWorld, kind: &str, min: usize) {
    let sid = active_sketch3d_index(world);
    let count = sketch3d_entities(world, sid)
        .iter()
        .filter(|e| e.kind == kind)
        .count();
    assert!(
        count >= min,
        "3D sketch {sid}: expected at least {min} {kind:?} entities, got {count}"
    );
}
