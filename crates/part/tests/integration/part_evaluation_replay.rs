// SPDX-License-Identifier: GPL-2.0-only
//! Incremental checkpoint replay, transitive parameterized-sketch invalidation, preview isolation,
//! zero-duplicate-replay guarantees, and failure quarantine tests for `PartEvaluationService`.

use crate::support::{
    PICK_TOL, VOLUME_TOL, default_mesh_options, parametric_rect_sketch, part_doc, rect_sketch,
    xy_at_z, xy_projection_frame,
};
use oblikovati_part::{FeatureEvaluationStatus, PartEvaluationService, PartFeatureDefinition};

#[test]
fn parameterized_sketch_transitive_chain_invalidates_checkpoint_and_updates_volume() {
    let mut doc = part_doc(30, "ParametricChain");
    doc.add_user_parameter("d0", "2 cm").unwrap();
    let d1 = doc.add_user_parameter("d1", "d0 * 2").unwrap();
    let h = doc.add_user_parameter("h", "2 cm").unwrap();

    let (sketch, selection) = parametric_rect_sketch(4.0, 2.0, d1.raw(), h.raw());
    let sk = doc.add_sketch("ParamSketch", xy_at_z(0.0), sketch).unwrap();
    let ext = doc
        .append_feature(
            "ParamExtrude",
            PartFeatureDefinition::extrude_new_body(sk, selection, 1.0, 0.0).unwrap(),
        )
        .unwrap();

    let mut svc = PartEvaluationService::new();
    let e1 = svc.evaluate(&mut doc).unwrap();
    // Initial: d0 = 2 cm -> d1 = 4 cm, h = 2 cm, depth = 1 cm -> volume = 8 cm^3.
    assert!((e1.physical_properties(ext).unwrap().geometry.volume - 8.0).abs() < VOLUME_TOL);

    // Mutate d0 -> transitively changes d1 = 6 cm -> sketch re-solves -> volume = 12 cm^3.
    doc.set_parameter_expression("d0", "3 cm").unwrap();
    let e2 = svc.evaluate(&mut doc).unwrap();
    assert!(
        (e2.physical_properties(ext).unwrap().geometry.volume - 12.0).abs() < VOLUME_TOL,
        "stale checkpoint! expected 12.0 cm^3 after d0=3cm, got {}",
        e2.physical_properties(ext).unwrap().geometry.volume
    );
}

