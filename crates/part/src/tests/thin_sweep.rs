// SPDX-License-Identifier: GPL-2.0-only
//! Regression tests for #4361 thin-feature Sweep.
#[allow(unused_imports)]
use crate::tests::harness::TestSnapshotExt as _;
use crate::tests::harness::{
    oblikovati_martensite::{
        CertifiedNamedSolidEvaluator, certified_sketch_regions_with_policy,
        discover_open_sketch_chains,
    },
    oblikovati_model::{
        document_sketch::DocumentSketchId,
        feature::{
            FeatureEvaluationStatus,
            sketch_sweep::{SketchSweepDefinition, planar_sweep_paths},
            thin_feature::{ThinFeatureDirection, ThinFeatureSpec},
            work_geometry::{DatumAngle, DatumLength},
        },
        history::{DocumentEditHistory, DocumentSnapshot},
        identity::{DocumentGuid, RecipeIdAllocator},
        sketch::{Sketch2D, SketchEntityId, SketchPlane},
    },
};
use std::f64::consts::PI;

use super::thin_feature_and_combine::{
    add_polyline_mm, assert_close, eval_single_body_volume_mm3, policy, solve,
};

#[test]
fn thin_sweep_closed_circle_line_arc_and_open_l_exact_volumes() {
    // 1. Closed circle R=10mm, mid-plane t=2mm (R_in=9, R_out=11) along 50mm straight line
    {
        let mut prof = Sketch2D::default();
        prof.add_point(SketchEntityId(10), [0.0, 0.0]).unwrap();
        prof.add_circle(SketchEntityId(11), SketchEntityId(10), 1.0)
            .unwrap();
        let mut path_sk = Sketch2D::default();
        let mut nid = 20u64;
        add_polyline_mm(&mut path_sk, &mut nid, &[[0.0, 0.0], [0.0, 50.0]], false);
        let mut snapshot = DocumentSnapshot::default();
        snapshot
            .sketches
            .add(DocumentSketchId(1), "Profile", SketchPlane::xy(), prof)
            .unwrap();
        snapshot
            .sketches
            .add(DocumentSketchId(2), "Path", SketchPlane::yz(), path_sk)
            .unwrap();
        solve(&mut snapshot);
        let mut history = DocumentEditHistory::new(
            snapshot,
            RecipeIdAllocator::restore(Some(200), &[1, 2]).unwrap(),
        )
        .unwrap();
        let regions =
            certified_sketch_regions_with_policy(history.snapshot(), DocumentSketchId(1), policy())
                .unwrap();
        let paths = planar_sweep_paths(
            history
                .snapshot()
                .sketches
                .get(DocumentSketchId(2))
                .unwrap()
                .geometry(),
        );
        let def = SketchSweepDefinition::new(
            DocumentSketchId(1),
            regions[0].selection(),
            DocumentSketchId(2),
            paths[0].clone(),
        )
        .unwrap()
        .with_thin_feature(Some(ThinFeatureSpec {
            thickness: DatumLength::Constant(0.2),
            direction: ThinFeatureDirection::MidPlane,
            thickness2: None,
        }))
        .unwrap();
        let recipe = def.recipe().clone();
        assert_eq!(def, SketchSweepDefinition::from_recipe(recipe).unwrap());
        let token = history.begin("ThinSweepPipe").unwrap();
        history
            .edit(&token, |snap, ids| {
                snap.create_sketch_sweep("ThinSweepPipe", def.clone(), ids)
            })
            .unwrap();
        history.commit(&token, false).unwrap();
        assert_close(
            eval_single_body_volume_mm3(&history),
            2000.0 * PI,
            "thin sweep closed circle straight pipe",
        );
    }

    // 2. Closed circle R=10mm, mid-plane t=2mm along 90-deg arc R_path=40mm -> 800 * pi^2 mm^3
    {
        let mut prof = Sketch2D::default();
        prof.add_point(SketchEntityId(10), [0.0, 0.0]).unwrap();
        prof.add_circle(SketchEntityId(11), SketchEntityId(10), 1.0)
            .unwrap();
        let mut path_sk = Sketch2D::default();
        path_sk.add_point(SketchEntityId(20), [4.0, 0.0]).unwrap();
        path_sk.add_point(SketchEntityId(21), [0.0, 0.0]).unwrap();
        path_sk.add_point(SketchEntityId(22), [4.0, 4.0]).unwrap();
        path_sk
            .add_arc(
                SketchEntityId(23),
                SketchEntityId(20),
                [SketchEntityId(21), SketchEntityId(22)],
                false,
            )
            .unwrap();
        let mut snapshot = DocumentSnapshot::default();
        snapshot
            .sketches
            .add(DocumentSketchId(1), "Profile", SketchPlane::xy(), prof)
            .unwrap();
        snapshot
            .sketches
            .add(DocumentSketchId(2), "Path", SketchPlane::yz(), path_sk)
            .unwrap();
        solve(&mut snapshot);
        let mut history = DocumentEditHistory::new(
            snapshot,
            RecipeIdAllocator::restore(Some(200), &[1, 2]).unwrap(),
        )
        .unwrap();
        let regions =
            certified_sketch_regions_with_policy(history.snapshot(), DocumentSketchId(1), policy())
                .unwrap();
        let paths = planar_sweep_paths(
            history
                .snapshot()
                .sketches
                .get(DocumentSketchId(2))
                .unwrap()
                .geometry(),
        );
        let def = SketchSweepDefinition::new(
            DocumentSketchId(1),
            regions[0].selection(),
            DocumentSketchId(2),
            paths[0].clone(),
        )
        .unwrap()
        .with_thin_feature(Some(ThinFeatureSpec {
            thickness: DatumLength::Constant(0.2),
            direction: ThinFeatureDirection::MidPlane,
            thickness2: None,
        }))
        .unwrap();
        let token = history.begin("ThinSweepArcPipe").unwrap();
        history
            .edit(&token, |snap, ids| {
                snap.create_sketch_sweep("ThinSweepArcPipe", def.clone(), ids)
            })
            .unwrap();
        history.commit(&token, false).unwrap();
        assert_close(
            eval_single_body_volume_mm3(&history),
            800.0 * PI * PI,
            "thin sweep closed circle arc elbow",
        );
    }

    // 3. Open L-profile (20mm + 15mm), mid-plane t=2mm along 30mm straight line -> 2100 mm^3
    {
        let mut prof = Sketch2D::default();
        let mut nid = 10u64;
        add_polyline_mm(
            &mut prof,
            &mut nid,
            &[[0.0, 0.0], [20.0, 0.0], [20.0, 15.0]],
            false,
        );
        let chains = discover_open_sketch_chains(&prof, None);
        assert_eq!(chains.len(), 1);
        let mut path_sk = Sketch2D::default();
        add_polyline_mm(&mut path_sk, &mut nid, &[[0.0, 0.0], [0.0, 30.0]], false);
        let mut snapshot = DocumentSnapshot::default();
        snapshot
            .sketches
            .add(DocumentSketchId(1), "Profile", SketchPlane::xy(), prof)
            .unwrap();
        snapshot
            .sketches
            .add(DocumentSketchId(2), "Path", SketchPlane::yz(), path_sk)
            .unwrap();
        solve(&mut snapshot);
        let mut history = DocumentEditHistory::new(
            snapshot,
            RecipeIdAllocator::restore(Some(200), &[1, 2]).unwrap(),
        )
        .unwrap();
        let paths = planar_sweep_paths(
            history
                .snapshot()
                .sketches
                .get(DocumentSketchId(2))
                .unwrap()
                .geometry(),
        );
        let def = SketchSweepDefinition::new(
            DocumentSketchId(1),
            chains[0].clone(),
            DocumentSketchId(2),
            paths[0].clone(),
        )
        .unwrap()
        .with_thin_feature(Some(ThinFeatureSpec {
            thickness: DatumLength::Constant(0.2),
            direction: ThinFeatureDirection::MidPlane,
            thickness2: None,
        }))
        .unwrap();
        let token = history.begin("ThinSweepOpenL").unwrap();
        history
            .edit(&token, |snap, ids| {
                snap.create_sketch_sweep("ThinSweepOpenL", def.clone(), ids)
            })
            .unwrap();
        history.commit(&token, false).unwrap();
        assert_close(
            eval_single_body_volume_mm3(&history),
            2100.0,
            "thin sweep open L profile",
        );
    }
}

