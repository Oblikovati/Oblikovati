// SPDX-License-Identifier: GPL-2.0-only
//! Common volumes of placed blocks against exact box intersections.
use super::{EvaluatedPart, PartEvaluationService};
use crate::{PartFeatureSlice, document::PartDocument};
use oblikovati_api::wire::{METHOD_BREP_CREATE_PRIMITIVE, METHOD_FEATURES_ADD};
use oblikovati_foundation::DocumentId;
use serde_json::{Value, json};
use std::sync::Arc;

const IDENTITY: [f64; 16] = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];

/// One block of 2 x 2 x 2 cm with a corner at the origin.
fn block_part() -> Arc<EvaluatedPart> {
    let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Block");
    let mut eval = PartEvaluationService::new();
    let block = json!({"kind": "block", "min": [0, 0, 0], "max": [2, 2, 2]});
    let raw = block.to_string();
    let reply =
        PartFeatureSlice::dispatch_wire(&mut doc, &mut eval, METHOD_BREP_CREATE_PRIMITIVE, &raw);
    let handle: Value = serde_json::from_str(&reply.unwrap()).unwrap();
    let args = json!({
        "kind": "nonParametricBaseFeature", "args": {"bodyHandle": handle["handle"]}
    });
    let raw = args.to_string();
    PartFeatureSlice::dispatch_wire(&mut doc, &mut eval, METHOD_FEATURES_ADD, &raw).unwrap();
    Arc::new(eval.evaluate(&mut doc).unwrap())
}

fn translated(offset: [f64; 3]) -> [f64; 16] {
    let mut pose = IDENTITY;
    [pose[3], pose[7], pose[11]] = offset;
    pose
}

#[test]
fn shifted_blocks_have_the_exact_box_intersection() {
    let block = block_part();
    let moved = translated([1.0, 0.5, 0.0]);
    let found = block.solid_overlaps(&IDENTITY, &block, &moved).unwrap();
    assert_eq!(found.len(), 1);
    assert!(
        (found[0].volume - 1.0 * 1.5 * 2.0).abs() < 1e-9,
        "{found:?}"
    );
    for (actual, expected) in found[0].centroid.into_iter().zip([1.5, 1.25, 1.0]) {
        assert!((actual - expected).abs() < 1e-9, "{found:?}");
    }
}

#[test]
fn a_rotated_placement_moves_the_block_out_of_its_neighbour() {
    let block = block_part();
    // 180 degrees about Z puts the block in the quadrant -x, -y.
    let mut turned = IDENTITY;
    turned[0] = -1.0;
    turned[5] = -1.0;
    let found = block.solid_overlaps(&IDENTITY, &block, &turned).unwrap();
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn blocks_that_touch_or_are_apart_have_no_overlap() {
    let block = block_part();
    for offset in [[2.0, 0.0, 0.0], [5.0, 0.0, 0.0]] {
        let moved = translated(offset);
        let found = block.solid_overlaps(&IDENTITY, &block, &moved).unwrap();
        assert!(found.is_empty(), "{offset:?}: {found:?}");
    }
}
