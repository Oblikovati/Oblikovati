// SPDX-License-Identifier: GPL-2.0-only
//! Regression tests for #4367: pattern and mirror accept revolve, sweep, and mirror sources.
#[allow(unused_imports)]
use crate::tests::harness::TestSnapshotExt as _;
use crate::tests::harness::{
    oblikovati_martensite::{CertifiedNamedSolidEvaluator, certified_sketch_regions_with_policy},
    oblikovati_model::{
        document_sketch::DocumentSketchId,
        feature::{
            FeatureEvaluationStatus, FeatureId,
            circular_pattern::{
                CircularPatternDefinition, CircularPatternRecipe, CircularPatternSpacing,
            },
            mirror::{MirrorDefinition, MirrorRecipe},
            rectangular_pattern::{RectangularPatternDefinition, RectangularPatternRecipe},
            sketch_prism::{PrismBoolean, SketchPrismDefinition, SketchPrismRecipe},
            sketch_revolve::SketchRevolveDefinition,
            sketch_sweep::{SketchSweepDefinition, planar_sweep_paths},
            work_geometry::{DatumAngle, DatumLength},
        },
        history::{DocumentEditHistory, DocumentSnapshot},
        identity::{DocumentGuid, RecipeIdAllocator},
        sketch::{Sketch2D, SketchEntityId, SketchPlane},
    },
};
use std::collections::BTreeSet;
use std::f64::consts::PI;

use super::thin_feature_and_combine::{assert_close, eval_single_body_volume_mm3, policy, solve};

const DOC: DocumentGuid = DocumentGuid::from_bytes([0x43; 16]);
const DISC_VOL_MM3: f64 = 4500.0 * PI;
const REV_CUT_VOL_MM3: f64 = 2.0 * PI * PI;
const SWEEP_ADD_VOL_MM3: f64 = 28.0 * PI;
const EXTRUDE_CUT_VOL_MM3: f64 = 80.0;

fn disc_part() -> (DocumentEditHistory, Vec<u8>) {
    let mut snapshot = DocumentSnapshot::default();
    let mut sk = Sketch2D::default();
    sk.add_point(SketchEntityId(1), [0.0, 0.0]).unwrap();
    sk.add_circle(SketchEntityId(2), SketchEntityId(1), 3.0)
        .unwrap();
    snapshot
        .sketches
        .add(DocumentSketchId(1), "DiscSketch", SketchPlane::xy(), sk)
        .unwrap();
    solve(&mut snapshot);
    let mut history = DocumentEditHistory::new(
        snapshot,
        RecipeIdAllocator::restore(Some(100), &[1]).unwrap(),
    )
    .unwrap();
    let regions =
        certified_sketch_regions_with_policy(history.snapshot(), DocumentSketchId(1), policy())
            .unwrap();
    let prism = SketchPrismDefinition::from_recipe(&SketchPrismRecipe {
        end_faces: crate::feature::sketch_prism::EndFaceUse::default(),
        version: 1,
        sketch: DocumentSketchId(1),
        selection: regions[0].selection(),
        additional_outputs: Vec::new(),
        displacement: [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.5),
        ],
        taper: None,
        second_taper: None,
        reversed_normal: false,
        centered_normal: false,
        flip_side_to_cut: false,
        surface: false,
        thin_feature: None,
        second_depth: None,
        extent: None,
        cut_target: None,
        join_target: None,
        intersection_target: None,
        additional_target_bodies: Vec::new(),
        auto_boolean_operation: None,
    })
    .unwrap();
    let token = history.begin("Disc").unwrap();
    history
        .edit(&token, |snap, ids| {
            snap.create_sketch_prism("Disc", prism, ids).map(|_| ())
        })
        .unwrap();
    history.commit(&token, false).unwrap();
    let guid = DOC;
    let mut eval = CertifiedNamedSolidEvaluator::with_policy(&history, guid, policy());
    let part = eval.evaluate_private_candidate(history.snapshot()).unwrap();
    let key = part
        .ordered_bodies()
        .next()
        .unwrap()
        .body_reference_key(&history, guid)
        .unwrap()
        .to_vec();
    (history, key)
}

