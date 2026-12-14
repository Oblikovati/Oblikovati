// SPDX-License-Identifier: GPL-2.0-only
//! Regression tests for issue #4355: revolve cut of a stepped profile on a revolved body
//! fails with BuildPlanarRegions declined at Certification (Incomplete).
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
        FeatureEvaluationStatus, FeatureId, sketch_prism::PrismBoolean,
        sketch_revolve::SketchRevolveDefinition, work_geometry::DatumAngle,
    },
    history::{DocumentEditHistory, DocumentSnapshot},
    identity::{DocumentGuid, RecipeIdAllocator},
    sketch::{Sketch2D, SketchEntityId, SketchPlane},
};
use std::f64::consts::PI;

const DOC: &str = "43554355-1111-2222-3333-444444444444";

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

fn add_line_chain(
    sketch: &mut Sketch2D,
    next_id: &mut u64,
    segments: &[([f64; 2], [f64; 2], bool)],
) -> Vec<(SketchEntityId, SketchEntityId, SketchEntityId)> {
    let cm = |p: [f64; 2]| [p[0] / 10.0, p[1] / 10.0];
    let mut created = Vec::new();
    for &(start, end, construction) in segments {
        let p0 = SketchEntityId(*next_id);
        *next_id += 1;
        let p1 = SketchEntityId(*next_id);
        *next_id += 1;
        let line = SketchEntityId(*next_id);
        *next_id += 1;
        sketch.add_point(p0, cm(start)).unwrap();
        sketch.add_point(p1, cm(end)).unwrap();
        sketch.add_line(line, [p0, p1]).unwrap();
        if construction {
            sketch.set_curve_construction(&[line], true).unwrap();
        }
        created.push((p0, p1, line));
    }
    created
}

fn build_stepped_body_sketch() -> (SketchPlane, Sketch2D, SketchEntityId) {
    let plane = SketchPlane::new(
        [0.0, 0.0, -0.0],
        [1.0, 0.0, -0.0],
        [0.0, -1.0, -0.0],
        Default::default(),
    )
    .unwrap();
    let segments = [
        ([0.0, 0.0], [0.0, 9.0], false),
        ([0.0, 9.0], [-1.5, 9.0], false),
        ([-1.5, 9.0], [-1.5, 8.2], false),
        ([-1.5, 8.2], [-3.5, 8.2], false),
        ([-3.5, 8.2], [-3.5, 9.0], false),
        ([-3.5, 9.0], [-6.0, 9.0], false),
        ([-6.0, 9.0], [-6.0, 6.25], false),
        ([-6.0, 6.25], [-34.0, 6.25], false),
        ([-34.0, 6.25], [-34.0, 6.5], false),
        ([-34.0, 6.5], [-35.0, 6.5], false),
        ([-35.0, 6.5], [-35.0, 5.7], false),
        ([-35.0, 5.7], [-37.0, 5.7], false),
        ([-37.0, 5.7], [-37.0, 6.5], false),
        ([-37.0, 6.5], [-38.0, 6.5], false),
        ([-38.0, 6.5], [-38.0, 6.25], false),
        ([-38.0, 6.25], [-56.0, 6.25], false),
        ([0.0, 0.0], [-56.0, -0.0], true),
        ([-56.0, 6.25], [-56.0, -0.0], false),
        ([0.0, 0.0], [-56.0, -0.0], false),
    ];
    let mut sketch = Sketch2D::default();
    let mut next_id = 1u64;
    let lines = add_line_chain(&mut sketch, &mut next_id, &segments);
    let mut cid = 1u64;
    let mut coinc = |a: SketchEntityId, b: SketchEntityId| {
        sketch.add_coincident_constraint(cid, [a, b]).unwrap();
        cid += 1;
    };
    coinc(lines[0].0, lines[16].0);
    coinc(lines[0].0, lines[18].0);
    for i in 0..15 {
        coinc(lines[i].1, lines[i + 1].0);
    }
    coinc(lines[15].1, lines[17].0);
    coinc(lines[16].1, lines[17].1);
    coinc(lines[16].1, lines[18].1);
    let axis = lines[16].2;
    (plane, sketch, axis)
}

fn build_cut_sketch() -> (SketchPlane, Sketch2D, SketchEntityId) {
    let plane = SketchPlane::new(
        [-5.6, 6.938_893_903_907_227e-16, -0.0],
        [1.2390881971262906e-16, 1.0, 0.0],
        [1.0, -1.2390881971262906e-16, -0.0],
        Default::default(),
    )
    .unwrap();
    let segments = [
        (
            [0.0, 0.0],
            [-3.796806656614055e-15, 15.502151547568902],
            false,
        ),
        (
            [-3.796806656614055e-15, 15.502151547568902],
            [2.499999999999997, 14.0],
            false,
        ),
        ([2.499999999999997, 14.0], [2.499999999999996, 12.0], false),
        ([2.499999999999996, 12.0], [2.9999999999999947, 12.0], false),
        ([2.9999999999999947, 12.0], [2.9999999999999956, 0.0], false),
        ([2.9999999999999956, 0.0], [0.0, 0.0], false),
        ([0.0, -6.349999999999991], [0.0, 107.94999999999985], true),
    ];
    let mut sketch = Sketch2D::default();
    let mut next_id = 60u64;
    let lines = add_line_chain(&mut sketch, &mut next_id, &segments);
    let mut cid = 1u64;
    let mut coinc = |a: SketchEntityId, b: SketchEntityId| {
        sketch.add_coincident_constraint(cid, [a, b]).unwrap();
        cid += 1;
    };
    coinc(lines[0].0, lines[5].1);
    for i in 0..5 {
        coinc(lines[i].1, lines[i + 1].0);
    }
    let axis = lines[6].2;
    (plane, sketch, axis)
}

