// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire and AccessKit assertions for 2D Sketch BDD steps (#4430).

use crate::steps::sketch::shared::active_sketch_index;
use crate::world::BddWorld;
use oblikovati_api::wire::{SketchArgs, SketchEntityInfo};

/// Query the live entities on the given 2D sketch.
pub fn sketch_entities(world: &BddWorld, sketch_index: i64) -> Vec<SketchEntityInfo> {
    world
        .client()
        .expect("wire client")
        .sketch()
        .entities(&SketchArgs { sketch_index })
        .expect("sketch.entities")
        .entities
        .unwrap_or_default()
}

/// Assert the active 2D sketch is visible and contains at least `min` entities.
pub fn assert_sketch_entities(world: &BddWorld, min: usize) {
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
pub fn assert_sketch_kind(world: &BddWorld, kind: &str, min: usize) {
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

/// Assert a 2D sketch interactive tool or command is currently active (not Ready).
pub fn assert_sketch_tool_active(world: &BddWorld) {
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
