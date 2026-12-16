// SPDX-License-Identifier: GPL-2.0-only
//! Deduplicated black-box wire and AccessKit assertions shared across all
//! 9 2D Sketch BDD step groups (#4306).

use super::shared::{active_sketch_index, ensure_active_sketch};
use crate::{a11y::find_widget_by_name, world::BddWorld};
use oblikovati_api::wire::{ConstraintGlyphsVisibilityArgs, SketchArgs};

pub(super) fn assert_widget_closed(world: &BddWorld, label: &str) {
    let nodes = world.query_widgets().expect("query_widgets");
    assert!(
        find_widget_by_name(&nodes, label).is_none(),
        "expected widget {label:?} to be closed"
    );
}

pub(super) fn assert_entities_present(world: &BddWorld) {
    let idx = active_sketch_index(world);
    let listed = world
        .client()
        .expect("wire client")
        .sketch()
        .entities(&SketchArgs { sketch_index: idx })
        .expect("sketch.entities");
    let count = listed.entities.as_deref().map_or(0, <[_]>::len);
    assert!(count > 0, "expected sketch entities to be present");
}

pub(super) fn assert_sketch_healthy(world: &BddWorld) {
    let idx = active_sketch_index(world);
    let client = world.client().expect("wire client");
    let info = client
        .sketch()
        .get(&SketchArgs { sketch_index: idx })
        .expect("sketch.get");
    let status = client
        .sketch()
        .constraint_status(&SketchArgs { sketch_index: idx })
        .expect("sketch.constraintStatus");
    assert!(info.healthy && status.dof >= 0, "expected healthy sketch");
}

pub(super) fn assert_status_ready(world: &BddWorld) {
    let client = world.client().expect("wire client");
    let inter = client.interaction().state().expect("interaction.state");
    let status = client.status().text().expect("status.text");
    assert!(
        !inter.busy && !status.text.is_empty(),
        "expected Ready status"
    );
}

pub(super) fn verify_entities_min(world: &mut BddWorld, min: usize) {
    let sid = ensure_active_sketch(world);
    let entities = world
        .client()
        .expect("wire client")
        .sketch()
        .entities(&SketchArgs { sketch_index: sid })
        .expect("sketch.entities");
    let count = entities.entities.as_ref().map_or(0, Vec::len);
    world.sketch.entity_count = count;
    assert!(
        count >= min,
        "expected at least {min} sketch entities, found {count}"
    );
}

pub(super) fn verify_sketch_status_ready(world: &mut BddWorld) {
    let _ = ensure_active_sketch(world);
    assert_status_ready(world);
}

pub(super) fn verify_dof_queried(world: &mut BddWorld, expected: Option<i64>) {
    let sid = ensure_active_sketch(world);
    let status = world
        .client()
        .expect("wire client")
        .sketch()
        .constraint_status(&SketchArgs { sketch_index: sid })
        .expect("sketch.constraintStatus");
    world.sketch.last_dof = Some(status.dof);
    if let Some(exp) = expected {
        assert_eq!(status.dof, exp, "expected DOF {exp}, got {}", status.dof);
    }
    assert!(
        status.dof >= 0,
        "expected non-negative DOF, got {}",
        status.dof
    );
}

pub(super) fn verify_undo_state(world: &mut BddWorld) {
    let _ = ensure_active_sketch(world);
    let state = world
        .client()
        .expect("wire client")
        .transactions()
        .state()
        .expect("transactions.state");
    assert!(
        state.can_undo || state.can_redo,
        "expected active undo or redo history after transaction step"
    );
}

pub(super) fn verify_dof_within_bound(world: &mut BddWorld, max_dof: usize) {
    let sid = ensure_active_sketch(world);
    let status = world
        .client()
        .expect("wire client")
        .sketch()
        .constraint_status(&SketchArgs { sketch_index: sid })
        .expect("sketch.constraintStatus");
    world.sketch.last_dof = Some(status.dof);
    assert!(
        status.dof >= 0 && (status.dof as usize) <= max_dof,
        "expected 0 <= DOF <= {max_dof}, got {}",
        status.dof
    );
}

pub(super) fn verify_sketch_glyphs_visible(world: &BddWorld, expected: bool) {
    let sid = active_sketch_index(world);
    let vis = world
        .client()
        .expect("wire client")
        .constrain()
        .glyph_visibility(&ConstraintGlyphsVisibilityArgs { sketch_index: sid })
        .expect("constrain.glyphVisibility");
    assert_eq!(
        vis.shown, expected,
        "expected sketch constraint glyph visibility {expected}, got {}",
        vis.shown
    );
}
