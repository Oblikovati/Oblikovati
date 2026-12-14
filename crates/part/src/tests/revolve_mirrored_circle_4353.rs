// SPDX-License-Identifier: GPL-2.0-only
//! Regression tests for issue #4353: revolve hangs when a sketch contains a second circle
//! mirrored across the revolution axis.
#[allow(unused_imports)]
use crate::tests::harness::TestSnapshotExt as _;
use crate::tests::harness::document_snapshot;

use crate::tests::harness::oblikovati_martensite::{
    CertifiedNamedSolidEvaluator, PrismResolution, PrismResolutionPolicy,
    certified_sketch_regions_with_policy,
};
use crate::tests::harness::oblikovati_model::{
    document_sketch::DocumentSketchId,
    feature::{
        FeatureEvaluationStatus, FeatureId, sketch_revolve::SketchRevolveDefinition,
        work_geometry::DatumAngle,
    },
    history::{DocumentEditHistory, DocumentSnapshot},
    identity::{DocumentGuid, RecipeIdAllocator},
    sketch::{Sketch2D, SketchEntityId, SketchPlane},
};
use std::f64::consts::PI;

const DOC: &str = "43534353-1111-2222-3333-444444444444";

fn resolution() -> PrismResolutionPolicy {
    PrismResolutionPolicy::ModelRelative {
        reference: PrismResolution {
            version: 1,
            weld: 1e-6,
            sew: 1e-6,
            angular: 1e-9,
            display_chordal: 0.01,
            display_angular: 0.1,
            maximum_tolerance: 1e-4,
        },
        reference_size: 10.0,
        minimum_size: 1.0,
    }
}

fn solve(snapshot: &mut DocumentSnapshot) {
    let solved = snapshot.solve_document_sketches(Default::default(), || false);
    snapshot.sketches = solved.candidate;
}

fn mirrored_circle_revolve_doc(second_center_x_mm: f64) -> DocumentEditHistory {
    let cm = |v: f64| v / 10.0;
    let mut snapshot = document_snapshot::empty_snapshot();
    let mut sketch = Sketch2D::default();

    let c1_center = SketchEntityId(1);
    let c1 = SketchEntityId(2);
    sketch.add_point(c1_center, [cm(28.5), 0.0]).unwrap();
    sketch.add_circle(c1, c1_center, cm(1.0)).unwrap();

    let c2_center = SketchEntityId(3);
    let c2 = SketchEntityId(4);
    sketch
        .add_point(c2_center, [cm(second_center_x_mm), 0.0])
        .unwrap();
    sketch.add_circle(c2, c2_center, cm(1.0)).unwrap();

    let ax_a = SketchEntityId(5);
    let ax_b = SketchEntityId(6);
    let ax_line = SketchEntityId(7);
    sketch.add_point(ax_a, [cm(47.0), cm(18.0)]).unwrap();
    sketch.add_point(ax_b, [cm(47.0), cm(-18.0)]).unwrap();
    sketch.add_line(ax_line, [ax_a, ax_b]).unwrap();
    sketch.set_curve_construction(&[ax_line], true).unwrap();

    snapshot
        .sketches
        .add(DocumentSketchId(1), "Sketch1", SketchPlane::xy(), sketch)
        .unwrap();
    solve(&mut snapshot);

    let regions =
        certified_sketch_regions_with_policy(&snapshot, DocumentSketchId(1), resolution()).unwrap();
    assert_eq!(regions.len(), 2, "expected two closed circular regions");
    let selection = regions[0].selection();

    let mut history = DocumentEditHistory::new(
        snapshot,
        RecipeIdAllocator::restore(Some(20), &[1]).unwrap(),
    )
    .unwrap();

    let revolve = SketchRevolveDefinition::new(
        DocumentSketchId(1),
        selection,
        DatumAngle::constant(2.0 * PI).unwrap(),
    )
    .unwrap()
    .with_axis(ax_line)
    .unwrap()
    .with_full_turn();

    let token = history.begin("Revolution1").unwrap();
    history
        .edit(&token, |snap, ids| {
            snap.create_sketch_revolve("Revolution1", revolve.clone(), ids)
        })
        .unwrap();
    history.commit(&token, false).unwrap();
    history
}

#[test]
fn revolve_mirrored_circle_across_axis_builds_torus_promptly() {
    let doc: DocumentGuid = DOC.parse().unwrap();
    let history = mirrored_circle_revolve_doc(65.5);
    let mut evaluator =
        CertifiedNamedSolidEvaluator::with_optional_policy(&history, doc, Some(resolution()));
    let evaluated = evaluator
        .evaluate_private_candidate(history.snapshot())
        .unwrap();
    assert!(
        evaluated
            .health()
            .iter()
            .all(|h| h.status == FeatureEvaluationStatus::Healthy),
        "expected healthy torus revolve, got {:?}",
        evaluated.health()
    );
    let solid = evaluated.body(FeatureId(1)).unwrap();
    let volume = solid.volume(&history, doc).unwrap();
    let expected = 2.0 * PI * PI * 1.85 * 0.1 * 0.1;
    assert!(
        (volume - expected).abs() / expected < 1e-4,
        "torus volume {volume} expected {expected}"
    );
}

#[test]
fn revolve_offset_second_circle_control_builds_same_torus() {
    let doc: DocumentGuid = DOC.parse().unwrap();
    let history = mirrored_circle_revolve_doc(100.0);
    let mut evaluator =
        CertifiedNamedSolidEvaluator::with_optional_policy(&history, doc, Some(resolution()));
    let evaluated = evaluator
        .evaluate_private_candidate(history.snapshot())
        .unwrap();
    assert!(
        evaluated
            .health()
            .iter()
            .all(|h| h.status == FeatureEvaluationStatus::Healthy),
        "expected healthy control torus revolve, got {:?}",
        evaluated.health()
    );
    let volume = evaluated
        .body(FeatureId(1))
        .unwrap()
        .volume(&history, doc)
        .unwrap();
    let expected = 2.0 * PI * PI * 1.85 * 0.1 * 0.1;
    assert!(
        (volume - expected).abs() / expected < 1e-4,
        "control torus volume {volume} expected {expected}"
    );
}