fn add_revolve_on_disc(
    history: &mut DocumentEditHistory,
    body_key: Vec<u8>,
    z_cm: f64,
    op: PrismBoolean,
) -> FeatureId {
    let mut sk = Sketch2D::default();
    // SketchPlane::xz() has y_axis = -Z, so model z = +z_cm is sketch v = -z_cm.
    sk.add_point(SketchEntityId(10), [1.7, -z_cm]).unwrap();
    sk.add_circle(SketchEntityId(11), SketchEntityId(10), 0.1)
        .unwrap();
    sk.add_point(SketchEntityId(12), [1.5, 0.0]).unwrap();
    sk.add_point(SketchEntityId(13), [1.5, -1.0]).unwrap();
    sk.add_line(SketchEntityId(14), [SketchEntityId(12), SketchEntityId(13)])
        .unwrap();
    sk.set_curve_construction(&[SketchEntityId(14)], true)
        .unwrap();
    let token = history.begin("RevolveSketch").unwrap();
    history
        .edit(&token, |snap, _| {
            snap.sketches
                .add(DocumentSketchId(2), "RevSketch", SketchPlane::xz(), sk)
                .unwrap();
            solve(snap);
            Ok::<(), String>(())
        })
        .unwrap();
    history.commit(&token, false).unwrap();
    let regions =
        certified_sketch_regions_with_policy(history.snapshot(), DocumentSketchId(2), policy())
            .unwrap();
    let def = SketchRevolveDefinition::new(
        DocumentSketchId(2),
        regions[0].selection(),
        DatumAngle::constant(2.0 * PI).unwrap(),
    )
    .unwrap()
    .with_axis(SketchEntityId(14))
    .unwrap()
    .with_full_turn()
    .with_boolean_target(op, body_key)
    .unwrap();
    let token = history.begin("Revolve1").unwrap();
    let mut id = FeatureId(0);
    history
        .edit(&token, |snap, ids| {
            id = snap.create_sketch_revolve("Revolve1", def, ids).unwrap();
            Ok::<(), String>(())
        })
        .unwrap();
    history.commit(&token, false).unwrap();
    id
}

fn add_sweep_on_disc(
    history: &mut DocumentEditHistory,
    body_key: Vec<u8>,
    z_end_cm: f64,
    op: PrismBoolean,
) -> FeatureId {
    let mut prof = Sketch2D::default();
    prof.add_point(SketchEntityId(20), [2.0, 0.0]).unwrap();
    prof.add_circle(SketchEntityId(21), SketchEntityId(20), 0.2)
        .unwrap();
    let mut path = Sketch2D::default();
    // SketchPlane::xz() has y_axis = -Z, so model +Z is sketch -Y.
    path.add_point(SketchEntityId(30), [2.0, 0.0]).unwrap();
    path.add_point(SketchEntityId(31), [2.0, -z_end_cm])
        .unwrap();
    path.add_line(SketchEntityId(32), [SketchEntityId(30), SketchEntityId(31)])
        .unwrap();
    let token = history.begin("SweepSketches").unwrap();
    history
        .edit(&token, |snap, _| {
            snap.sketches
                .add(DocumentSketchId(2), "SweepProf", SketchPlane::xy(), prof)
                .unwrap();
            snap.sketches
                .add(DocumentSketchId(3), "SweepPath", SketchPlane::xz(), path)
                .unwrap();
            solve(snap);
            Ok::<(), String>(())
        })
        .unwrap();
    history.commit(&token, false).unwrap();
    let regions =
        certified_sketch_regions_with_policy(history.snapshot(), DocumentSketchId(2), policy())
            .unwrap();
    let paths = planar_sweep_paths(
        history
            .snapshot()
            .sketches
            .get(DocumentSketchId(3))
            .unwrap()
            .geometry(),
    );
    let def = SketchSweepDefinition::new(
        DocumentSketchId(2),
        regions[0].selection(),
        DocumentSketchId(3),
        paths[0].clone(),
    )
    .unwrap()
    .with_boolean_target(op, body_key)
    .unwrap();
    let token = history.begin("Sweep1").unwrap();
    let mut id = FeatureId(0);
    history
        .edit(&token, |snap, ids| {
            id = snap.create_sketch_sweep("Sweep1", def, ids).unwrap();
            Ok::<(), String>(())
        })
        .unwrap();
    history.commit(&token, false).unwrap();
    id
}

