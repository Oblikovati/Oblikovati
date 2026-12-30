// SPDX-License-Identifier: GPL-2.0-only
//! Regression tests for #4432: Hole mirror, solid-body circular pattern, and disjoint boss pattern.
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
            hole::{HoleDefinition, HoleExtent, HoleOptions, HolePosition, HoleRecipe, HoleSeat},
            mirror::{MirrorDefinition, MirrorRecipe},
            rectangular_pattern::{RectangularPatternDefinition, RectangularPatternRecipe},
            sketch_prism::{SketchPrismDefinition, SketchPrismRecipe},
            sketch_revolve::SketchRevolveDefinition,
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

fn new_history(snapshot: DocumentSnapshot) -> DocumentEditHistory {
    DocumentEditHistory::new(
        snapshot,
        RecipeIdAllocator::restore(Some(100), &[1, 2]).unwrap(),
    )
    .unwrap()
}

fn rect_sketch(pts: [[f64; 2]; 4], base_id: u64) -> Sketch2D {
    let mut sk = Sketch2D::default();
    for (i, pos) in pts.iter().enumerate() {
        sk.add_point(SketchEntityId(base_id + i as u64), *pos)
            .unwrap();
    }
    for i in 0..4 {
        let a = SketchEntityId(base_id + i as u64);
        let b = SketchEntityId(base_id + ((i + 1) % 4) as u64);
        sk.add_line(SketchEntityId(base_id + 10 + i as u64), [a, b])
            .unwrap();
    }
    sk
}

fn extrude_recipe(
    sketch: DocumentSketchId,
    selection: crate::feature::sketch_prism::SketchPrismSelection,
    dz: f64,
    join_target: Option<Vec<u8>>,
) -> SketchPrismDefinition {
    SketchPrismDefinition::from_recipe(&SketchPrismRecipe {
        end_faces: crate::feature::sketch_prism::EndFaceUse::default(),
        version: 1,
        sketch,
        selection,
        additional_outputs: Vec::new(),
        displacement: [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(dz),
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
        join_target,
        intersection_target: None,
        additional_target_bodies: Vec::new(),
        auto_boolean_operation: None,
    })
    .unwrap()
}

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
    let mut history = new_history(snapshot);
    let regions =
        certified_sketch_regions_with_policy(history.snapshot(), DocumentSketchId(1), policy())
            .unwrap();
    let def = extrude_recipe(DocumentSketchId(1), regions[0].selection(), 0.5, None);
    let token = history.begin("Disc").unwrap();
    history
        .edit(&token, |snap, ids| {
            snap.create_sketch_prism("Disc", def, ids).map(|_| ())
        })
        .unwrap();
    history.commit(&token, false).unwrap();
    let mut eval = CertifiedNamedSolidEvaluator::with_policy(&history, DOC, policy());
    let part = eval.evaluate_private_candidate(history.snapshot()).unwrap();
    let key = part
        .ordered_bodies()
        .next()
        .unwrap()
        .body_reference_key(&history, DOC)
        .unwrap()
        .to_vec();
    (history, key)
}

