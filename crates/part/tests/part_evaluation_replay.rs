// SPDX-License-Identifier: GPL-2.0-only
//! Replay-count assertion test (`#4269`) verifying single-evaluator checkpoint reuse and
//! zero-recompute downstream consumption (Viewport, Picking, Drawing HLR, Assembly).

use crate::support::rect_sketch;
use oblikovati_foundation::DocumentId;
use oblikovati_part::{
    BooleanOp, ExtrudeRecipe, FilletRecipe, PartDocument, PartEvaluationService, PartFeatureRecipe,
    ScalarExpr,
};
use oblikovati_sketch::SketchPlane;

#[test]
fn replay_count_proves_incremental_checkpoint_reuse_for_extrude_fillet_and_consumers() {
    let mut doc = PartDocument::new(DocumentId::new(10).unwrap(), "ReplayCheck");
    let depth = doc.add_user_parameter("depth", "2 cm").unwrap();
    let sk = doc
        .add_sketch(
            "Profile",
            SketchPlane::xy(),
            rect_sketch(0.0, 0.0, 4.0, 3.0),
        )
        .unwrap();
    let ext = doc
        .add_feature(
            "Extrusion1",
            PartFeatureRecipe::Extrude(ExtrudeRecipe {
                sketch_id: sk,
                distance: ScalarExpr::Parameter(depth),
                symmetric: false,
                taper_angle_rad: None,
                operation: BooleanOp::NewBody,
                target_body: None,
            }),
        )
        .unwrap();

    let mut svc = PartEvaluationService::new();

    // 1. Initial Extrude evaluation: 1 feature evaluated, 0 reused.
    let e1 = svc.evaluate(&doc).unwrap();
    assert_eq!(e1.stats().evaluated_features, 1);
    assert_eq!(e1.stats().reused_prefix_features, 0);
    assert!(!e1.stats().cache_hit);
    assert_eq!(svc.total_feature_evaluations(), 1);
    assert!((e1.analytic_properties().unwrap().geometry.volume - 24.0).abs() < 1e-6);

    // 2. Re-evaluating unchanged generation is a 0-replay cache hit.
    let e1_cached = svc.evaluate(&doc).unwrap();
    assert!(e1_cached.stats().cache_hit);
    assert_eq!(e1_cached.stats().evaluated_features, 0);
    assert_eq!(svc.total_feature_evaluations(), 1);

    // 3. Pick a top edge via semantic ReferenceKey and append Fillet: MUST reuse Extrude prefix!
    let top_edge = e1.pick_edge(ext, [2.0, 0.0, 2.0]).expect("picked top edge");
    assert!(e1.resolve_reference(&top_edge).is_some());
    let fillet = doc
        .add_feature(
            "Fillet1",
            PartFeatureRecipe::Fillet(FilletRecipe {
                target_body: ext,
                edge_keys: vec![top_edge.clone()],
                radius: ScalarExpr::Constant(0.2),
            }),
        )
        .unwrap();
    let e2 = svc.evaluate(&doc).unwrap();
    assert_eq!(
        e2.stats().reused_prefix_features,
        1,
        "Extrude must be reused"
    );
    assert_eq!(
        e2.stats().evaluated_features,
        1,
        "only Fillet should evaluate"
    );
    assert_eq!(svc.total_feature_evaluations(), 2);
    let vol_r02 = e2.analytic_properties().unwrap().geometry.volume;
    assert!(vol_r02 < 24.0 && vol_r02 > 23.0);

    // 4. Preview a Fillet radius edit WITHOUT mutating committed checkpoints!
    let mut candidate = doc.clone();
    candidate
        .edit_feature(
            fillet,
            PartFeatureRecipe::Fillet(FilletRecipe {
                target_body: ext,
                edge_keys: vec![top_edge.clone()],
                radius: ScalarExpr::Constant(0.35),
            }),
        )
        .unwrap();
    let preview = svc.preview_edit(&candidate).unwrap();
    assert_eq!(preview.stats().reused_prefix_features, 1);
    assert_eq!(preview.stats().evaluated_features, 1);
    assert_eq!(svc.total_feature_evaluations(), 3);
    assert!(preview.analytic_properties().unwrap().geometry.volume < vol_r02);
    // Committed cache for doc.generation() is completely intact!
    assert_eq!(
        svc.cached_for_generation(doc.generation())
            .unwrap()
            .analytic_properties()
            .unwrap()
            .geometry
            .volume,
        vol_r02
    );

    // 5. Commit the Fillet edit: replays ONLY Fillet (reuses Extrude prefix again!).
    doc.edit_feature(
        fillet,
        PartFeatureRecipe::Fillet(FilletRecipe {
            target_body: ext,
            edge_keys: vec![top_edge],
            radius: ScalarExpr::Constant(0.35),
        }),
    )
    .unwrap();
    let e3 = svc.evaluate(&doc).unwrap();
    assert_eq!(e3.stats().reused_prefix_features, 1);
    assert_eq!(e3.stats().evaluated_features, 1);
    assert_eq!(svc.total_feature_evaluations(), 4);

    // 6. Downstream consumers (Viewport mesh, Face/Edge picking, Drawing HLR, Assembly) = 0 replays!
    let mesh = e3.tessellate_body(fillet, Some(0.05)).unwrap();
    assert!(!mesh.triangles.is_empty());
    assert!(e3.pick_face(fillet, [2.0, 1.5, 2.0]).is_some());
    let hlr = e3.project_hlr([1.0, 1.0, 1.0], [0.0, 0.0, 1.0]).unwrap();
    assert_eq!(hlr.generation, doc.generation());
    assert!(hlr.visible_edge_count > 0);
    let asm = e3.assembly_body_summaries();
    assert_eq!(asm.len(), 1);
    assert_eq!(asm[0].generation, doc.generation());
    assert_eq!(
        svc.total_feature_evaluations(),
        4,
        "zero replays for downstream consumers"
    );

    // 7. Editing Extrude's depth parameter invalidates prefix and replays both Extrude + Fillet (2).
    doc.set_parameter_expression(depth, "3 cm").unwrap();
    let e4 = svc.evaluate(&doc).unwrap();
    assert_eq!(e4.stats().reused_prefix_features, 0);
    assert_eq!(e4.stats().evaluated_features, 2);
    assert_eq!(svc.total_feature_evaluations(), 6);
    assert!(e4.analytic_properties().unwrap().geometry.volume > 35.0);
}