fn add_extrude_cut_and_mirror(history: &mut DocumentEditHistory, body_key: Vec<u8>) -> FeatureId {
    let mut sk = Sketch2D::default();
    let pts = [[1.0, 0.6], [1.4, 0.6], [1.4, 1.0], [1.0, 1.0]];
    for (i, pos) in pts.iter().enumerate() {
        sk.add_point(SketchEntityId(40 + i as u64), *pos).unwrap();
    }
    for i in 0..4 {
        let a = SketchEntityId(40 + i as u64);
        let b = SketchEntityId(40 + ((i + 1) % 4) as u64);
        sk.add_line(SketchEntityId(50 + i as u64), [a, b]).unwrap();
    }
    let token = history.begin("CutSketch").unwrap();
    history
        .edit(&token, |snap, _| {
            snap.sketches
                .add(DocumentSketchId(2), "CutSketch", SketchPlane::xy(), sk)
                .unwrap();
            solve(snap);
            Ok::<(), String>(())
        })
        .unwrap();
    history.commit(&token, false).unwrap();
    let regions =
        certified_sketch_regions_with_policy(history.snapshot(), DocumentSketchId(2), policy())
            .unwrap();
    let cut = SketchPrismDefinition::from_recipe(&SketchPrismRecipe {
        end_faces: crate::feature::sketch_prism::EndFaceUse::default(),
        version: 1,
        sketch: DocumentSketchId(2),
        selection: regions[0].selection(),
        additional_outputs: Vec::new(),
        displacement: [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.5),
        ],
        taper: None,
        second_taper: None,
        reversed_normal: false,
        centered_normal: false,
        flip_side_to_cut: false,
        surface: false,
        thin_feature: None,
        second_depth: None,
        extent: None,
        cut_target: Some(body_key),
        join_target: None,
        intersection_target: None,
        additional_target_bodies: Vec::new(),
        auto_boolean_operation: None,
    })
    .unwrap();
    let mut cut_id = FeatureId(0);
    let token = history.begin("ExtrudeCut").unwrap();
    history
        .edit(&token, |snap, ids| {
            cut_id = snap.create_sketch_prism("ExtrudeCut", cut, ids).unwrap();
            Ok::<(), String>(())
        })
        .unwrap();
    history.commit(&token, false).unwrap();
    add_mirror_feature(history, "Mirror1", vec![cut_id], [1.0, 0.0, 0.0])
}

fn add_mirror_feature(
    history: &mut DocumentEditHistory,
    name: &str,
    sources: Vec<FeatureId>,
    normal: [f64; 3],
) -> FeatureId {
    let def = MirrorDefinition::new(MirrorRecipe::v1_features(sources, [0.0; 3], normal)).unwrap();
    let mut id = FeatureId(0);
    let token = history.begin(name).unwrap();
    history
        .edit(&token, |snap, ids| {
            id = snap.create_mirrored_features(name, def, ids).unwrap();
            Ok::<(), String>(())
        })
        .unwrap();
    history.commit(&token, false).unwrap();
    id
}

fn add_circular_pattern(
    history: &mut DocumentEditHistory,
    sources: Vec<FeatureId>,
    count: u32,
    angle_deg: f64,
) {
    let def = CircularPatternDefinition::new(CircularPatternRecipe::v1(
        sources,
        count,
        DatumAngle::constant(angle_deg.to_radians()).unwrap(),
        [0.0; 3],
        [0.0, 0.0, 1.0],
        false,
        CircularPatternSpacing::Sweep,
        BTreeSet::new(),
    ))
    .unwrap();
    let token = history.begin("CircularPattern1").unwrap();
    history
        .edit(&token, |snap, ids| {
            snap.create_circular_feature_pattern("CircularPattern1", def, ids)
                .map(|_| ())
        })
        .unwrap();
    history.commit(&token, false).unwrap();
}

fn add_rectangular_pattern(
    history: &mut DocumentEditHistory,
    sources: Vec<FeatureId>,
    step_x: [f64; 3],
) {
    let def = RectangularPatternDefinition::new(RectangularPatternRecipe {
        version: 1,
        sources,
        counts: [2, 1],
        steps: [step_x, [0.0; 3]],
        mid_plane: [false, false],
        fitted: false,
        suppressed: BTreeSet::new(),
        options: Default::default(),
    })
    .unwrap();
    let token = history.begin("RectangularPattern1").unwrap();
    history
        .edit(&token, |snap, ids| {
            snap.create_rectangular_feature_pattern("RectangularPattern1", def, ids)
                .map(|_| ())
        })
        .unwrap();
    history.commit(&token, false).unwrap();
}

fn assert_healthy_volume(history: &DocumentEditHistory, expected_mm3: f64, label: &str) {
    let guid = DOC;
    let mut eval = CertifiedNamedSolidEvaluator::with_policy(history, guid, policy());
    let part = eval.evaluate_private_candidate(history.snapshot()).unwrap();
    for rec in part.health() {
        assert_eq!(
            rec.status,
            FeatureEvaluationStatus::Healthy,
            "{label}: feature {:?} failed: {:?}",
            rec.feature,
            rec.status
        );
    }
    let vol = eval_single_body_volume_mm3(history);
    assert_close(vol, expected_mm3, label);
}