#[test]
fn thin_sweep_tapered_declines_explicitly() {
    let mut prof = Sketch2D::default();
    prof.add_point(SketchEntityId(10), [0.0, 0.0]).unwrap();
    prof.add_circle(SketchEntityId(11), SketchEntityId(10), 1.0)
        .unwrap();
    let mut path_sk = Sketch2D::default();
    let mut nid = 20u64;
    add_polyline_mm(&mut path_sk, &mut nid, &[[0.0, 0.0], [0.0, 50.0]], false);
    let mut snapshot = DocumentSnapshot::default();
    snapshot
        .sketches
        .add(DocumentSketchId(1), "Profile", SketchPlane::xy(), prof)
        .unwrap();
    snapshot
        .sketches
        .add(DocumentSketchId(2), "Path", SketchPlane::yz(), path_sk)
        .unwrap();
    solve(&mut snapshot);
    let mut history = DocumentEditHistory::new(
        snapshot,
        RecipeIdAllocator::restore(Some(200), &[1, 2]).unwrap(),
    )
    .unwrap();
    let regions =
        certified_sketch_regions_with_policy(history.snapshot(), DocumentSketchId(1), policy())
            .unwrap();
    let paths = planar_sweep_paths(
        history
            .snapshot()
            .sketches
            .get(DocumentSketchId(2))
            .unwrap()
            .geometry(),
    );
    let def = SketchSweepDefinition::new(
        DocumentSketchId(1),
        regions[0].selection(),
        DocumentSketchId(2),
        paths[0].clone(),
    )
    .unwrap()
    .with_taper(DatumAngle::constant(0.05).unwrap())
    .unwrap()
    .with_thin_feature(Some(ThinFeatureSpec {
        thickness: DatumLength::Constant(0.2),
        direction: ThinFeatureDirection::MidPlane,
        thickness2: None,
    }))
    .unwrap();
    let token = history.begin("TaperedThinSweep").unwrap();
    history
        .edit(&token, |snap, ids| {
            snap.create_sketch_sweep("TaperedThinSweep", def.clone(), ids)
        })
        .unwrap();
    history.commit(&token, false).unwrap();
    let guid = DocumentGuid::from_bytes([0x43; 16]);
    let mut evaluator = CertifiedNamedSolidEvaluator::with_policy(&history, guid, policy());
    let eval = evaluator
        .evaluate_private_candidate(history.snapshot())
        .unwrap();
    let rec = eval.health().first().expect("expected sweep health record");
    assert_ne!(rec.status, FeatureEvaluationStatus::Healthy);
    let diag = format!("{:?}", rec.status);
    assert!(
        diag.contains("taper") && diag.contains("thin_feature"),
        "expected explicit tapered-thin decline, got: {diag}"
    );
}