#[test]
fn mirror_of_counterbored_hole_exact_volume() {
    let (mut h, body_key) = disc_part();
    let mut eval = CertifiedNamedSolidEvaluator::with_policy(&h, DOC, policy());
    let part = eval.evaluate_private_candidate(h.snapshot()).unwrap();
    let solid = part.ordered_bodies().next().unwrap();
    let top_face = solid
        .face_reference_keys(&h, DOC)
        .unwrap()
        .into_iter()
        .find(|k| {
            solid
                .face_plane(&h, DOC, k)
                .is_ok_and(|fp| fp.normal()[2] > 0.99)
        })
        .expect("top face");
    let hole_def = HoleDefinition::from_recipe(HoleRecipe {
        version: 2,
        body: body_key,
        face: top_face,
        position: HolePosition::ModelPoint([
            DatumLength::Constant(1.5),
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.5),
        ]),
        diameter: DatumLength::Constant(0.4),
        extent: HoleExtent::Distance(DatumLength::Constant(0.4)),
        options: HoleOptions {
            seat: HoleSeat::Counterbore {
                diameter: DatumLength::Constant(0.8),
                depth: DatumLength::Constant(0.15),
            },
            ..Default::default()
        },
    })
    .unwrap();
    let mut hole_id = FeatureId(0);
    let token = h.begin("Hole1").unwrap();
    h.edit(&token, |snap, ids| {
        hole_id = snap.create_hole("Hole1", hole_def, ids).unwrap();
        Ok::<(), String>(())
    })
    .unwrap();
    h.commit(&token, false).unwrap();
    let vol_one_hole = eval_single_body_volume_mm3(&h);
    let hole_delta = DISC_VOL_MM3 - vol_one_hole;
    assert!(hole_delta > 10.0, "expected nonzero counterbore volume");

    let mirror_def = MirrorDefinition::new(MirrorRecipe::v1_features(
        vec![hole_id],
        [0.0; 3],
        [1.0, 0.0, 0.0],
    ))
    .unwrap();
    let token = h.begin("Mirror1").unwrap();
    h.edit(&token, |snap, ids| {
        snap.create_mirrored_features("Mirror1", mirror_def, ids)
            .map(|_| ())
    })
    .unwrap();
    h.commit(&token, false).unwrap();

    let mut eval = CertifiedNamedSolidEvaluator::with_policy(&h, DOC, policy());
    let part = eval.evaluate_private_candidate(h.snapshot()).unwrap();
    for rec in part.health() {
        assert_eq!(
            rec.status,
            FeatureEvaluationStatus::Healthy,
            "feature {:?} failed: {:?}",
            rec.feature,
            rec.status
        );
    }
    let vol = eval_single_body_volume_mm3(&h);
    assert_close(vol, DISC_VOL_MM3 - 2.0 * hole_delta, "hole->mirror");
}

#[test]
fn circular_pattern_of_solid_revolve_sector_merges_to_7x_volume() {
    let mut snapshot = DocumentSnapshot::default();
    let mut sk = rect_sketch([[0.5, 0.0], [2.0, 0.0], [2.0, 1.0], [0.5, 1.0]], 1);
    sk.add_point(SketchEntityId(20), [0.0, 0.0]).unwrap();
    sk.add_point(SketchEntityId(21), [0.0, 1.0]).unwrap();
    let axis_id = SketchEntityId(22);
    sk.add_line(axis_id, [SketchEntityId(20), SketchEntityId(21)])
        .unwrap();
    sk.set_curve_construction(&[axis_id], true).unwrap();
    snapshot
        .sketches
        .add(DocumentSketchId(1), "RotorSketch", SketchPlane::xz(), sk)
        .unwrap();
    solve(&mut snapshot);
    let mut h = new_history(snapshot);
    let regions =
        certified_sketch_regions_with_policy(h.snapshot(), DocumentSketchId(1), policy()).unwrap();
    let rev = SketchRevolveDefinition::new(
        DocumentSketchId(1),
        regions[0].selection(),
        DatumAngle::constant((360.0 / 7.0_f64).to_radians()).unwrap(),
    )
    .unwrap()
    .with_axis(axis_id)
    .unwrap();
    let mut rev_id = FeatureId(0);
    let token = h.begin("Revolve1").unwrap();
    h.edit(&token, |snap, ids| {
        rev_id = snap.create_sketch_revolve("Revolve1", rev, ids).unwrap();
        Ok::<(), String>(())
    })
    .unwrap();
    h.commit(&token, false).unwrap();
    let sector_vol = eval_single_body_volume_mm3(&h);
    let pat = CircularPatternDefinition::new(CircularPatternRecipe::v1(
        vec![rev_id],
        7,
        DatumAngle::constant(360.0_f64.to_radians()).unwrap(),
        [0.0; 3],
        [0.0, 0.0, 1.0],
        false,
        CircularPatternSpacing::Sweep,
        BTreeSet::new(),
    ))
    .unwrap();
    let token = h.begin("CircularPattern1").unwrap();
    h.edit(&token, |snap, ids| {
        snap.create_circular_feature_pattern("CircularPattern1", pat, ids)
            .map(|_| ())
    })
    .unwrap();
    h.commit(&token, false).unwrap();
    let vol = eval_single_body_volume_mm3(&h);
    assert_close(vol, 7.0 * sector_vol, "rotor 7x sector volume");
}

