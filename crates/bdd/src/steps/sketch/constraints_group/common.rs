// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire RPC and OS input helpers for 2D Sketch constraint & DOF steps.

use crate::{steps::shell::open_pinned_in_live_window, world::BddWorld};
use oblikovati_api::{
    types::SketchInferenceScope,
    wire::{
        AddConstraintArgs, AddSketchEntityArgs, AllConstraintGlyphsVisibilityArgs,
        ConstraintGlyphsVisibilityArgs, CreateSketchArgs, InferenceOptionsView, SketchArgs,
        SketchInferenceScopeView,
    },
};

pub(super) fn ensure_active_sketch(world: &mut BddWorld) -> i64 {
    if world.process.is_none() {
        world.launch_app(&[]).expect("launch live oblikovati");
    }
    let sid = resolve_or_create_sketch(world);
    world
        .client()
        .expect("wire client")
        .sketch()
        .edit(&SketchArgs { sketch_index: sid })
        .expect("sketch.edit");
    world.sketch.active_sketch_index = Some(sid);
    sid
}

fn resolve_or_create_sketch(world: &BddWorld) -> i64 {
    let client = world.client().expect("wire client");
    let listed = client.sketch().list().expect("sketch.list");
    if listed.sketches.as_ref().is_some_and(|s| !s.is_empty()) {
        return world.sketch.active_sketch_index.unwrap_or(0);
    }
    client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("sketch.create(xy)")
        .sketch_index
}

pub(super) fn open_sketch_fixture(world: &mut BddWorld, relative: &str) -> i64 {
    open_pinned_in_live_window(world, relative);
    let sid = ensure_active_sketch(world);
    let entities = world
        .client()
        .expect("wire client")
        .sketch()
        .entities(&SketchArgs { sketch_index: sid })
        .expect("sketch.entities");
    world.sketch.entity_count = entities.entities.as_ref().map_or(0, Vec::len);
    sid
}

pub(super) fn seed_line(world: &mut BddWorld, p0: [f64; 2], p1: [f64; 2]) -> u64 {
    let sid = ensure_active_sketch(world);
    let reply = world
        .client()
        .expect("wire client")
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sid,
            kind: "line".into(),
            points: Some(vec![Some(vec![p0[0], p0[1]]), Some(vec![p1[0], p1[1]])]),
            ..Default::default()
        })
        .expect("sketch.addEntity(line)");
    world.sketch.entity_count += 1;
    reply.entity_id
}

