// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire RPC and OS input helpers for 2D Sketch constraint & DOF steps.

use crate::world::BddWorld;
use oblikovati_api::{
    types::SketchInferenceScope,
    wire::{
        AddConstraintArgs, AllConstraintGlyphsVisibilityArgs, ConstraintGlyphsVisibilityArgs,
        InferenceOptionsView, SketchArgs, SketchInferenceScopeView,
    },
};

pub(super) use super::super::shared::*;
pub(super) use super::super::shared_asserts::*;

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
