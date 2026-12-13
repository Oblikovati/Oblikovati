// SPDX-License-Identifier: GPL-2.0-only
//! Regression tests verifying spatial planar-link errors are surfaced during ordered replay.

use super::{PartFeatureDefinition, PartFeatureFailure};
use crate::{
    document_sketch::DocumentSketchId,
    feature::{
        AuthoredFeature, FeatureEvaluationStatus, FeatureId, FeatureReadFootprint,
        sketch_prism::{SketchDirectedCurve, SketchPrismCause, SketchPrismSelection},
        sketch_sweep::SketchSweepDefinition,
    },
    history::DocumentSnapshot,
    identity::{DocumentGuid, RecipeIdAllocator},
    kernel::{CertifiedNamedSolidEvaluator, PrismResolution, PrismResolutionPolicy},
    sketch::{Sketch2D, SketchEntityId, SketchPlane},
    spatial_sketch::SpatialSketch,
    tests::harness::{document_snapshot, oblikovati_model::history::DocumentEditHistory},
};
use serde_json::json;

fn test_policy() -> PrismResolutionPolicy {
    PrismResolutionPolicy::Fixed(PrismResolution {
        version: 1,
        weld: 1e-7,
        sew: 1e-7,
        angular: 1e-9,
        display_chordal: 0.01,
        display_angular: 0.1,
        maximum_tolerance: 1e-4,
    })
}

fn broken_spatial_link_snapshot() -> DocumentSnapshot {
    let mut snapshot = document_snapshot::empty_snapshot();
    add_healthy_datum(&mut snapshot, FeatureId(1));
    add_circle_and_anchor(&mut snapshot);
    add_linked_spatial_sweep(&mut snapshot, FeatureId(2));
    // Remove the linked anchor point so recomputing spatial planar links produces a SketchError.
    snapshot
        .sketches
        .replace_geometry(DocumentSketchId(2), Sketch2D::default())
        .unwrap();
    snapshot
}

fn add_healthy_datum(snapshot: &mut DocumentSnapshot, id: FeatureId) {
    let datum = AuthoredFeature::new(
        id,
        "RefPlane1",
        PartFeatureDefinition::Fixed(SketchPlane::xy()),
        FeatureReadFootprint::new([], false),
    );
    snapshot.work_geometry.append(datum).unwrap();
}

fn add_circle_and_anchor(snapshot: &mut DocumentSnapshot) {
    let mut profile = Sketch2D::default();
    profile.add_point(SketchEntityId(10), [0.0, 0.0]).unwrap();
    profile
        .add_circle(SketchEntityId(11), SketchEntityId(10), 0.5)
        .unwrap();
    snapshot
        .sketches
        .add(DocumentSketchId(1), "Profile", SketchPlane::xy(), profile)
        .unwrap();
    let mut anchor = Sketch2D::default();
    anchor.add_point(SketchEntityId(20), [0.0, 4.0]).unwrap();
    snapshot
        .sketches
        .add(DocumentSketchId(2), "Anchor2D", SketchPlane::xz(), anchor)
        .unwrap();
}

fn add_linked_spatial_sweep(snapshot: &mut DocumentSnapshot, id: FeatureId) {
    let recipe = serde_json::from_value(json!({
        "id": 3,
        "name": "3D Linked Path",
        "points": [
            {"id": 30, "position": [0.0, 0.0, 0.0]},
            {"id": 31, "position": [0.0, 0.0, 1.0]}
        ],
        "lines": [{"id": 32, "endpoints": [30, 31]}],
        "planar_point_links": [{
            "id": 35,
            "spatial_point": 31,
            "source_sketch": 2,
            "source_point": 20
        }]
    }))
    .unwrap();
    snapshot
        .sketches
        .add_spatial(SpatialSketch::from_recipe(&recipe).unwrap())
        .unwrap();
    let sweep = SketchSweepDefinition::new(
        DocumentSketchId(1),
        SketchPrismSelection {
            outer: vec![SketchDirectedCurve {
                curve: SketchEntityId(11),
                reversed: false,
            }],
            holes: Vec::new(),
        },
        DocumentSketchId(3),
        vec![SketchDirectedCurve {
            curve: SketchEntityId(32),
            reversed: false,
        }],
    )
    .unwrap();
    let reads = sweep.reads(snapshot).unwrap();
    let feature = AuthoredFeature::new(
        id,
        "Sweep1",
        PartFeatureDefinition::SketchSweep(Box::new(sweep)),
        reads,
    );
    snapshot.work_geometry.append(feature).unwrap();
}

fn assert_broken_link_health(
    eval: &super::PartFeatureEvaluation<
        crate::kernel::NamedSolid,
        crate::kernel::EvaluationFailure,
    >,
) {
    let f1 = eval
        .health()
        .iter()
        .find(|r| r.feature == FeatureId(1))
        .unwrap();
    assert!(matches!(f1.status, FeatureEvaluationStatus::Healthy));
    let f2 = eval
        .health()
        .iter()
        .find(|r| r.feature == FeatureId(2))
        .unwrap();
    match &f2.status {
        FeatureEvaluationStatus::Failed(PartFeatureFailure::Inputs(err)) => {
            assert_eq!(err.sketch, DocumentSketchId(3));
            assert!(matches!(*err.cause, SketchPrismCause::Sketch(_)));
        }
        other => panic!("expected SketchPrismCause::Sketch failure, got {other:?}"),
    }
}

#[test]
fn broken_spatial_planar_link_is_reported_in_evaluate_and_recompute() {
    let snapshot = broken_spatial_link_snapshot();
    let guid: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    let history = DocumentEditHistory::new(snapshot, RecipeIdAllocator::default()).unwrap();
    let mut backend = CertifiedNamedSolidEvaluator::with_policy(&history, guid, test_policy());
    let eval_only = history
        .snapshot()
        .evaluate_part_features(&mut backend)
        .expect("broken link must quarantine locally");
    assert_broken_link_health(&eval_only);

    let (recomputed, _) = history
        .snapshot()
        .recompute_part_with_sketches(&mut backend, Default::default())
        .expect("broken link must quarantine locally during sketch recompute");
    assert_broken_link_health(&recomputed);
}