pub(super) fn apply_constraint(world: &mut BddWorld, kind: &str, arity: usize) {
    let sid = ensure_active_sketch(world);
    let picked = collect_or_seed_entity_ids(world, sid, arity);
    world
        .client()
        .expect("wire client")
        .constrain()
        .add(&AddConstraintArgs {
            sketch_index: sid,
            kind: kind.into(),
            entities: Some(picked),
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("constrain.add({kind}) failed: {e}"));
}

fn collect_or_seed_entity_ids(world: &mut BddWorld, sid: i64, arity: usize) -> Vec<u64> {
    let existing = world
        .client()
        .expect("wire client")
        .sketch()
        .entities(&SketchArgs { sketch_index: sid })
        .expect("sketch.entities");
    let mut ids: Vec<u64> = existing
        .entities
        .unwrap_or_default()
        .into_iter()
        .map(|e| e.id)
        .collect();
    while ids.len() < arity {
        let offset = ids.len() as f64 * 5.0;
        ids.push(seed_line(world, [offset, 0.0], [offset + 4.0, 2.0]));
    }
    ids[ids.len() - arity..].to_vec()
}

pub(super) fn set_all_glyphs(world: &mut BddWorld, visible: bool) {
    let sid = ensure_active_sketch(world);
    world
        .client()
        .expect("wire client")
        .constrain()
        .set_all_glyphs_visible(&AllConstraintGlyphsVisibilityArgs {
            sketch_index: sid,
            visible,
        })
        .expect("constrain.setAllGlyphsVisible");
}

pub(super) fn set_inference_options(world: &mut BddWorld, infer: bool, constrain: bool) {
    ensure_active_sketch(world);
    world
        .client()
        .expect("wire client")
        .sketch()
        .set_inference_options(&InferenceOptionsView {
            infer_enabled: infer,
            constrain_enabled: constrain,
            priority: String::new(),
        })
        .expect("sketch.setInferenceOptions");
}

pub(super) fn set_inference_scope(world: &mut BddWorld, scope: SketchInferenceScope) {
    let sid = ensure_active_sketch(world);
    world
        .client()
        .expect("wire client")
        .sketch()
        .set_inference_scope(&SketchInferenceScopeView {
            sketch_index: sid,
            scope,
            entities: Some(Vec::new()),
        })
        .expect("sketch.setInferenceScope");
}

pub(super) fn undo_step(world: &mut BddWorld) {
    world
        .client()
        .expect("wire client")
        .transactions()
        .undo()
        .expect("transactions.undo");
}

pub(super) fn redo_step(world: &mut BddWorld) {
    world
        .client()
        .expect("wire client")
        .transactions()
        .redo()
        .expect("transactions.redo");
}

pub(super) fn tap_key_step(world: &mut BddWorld, key: &str) {
    world
        .tap_key(key)
        .unwrap_or_else(|e| panic!("tap_key({key}) failed: {e}"));
}

pub(super) fn verify_constraints_min(world: &BddWorld, min_count: usize) {
    let sid = world.sketch.active_sketch_index.unwrap_or(0);
    let reply = world
        .client()
        .expect("wire client")
        .sketch()
        .constraints(&SketchArgs { sketch_index: sid })
        .expect("sketch.constraints");
    let count = reply.constraints.as_ref().map_or(0, Vec::len);
    assert!(
        count >= min_count,
        "expected >= {min_count} sketch constraints, got {count}"
    );
}

pub(super) fn verify_glyphs_visible(world: &BddWorld, expected: bool) {
    let sid = world.sketch.active_sketch_index.unwrap_or(0);
    let vis = world
        .client()
        .expect("wire client")
        .constrain()
        .glyph_visibility(&ConstraintGlyphsVisibilityArgs { sketch_index: sid })
        .expect("constrain.glyphVisibility");
    assert_eq!(
        vis.shown, expected,
        "expected constraint glyph visibility {expected}, got {}",
        vis.shown
    );
}

pub(super) fn verify_dof_queried(world: &BddWorld, expected: Option<i64>) {
    let sid = world.sketch.active_sketch_index.unwrap_or(0);
    let status = world
        .client()
        .expect("wire client")
        .sketch()
        .constraint_status(&SketchArgs { sketch_index: sid })
        .expect("sketch.constraintStatus");
    if let Some(exp) = expected {
        assert_eq!(status.dof, exp, "expected DOF {exp}, got {}", status.dof);
    }
    assert!(status.dof >= 0, "expected non-negative DOF");
}

pub(super) fn verify_inference_options_queried(world: &BddWorld, expected_infer: Option<bool>) {
    let client = world.client().expect("wire client");
    let opts = client
        .sketch()
        .inference_options()
        .expect("sketch.inferenceOptions");
    if let Some(exp) = expected_infer {
        assert_eq!(opts.infer_enabled, exp, "expected infer_enabled == {exp}");
    }
    let sid = world.sketch.active_sketch_index.unwrap_or(0);
    let info = client
        .sketch()
        .get(&SketchArgs { sketch_index: sid })
        .expect("sketch.get");
    assert_eq!(info.index, sid, "expected active sketch index {sid}");
}

pub(super) fn verify_sketch_status_ready(world: &BddWorld) {
    let sid = world.sketch.active_sketch_index.unwrap_or(0);
    let client = world.client().expect("wire client");
    let info = client
        .sketch()
        .get(&SketchArgs { sketch_index: sid })
        .expect("sketch.get");
    assert_eq!(info.index, sid, "expected active sketch index {sid}");
    let status = client.status().text().expect("status.text");
    assert!(!status.text.is_empty(), "expected non-empty status text");
}

pub(super) fn verify_undo_state(world: &BddWorld) {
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