#[test]
fn zero_duplicate_replay_on_cache_hit_preview_commit_and_downstream_queries() {
    let mut doc = part_doc(31, "IncrementalPart");
    let (s, sel) = rect_sketch(0.0, 0.0, 4.0, 4.0);
    let sk = doc.add_sketch("Base", xy_at_z(0.0), s).unwrap();
    let ext = doc
        .append_feature(
            "Box",
            PartFeatureDefinition::extrude_new_body(sk, sel, 4.0, 0.0).unwrap(),
        )
        .unwrap();

    let mut svc = PartEvaluationService::new();
    let e1 = svc.evaluate(&mut doc).unwrap();
    let body_key = e1.body_reference_key(ext).unwrap();
    let edge_hit = e1
        .pick_edge([4.0, 2.0, 10.0], [0.0, 0.0, -1.0], PICK_TOL)
        .unwrap()
        .unwrap();
    let fillet = doc
        .append_feature(
            "Fillet1",
            PartFeatureDefinition::fillet_constant(
                body_key.clone(),
                vec![edge_hit.key.clone()],
                0.2,
            )
            .unwrap(),
        )
        .unwrap();

    let e2 = svc.evaluate(&mut doc).unwrap();
    assert_eq!(
        e2.stats().evaluated_features,
        1,
        "only new Fillet should evaluate"
    );
    assert_eq!(
        e2.stats().reused_prefix_features,
        1,
        "Box checkpoint must be reused"
    );
    let evals_after_commit = svc.total_feature_evaluations();

    // Exact cache hit -> 0 extra kernel evaluations.
    let cached = svc.evaluate(&mut doc).unwrap();
    assert!(cached.stats().cache_hit);
    assert_eq!(cached.stats().evaluated_features, 0);
    assert_eq!(svc.total_feature_evaluations(), evals_after_commit);

    // Downstream queries (tessellate, pick, properties, HLR, assembly) -> 0 extra replays.
    let _ = cached
        .tessellate_body((fillet, 0), default_mesh_options())
        .unwrap();
    let _ = cached
        .pick_face([2.0, 2.0, 10.0], [0.0, 0.0, -1.0])
        .unwrap();
    let _ = cached
        .pick_edge([0.0, 2.0, 10.0], [0.0, 0.0, -1.0], PICK_TOL)
        .unwrap();
    let _ = cached.physical_properties(fillet).unwrap();
    let _ = cached.hlr_curves(xy_projection_frame(), 0.01).unwrap();
    let _ = cached.assembly_body_summaries().unwrap();
    assert_eq!(svc.total_feature_evaluations(), evals_after_commit);

    // Preview edit of Fillet radius -> replays ONLY Fillet (+1), does NOT corrupt committed cache.
    let mut candidate = doc.clone();
    candidate
        .replace_feature(
            fillet,
            PartFeatureDefinition::fillet_constant(
                body_key.clone(),
                vec![edge_hit.key.clone()],
                0.4,
            )
            .unwrap(),
        )
        .unwrap();
    let preview = svc.preview_edit(&mut candidate).unwrap();
    assert_eq!(preview.stats().evaluated_features, 1);
    assert_eq!(preview.stats().reused_prefix_features, 1);
    assert_eq!(svc.total_feature_evaluations(), evals_after_commit + 1);

    // Cancelled preview: evaluating original doc is still a zero-cost cache hit!
    let still_cached = svc.evaluate(&mut doc).unwrap();
    assert!(still_cached.stats().cache_hit);
    assert_eq!(svc.total_feature_evaluations(), evals_after_commit + 1);

    // Commit Fillet edit -> replays ONLY Fillet (+1, never Box).
    doc.replace_feature(
        fillet,
        PartFeatureDefinition::fillet_constant(body_key, vec![edge_hit.key], 0.4).unwrap(),
    )
    .unwrap();
    let committed = svc.evaluate(&mut doc).unwrap();
    assert_eq!(committed.stats().evaluated_features, 1);
    assert_eq!(committed.stats().reused_prefix_features, 1);
    assert_eq!(svc.total_feature_evaluations(), evals_after_commit + 2);
}

#[test]
fn suppressing_upstream_boolean_target_quarantines_downstream_failure_cleanly() {
    let mut doc = part_doc(32, "Quarantine");
    let (s1, sel1) = rect_sketch(0.0, 0.0, 4.0, 4.0);
    let sk1 = doc.add_sketch("Base", xy_at_z(0.0), s1).unwrap();
    let ext = doc
        .append_feature(
            "BaseBox",
            PartFeatureDefinition::extrude_new_body(sk1, sel1, 2.0, 0.0).unwrap(),
        )
        .unwrap();

    let mut svc = PartEvaluationService::new();
    let e1 = svc.evaluate(&mut doc).unwrap();
    let body_key = e1.body_reference_key(ext).unwrap();

    let (s2, sel2) = rect_sketch(1.0, 1.0, 1.0, 1.0);
    let sk2 = doc.add_sketch("Pocket", xy_at_z(0.0), s2).unwrap();
    let cut = doc
        .append_feature(
            "PocketCut",
            PartFeatureDefinition::extrude_cut(sk2, sel2, 1.0, body_key).unwrap(),
        )
        .unwrap();
    assert_eq!(svc.evaluate(&mut doc).unwrap().body_count(), 1);

    // Suppress upstream target body -> downstream Cut fails cleanly without panic/crash.
    doc.set_suppressed(ext, true).unwrap();
    let e2 = svc.evaluate(&mut doc).unwrap();
    let cut_health = e2.health().iter().find(|h| h.feature == cut).unwrap();
    assert!(matches!(
        cut_health.status,
        FeatureEvaluationStatus::Failed(_)
    ));
}
