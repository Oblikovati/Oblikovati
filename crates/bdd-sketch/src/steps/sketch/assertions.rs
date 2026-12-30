// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire and AccessKit assertions for 2D Sketch BDD steps (#4430).

use super::shared::active_sketch_index;
use crate::world::BddWorld;
use oblikovati_api::wire::{ConstraintInfo, DimensionInfo, SketchArgs};
pub(crate) use oblikovati_bdd_core::steps::sketch::assertions::{
    assert_sketch_kind, assert_sketch_tool_active, sketch_entities,
};

/// Query the live constraints on the given 2D sketch.
pub(crate) fn sketch_constraints(world: &BddWorld, sketch_index: i64) -> Vec<ConstraintInfo> {
    world
        .client()
        .expect("wire client")
        .sketch()
        .constraints(&SketchArgs { sketch_index })
        .expect("sketch.constraints")
        .constraints
        .unwrap_or_default()
}

/// Query the live dimensions on the given 2D sketch.
pub(crate) fn sketch_dimensions(world: &BddWorld, sketch_index: i64) -> Vec<DimensionInfo> {
    world
        .client()
        .expect("wire client")
        .sketch()
        .dimensions(&SketchArgs { sketch_index })
        .expect("sketch.dimensions")
        .dimensions
        .unwrap_or_default()
}

/// Assert the active 2D sketch contains at least `min` constraints.
pub(crate) fn assert_sketch_constraints(world: &BddWorld, min: usize) {
    let sid = active_sketch_index(world);
    let count = sketch_constraints(world, sid).len();
    assert!(
        count >= min,
        "2D sketch {sid}: expected at least {min} constraints, got {count}"
    );
}

/// Assert the active 2D sketch contains at least `min` constraints matching `kind`.
pub(crate) fn assert_sketch_constraint_kind(world: &BddWorld, kind: &str, min: usize) {
    let sid = active_sketch_index(world);
    let needle = kind.to_ascii_lowercase();
    let count = sketch_constraints(world, sid)
        .iter()
        .filter(|c| {
            let lower = c.kind.to_ascii_lowercase();
            lower.contains(&needle) || (needle == "fix" && lower.contains("ground"))
        })
        .count();
    assert!(
        count >= min,
        "2D sketch {sid}: expected at least {min} {kind:?} constraints, got {count}"
    );
}

/// Assert the active 2D sketch contains at least `min` dimensions.
pub(crate) fn assert_sketch_dimensions(world: &BddWorld, min: usize) {
    let sid = active_sketch_index(world);
    let count = sketch_dimensions(world, sid).len();
    assert!(
        count >= min,
        "2D sketch {sid}: expected at least {min} dimensions, got {count}"
    );
}

/// Assert at least `min` objects are currently selected.
pub(crate) fn assert_sketch_selected_min(world: &BddWorld, min: i64) {
    let client = world.client().expect("wire client");
    let count = client.model().selection().expect("model.selection").count;
    assert!(
        count >= min,
        "expected at least {min} selected objects, got {count}"
    );
}

/// Assert the document holds at least `min` sketch block definitions.
pub(crate) fn assert_sketch_blocks(world: &BddWorld, min: usize) {
    let count = world
        .client()
        .expect("wire client")
        .sketch()
        .block_definitions()
        .expect("sketch.blockDefinitions")
        .definitions
        .as_deref()
        .map_or(0, <[_]>::len);
    assert!(
        count >= min,
        "expected at least {min} sketch block definitions, got {count}"
    );
}

/// Assert the active sketch holds at least `min` sketch block instances.
pub(crate) fn assert_sketch_block_instances(world: &BddWorld, min: usize) {
    let sid = active_sketch_index(world);
    let count = world
        .client()
        .expect("wire client")
        .sketch()
        .block_instances(&SketchArgs { sketch_index: sid })
        .expect("sketch.blockInstances")
        .instances
        .as_deref()
        .map_or(0, <[_]>::len);
    assert!(
        count >= min,
        "2D sketch {sid}: expected at least {min} block instances, got {count}"
    );
}