#[test]
fn revolve_cut_stepped_profile_on_revolved_body_succeeds() {
    let doc: DocumentGuid = DOC.parse().unwrap();
    let mut snapshot = document_snapshot::empty_snapshot();

    let (plane0, sketch0, axis0) = build_stepped_body_sketch();
    snapshot
        .sketches
        .add(DocumentSketchId(1), "Sketch1", plane0, sketch0)
        .unwrap();
    solve(&mut snapshot);

    let regions0 =
        certified_sketch_regions_with_policy(&snapshot, DocumentSketchId(1), resolution()).unwrap();
    assert_eq!(regions0.len(), 1);

    let mut history = DocumentEditHistory::new(
        snapshot,
        RecipeIdAllocator::restore(Some(200), &[1]).unwrap(),
    )
    .unwrap();

    let rev1 = SketchRevolveDefinition::new(
        DocumentSketchId(1),
        regions0[0].selection(),
        DatumAngle::constant(2.0 * PI).unwrap(),
    )
    .unwrap()
    .with_axis(axis0)
    .unwrap()
    .with_full_turn();

    let token = history.begin("Revolution1").unwrap();
    history
        .edit(&token, |snap, ids| {
            snap.create_sketch_revolve("Revolution1", rev1.clone(), ids)
        })
        .unwrap();
    history.commit(&token, false).unwrap();

    let mut evaluator =
        CertifiedNamedSolidEvaluator::with_optional_policy(&history, doc, Some(resolution()));
    let eval1 = evaluator
        .evaluate_private_candidate(history.snapshot())
        .unwrap();
    assert!(
        eval1
            .health()
            .iter()
            .all(|h| h.status == FeatureEvaluationStatus::Healthy),
        "base revolve health: {:?}",
        eval1.health()
    );
    let base_solid = eval1.body(FeatureId(1)).unwrap();
    let base_volume = base_solid.volume(&history, doc).unwrap();
    let body_key = base_solid
        .body_reference_key(&history, doc)
        .unwrap()
        .to_vec();

    let (plane1, sketch1, axis1) = build_cut_sketch();
    let token2 = history.begin("Sketch2").unwrap();
    history
        .edit(&token2, |snap, _ids| {
            snap.sketches
                .add(DocumentSketchId(2), "Sketch2", plane1, sketch1)
                .unwrap();
            solve(snap);
            Ok::<(), String>(())
        })
        .unwrap();
    history.commit(&token2, false).unwrap();

    let regions1 =
        certified_sketch_regions_with_policy(history.snapshot(), DocumentSketchId(2), resolution())
            .unwrap();
    assert_eq!(regions1.len(), 1);

    let rev2 = SketchRevolveDefinition::new(
        DocumentSketchId(2),
        regions1[0].selection(),
        DatumAngle::constant(2.0 * PI).unwrap(),
    )
    .unwrap()
    .with_axis(axis1)
    .unwrap()
    .with_full_turn()
    .with_boolean_target(PrismBoolean::Cut, body_key)
    .unwrap();

    let token3 = history.begin("Revolution2").unwrap();
    history
        .edit(&token3, |snap, ids| {
            snap.create_sketch_revolve("Revolution2", rev2.clone(), ids)
        })
        .unwrap();
    history.commit(&token3, false).unwrap();

    let mut evaluator2 =
        CertifiedNamedSolidEvaluator::with_optional_policy(&history, doc, Some(resolution()));
    let eval2 = evaluator2
        .evaluate_private_candidate(history.snapshot())
        .unwrap();
    assert!(
        eval2
            .health()
            .iter()
            .all(|h| h.status == FeatureEvaluationStatus::Healthy),
        "expected healthy revolve cut, got {:?}",
        eval2.health()
    );
    let cut_volume = eval2
        .body(FeatureId(2))
        .unwrap()
        .volume(&history, doc)
        .unwrap();
    let expected_tool_volume = PI * 0.30_f64.powi(2) * 1.2
        + PI * 0.25_f64.powi(2) * 0.2
        + (PI / 3.0) * 0.25_f64.powi(2) * (1.550_215_154_756_89 - 1.4);
    let expected_cut_volume = base_volume - expected_tool_volume;
    assert!(
        (cut_volume - expected_cut_volume).abs() / expected_cut_volume < 1e-4,
        "cut volume {cut_volume} expected {expected_cut_volume} (base {base_volume}, tool {expected_tool_volume})"
    );
}
