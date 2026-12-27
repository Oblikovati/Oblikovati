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
            hole::{HoleDefinition, HoleExtent, HoleOptions, HolePosition, HoleRecipe, HoleSeat},
            mirror::{MirrorDefinition, MirrorRecipe},
            sketch_prism::{SketchPrismDefinition, SketchPrismRecipe},
            work_geometry::DatumLength,
        },
        history::{DocumentEditHistory, DocumentSnapshot},
        identity::{DocumentGuid, RecipeIdAllocator},
        sketch::{Sketch2D, SketchEntityId, SketchPlane},
    },
};
use std::f64::consts::PI;

use super::thin_feature_and_combine::{assert_close, eval_single_body_volume_mm3, policy, solve};

const DOC: DocumentGuid = DocumentGuid::from_bytes([0x44; 16]);
const DISC_VOL_MM3: f64 = 4500.0 * PI;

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
    let mut ids = RecipeIdAllocator::default();
    let regions =
        certified_sketch_regions_with_policy(&snapshot, DocumentSketchId(1), policy()).unwrap();
    let def = SketchPrismDefinition::from_recipe(&SketchPrismRecipe {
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
    snapshot.create_sketch_prism("Disc", def, &mut ids).unwrap();
    let history = DocumentEditHistory::new(snapshot, ids);
    let mut eval = CertifiedNamedSolidEvaluator::with_policy(&history, DOC, policy());
    let part = eval.evaluate_private_candidate(history.snapshot()).unwrap();
    let key = part
        .bodies()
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
    let solid = part.bodies().next().unwrap();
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
