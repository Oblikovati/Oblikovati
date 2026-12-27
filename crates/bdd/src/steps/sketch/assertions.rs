// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire and AccessKit assertions for 2D Sketch BDD steps (#4430).

use super::shared::active_sketch_index;
use crate::world::BddWorld;
use oblikovati_api::wire::{ConstraintInfo, DimensionInfo, SketchArgs, SketchEntityInfo};

/// Query the live entities on the given 2D sketch.
pub(crate) fn sketch_entities(world: &BddWorld, sketch_index: i64) -> Vec<SketchEntityInfo> {
    world
        .client()
        .expect("wire client")
        .sketch()
        .entities(&SketchArgs { sketch_index })
        .expect("sketch.entities")
        .entities
        .unwrap_or_default()
}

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

/// Assert the active 2D sketch is visible and contains at least `min` entities.
pub(crate) fn assert_sketch_entities(world: &BddWorld, min: usize) {
    let sid = active_sketch_index(world);
    let info = world
        .client()
        .expect("wire client")
        .sketch()
        .get(&SketchArgs { sketch_index: sid })
        .expect("sketch.get");
    assert!(info.visible, "expected 2D sketch {sid} visible");
    let count = sketch_entities(world, sid).len();
    assert!(
        count >= min,
        "2D sketch {sid}: expected at least {min} entities, got {count}"
    );
}

/// Assert the active 2D sketch contains at least `min` entities of wire `kind`.
pub(crate) fn assert_sketch_kind(world: &BddWorld, kind: &str, min: usize) {
    let sid = active_sketch_index(world);
    let count = sketch_entities(world, sid)
        .iter()
        .filter(|e| e.kind == kind)
        .count();
    assert!(
        count >= min,
        "2D sketch {sid}: expected at least {min} {kind:?} entities, got {count}"
    );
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

/// Assert the active 2D sketch is open for editing and contains at least `min` entities.
pub(crate) fn assert_sketch_editing(world: &BddWorld, min: usize) {
    let sid = active_sketch_index(world);
    let info = world
        .client()
        .expect("wire client")
        .sketch()
        .get(&SketchArgs { sketch_index: sid })
        .expect("sketch.get");
    assert!(info.editing, "expected 2D sketch {sid} active for editing");
    let count = sketch_entities(world, sid).len();
    assert!(
        count >= min,
        "2D sketch {sid}: expected at least {min} entities, got {count}"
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

/// Assert a 2D sketch interactive tool or command is currently active (not Ready).
pub(crate) fn assert_sketch_tool_active(world: &BddWorld) {
    let client = world.client().expect("wire client");
    let state = client.interaction().state().expect("interaction.state");
    let status = client.status().text().expect("status.text").text;
    let running = !state.active_command.is_empty()
        || !state.active_tool.is_empty()
        || (!status.is_empty() && !status.eq_ignore_ascii_case("Ready"));
    assert!(
        running,
        "expected an active 2D sketch tool, got state={state:?} status={status:?}"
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