#[test]
fn rectangular_pattern_of_disjoint_joined_boss_creates_multiple_bodies() {
    let mut snapshot = DocumentSnapshot::default();
    let base_sk = rect_sketch([[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]], 1);
    snapshot
        .sketches
        .add(
            DocumentSketchId(1),
            "BaseSketch",
            SketchPlane::xy(),
            base_sk,
        )
        .unwrap();
    let boss_sk = rect_sketch([[0.5, -0.3], [1.5, -0.3], [1.5, 0.3], [0.5, 0.3]], 21);
    snapshot
        .sketches
        .add(
            DocumentSketchId(2),
            "BossSketch",
            SketchPlane::xy(),
            boss_sk,
        )
        .unwrap();
    solve(&mut snapshot);
    let mut h = new_history(snapshot);
    let base_reg =
        certified_sketch_regions_with_policy(h.snapshot(), DocumentSketchId(1), policy()).unwrap();
    let base_def = extrude_recipe(DocumentSketchId(1), base_reg[0].selection(), 1.0, None);
    let token = h.begin("Base").unwrap();
    h.edit(&token, |snap, ids| {
        snap.create_sketch_prism("Base", base_def, ids).map(|_| ())
    })
    .unwrap();
    h.commit(&token, false).unwrap();
    let mut eval = CertifiedNamedSolidEvaluator::with_policy(&h, DOC, policy());
    let part = eval.evaluate_private_candidate(h.snapshot()).unwrap();
    let base_key = part
        .ordered_bodies()
        .next()
        .unwrap()
        .body_reference_key(&h, DOC)
        .unwrap()
        .to_vec();
    let boss_reg =
        certified_sketch_regions_with_policy(h.snapshot(), DocumentSketchId(2), policy()).unwrap();
    let boss_def = extrude_recipe(
        DocumentSketchId(2),
        boss_reg[0].selection(),
        1.0,
        Some(base_key),
    );
    let mut boss_id = FeatureId(0);
    let token = h.begin("Boss").unwrap();
    h.edit(&token, |snap, ids| {
        boss_id = snap.create_sketch_prism("Boss", boss_def, ids).unwrap();
        Ok::<(), String>(())
    })
    .unwrap();
    h.commit(&token, false).unwrap();
    let pat = RectangularPatternDefinition::new(RectangularPatternRecipe {
        version: 1,
        sources: vec![boss_id],
        counts: [3, 1],
        steps: [[2.5, 0.0, 0.0], [0.0, 1.0, 0.0]],
        mid_plane: [false, false],
        fitted: false,
        suppressed: BTreeSet::new(),
        options: Default::default(),
    })
    .unwrap();
    let token = h.begin("RectPattern").unwrap();
    h.edit(&token, |snap, ids| {
        snap.create_rectangular_feature_pattern("RectPattern", pat, ids)
            .map(|_| ())
    })
    .unwrap();
    h.commit(&token, false).unwrap();
    let mut eval = CertifiedNamedSolidEvaluator::with_policy(&h, DOC, policy());
    let part = eval.evaluate_private_candidate(h.snapshot()).unwrap();
    assert!(
        part.ordered_bodies().count() >= 2,
        "expected >= 2 disjoint solid bodies, got {}",
        part.ordered_bodies().count()
    );
}