#[test]
fn revolve_cut_and_join_pattern_and_mirror_exact_volumes() {
    // 1. revolve cut -> patternCircular (4 copies)
    let (mut h, key) = disc_part();
    let rev = add_revolve_on_disc(&mut h, key, 0.5, PrismBoolean::Cut);
    add_circular_pattern(&mut h, vec![rev], 4, 360.0);
    assert_healthy_volume(&h, DISC_VOL_MM3 - 4.0 * REV_CUT_VOL_MM3, "revolve->circ");

    // 2. revolve cut -> patternRectangular (2 copies along +Y)
    let (mut h, key) = disc_part();
    let rev = add_revolve_on_disc(&mut h, key, 0.5, PrismBoolean::Cut);
    add_rectangular_pattern(&mut h, vec![rev], [0.0, 1.0, 0.0]);
    assert_healthy_volume(&h, DISC_VOL_MM3 - 2.0 * REV_CUT_VOL_MM3, "revolve->rect");

    // 3. revolve cut -> mirror (YZ plane)
    let (mut h, key) = disc_part();
    let rev = add_revolve_on_disc(&mut h, key, 0.5, PrismBoolean::Cut);
    add_mirror_feature(&mut h, "Mirror1", vec![rev], [1.0, 0.0, 0.0]);
    assert_healthy_volume(&h, DISC_VOL_MM3 - 2.0 * REV_CUT_VOL_MM3, "revolve->mirror");

    // 4. revolve join -> patternCircular (4 copies)
    let (mut h, key) = disc_part();
    let rev = add_revolve_on_disc(&mut h, key, 0.5, PrismBoolean::Join);
    add_circular_pattern(&mut h, vec![rev], 4, 360.0);
    assert_healthy_volume(
        &h,
        DISC_VOL_MM3 + 4.0 * REV_CUT_VOL_MM3,
        "revolveJoin->circ",
    );
}

#[test]
fn sweep_join_and_cut_pattern_and_mirror_exact_volumes() {
    // 1. sweep join -> patternCircular (4 copies)
    let (mut h, key) = disc_part();
    let sw = add_sweep_on_disc(&mut h, key, 1.2, PrismBoolean::Join);
    add_circular_pattern(&mut h, vec![sw], 4, 360.0);
    assert_healthy_volume(&h, DISC_VOL_MM3 + 4.0 * SWEEP_ADD_VOL_MM3, "sweep->circ");

    // 2. sweep join -> patternRectangular (2 copies along +Y)
    let (mut h, key) = disc_part();
    let sw = add_sweep_on_disc(&mut h, key, 1.2, PrismBoolean::Join);
    add_rectangular_pattern(&mut h, vec![sw], [0.0, 1.0, 0.0]);
    assert_healthy_volume(&h, DISC_VOL_MM3 + 2.0 * SWEEP_ADD_VOL_MM3, "sweep->rect");

    // 3. sweep join -> mirror (YZ plane)
    let (mut h, key) = disc_part();
    let sw = add_sweep_on_disc(&mut h, key, 1.2, PrismBoolean::Join);
    add_mirror_feature(&mut h, "Mirror1", vec![sw], [1.0, 0.0, 0.0]);
    assert_healthy_volume(&h, DISC_VOL_MM3 + 2.0 * SWEEP_ADD_VOL_MM3, "sweep->mirror");

    // 4. sweep cut (through disc, z in [0, 0.5]) -> mirror (YZ plane)
    let (mut h, key) = disc_part();
    let sw = add_sweep_on_disc(&mut h, key, 0.5, PrismBoolean::Cut);
    add_mirror_feature(&mut h, "Mirror1", vec![sw], [1.0, 0.0, 0.0]);
    assert_healthy_volume(&h, DISC_VOL_MM3 - 2.0 * (20.0 * PI), "sweepCut->mirror");
}

#[test]
fn mirror_of_extrude_cut_pattern_and_mirror_exact_volumes() {
    // 1. mirror(cut) -> mirror (XZ plane)
    let (mut h, key) = disc_part();
    let m1 = add_extrude_cut_and_mirror(&mut h, key);
    add_mirror_feature(&mut h, "Mirror2", vec![m1], [0.0, 1.0, 0.0]);
    assert_healthy_volume(
        &h,
        DISC_VOL_MM3 - 3.0 * EXTRUDE_CUT_VOL_MM3,
        "mirror->mirror",
    );

    // 2. mirror(cut) -> patternCircular (2 copies, 180 deg)
    let (mut h, key) = disc_part();
    let m1 = add_extrude_cut_and_mirror(&mut h, key);
    add_circular_pattern(&mut h, vec![m1], 2, 180.0);
    assert_healthy_volume(&h, DISC_VOL_MM3 - 3.0 * EXTRUDE_CUT_VOL_MM3, "mirror->circ");

    // 3. mirror(cut) -> patternRectangular (2 copies along -Y)
    let (mut h, key) = disc_part();
    let m1 = add_extrude_cut_and_mirror(&mut h, key);
    add_rectangular_pattern(&mut h, vec![m1], [0.0, -1.6, 0.0]);
    assert_healthy_volume(&h, DISC_VOL_MM3 - 3.0 * EXTRUDE_CUT_VOL_MM3, "mirror->rect");
}
