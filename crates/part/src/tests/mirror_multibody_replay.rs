// SPDX-License-Identifier: GPL-2.0-only
//! Regression tests for multi-body solid mirror (#4351).
#[allow(unused_imports)]
use crate::tests::harness::TestSnapshotExt as _;
use crate::tests::harness::{
    document_snapshot,
    oblikovati_martensite::{CertifiedNamedSolidEvaluator, PrismResolution, PrismResolutionPolicy},
    oblikovati_model::{
        document_sketch::DocumentSketchId,
        feature::{
            FeatureEvaluationStatus,
            mirror::{
                MirrorComputeMethod, MirrorDefinition, MirrorMode, MirrorRecipe,
                MirrorSolidOperation,
            },
            sketch_prism::{
                SketchDirectedCurve, SketchPrismDefinition, SketchPrismRecipe, SketchPrismSelection,
            },
            work_geometry::DatumLength,
        },
        history::{DocumentEditHistory, DocumentSnapshot},
        identity::{DocumentGuid, RecipeIdAllocator},
        sketch::{Sketch2D, SketchEntityId, SketchPlane},
    },
};
use std::f64::consts::PI;

const DOC: &str = "11111111-2222-3333-4444-555555555555";

fn resolution() -> PrismResolutionPolicy {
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

fn eval_doc(
    history: &DocumentEditHistory,
    doc: DocumentGuid,
) -> crate::tests::harness::oblikovati_model::feature::part::PartFeatureEvaluation<
    crate::tests::harness::oblikovati_martensite::NamedSolid,
    crate::tests::harness::oblikovati_martensite::EvaluationFailure,
> {
    let mut backend =
        CertifiedNamedSolidEvaluator::with_optional_policy(history, doc, Some(resolution()));
    backend
        .evaluate_private_candidate(history.snapshot())
        .unwrap()
}

fn solve(snapshot: &mut DocumentSnapshot) {
    let solved = snapshot.solve_document_sketches(Default::default(), || false);
    snapshot.sketches = solved.candidate;
}

fn add_cylinder_sketch(
    snapshot: &mut DocumentSnapshot,
    sketch_id: u64,
    center: [f64; 2],
    radius: f64,
) -> SketchPrismSelection {
    let mut sketch = Sketch2D::default();
    let base = sketch_id * 100;
    let c_id = SketchEntityId(base + 1);
    let circle_id = SketchEntityId(base + 2);
    sketch.add_point(c_id, center).unwrap();
    sketch.add_circle(circle_id, c_id, radius).unwrap();
    snapshot
        .sketches
        .add(
            DocumentSketchId(sketch_id),
            &format!("Sketch{sketch_id}"),
            SketchPlane::xy(),
            sketch,
        )
        .unwrap();
    SketchPrismSelection {
        outer: vec![SketchDirectedCurve {
            curve: circle_id,
            reversed: false,
        }],
        holes: Vec::new(),
    }
}

fn build_cylinders_part(centers: &[[f64; 2]], radius: f64, height: f64) -> DocumentEditHistory {
    let mut snapshot = document_snapshot::empty_snapshot();
    let mut selections = Vec::with_capacity(centers.len());
    for (idx, &center) in centers.iter().enumerate() {
        let sk_id = (idx + 1) as u64;
        selections.push((
            sk_id,
            add_cylinder_sketch(&mut snapshot, sk_id, center, radius),
        ));
    }
    solve(&mut snapshot);
    let mut history = DocumentEditHistory::new(
        snapshot,
        RecipeIdAllocator::restore(Some(500), &[1]).unwrap(),
    )
    .unwrap();
    for (idx, (sk_id, selection)) in selections.into_iter().enumerate() {
        let prism = SketchPrismDefinition::from_recipe(&SketchPrismRecipe {
            end_faces: crate::feature::sketch_prism::EndFaceUse::default(),
            version: 1,
            sketch: DocumentSketchId(sk_id),
            selection,
            additional_outputs: Vec::new(),
            displacement: [
                DatumLength::Constant(0.0),
                DatumLength::Constant(0.0),
                DatumLength::Constant(height),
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
        let name = format!("Extrude{}", idx + 1);
        let tok = history.begin(&name).unwrap();
        history
            .edit(&tok, |snap, ids| {
                snap.create_sketch_prism(&name, prism.clone(), ids)
            })
            .unwrap();
        history.commit(&tok, false).unwrap();
    }
    history
}

fn apply_all_bodies_mirror(
    history: &mut DocumentEditHistory,
    doc: DocumentGuid,
    origin: [f64; 3],
    normal: [f64; 3],
    operation: MirrorSolidOperation,
    remove_original: bool,
) {
    let before = eval_doc(history, doc);
    let mut keys: Vec<Vec<u8>> = before
        .ordered_bodies()
        .filter(|b| !b.is_surface())
        .map(|b| b.body_reference_key(history, doc).unwrap().to_vec())
        .collect();
    let primary = keys.remove(0);
    let def = MirrorDefinition::new(MirrorRecipe {
        version: 2,
        sources: Vec::new(),
        origin,
        normal,
        mode: MirrorMode::Solid,
        target_body: Some(primary),
        additional_target_bodies: keys,
        remove_original,
        solid_operation: operation,
        compute_method: MirrorComputeMethod::Identical,
        included_surfaces: Vec::new(),
        plane_ref: None,
    })
    .unwrap();
    let tok = history.begin("Mirror1").unwrap();
    history
        .edit(&tok, |snap, ids| {
            snap.create_mirrored_features("Mirror1", def.clone(), ids)
        })
        .unwrap();
    history.commit(&tok, false).unwrap();
}

#[test]
fn multibody_solid_mirror_mirrors_every_cylinder_in_join_new_solid_and_remove_original() {
    let doc: DocumentGuid = DOC.parse().unwrap();
    let r = 0.3;
    let h = 0.5;
    let single_cyl_vol = PI * r * r * h;

    for (count, centers) in [
        (1usize, vec![[0.0, 0.0]]),
        (2usize, vec![[0.0, 0.0], [1.0, 0.0]]),
        (3usize, vec![[0.0, 0.0], [1.0, 0.0], [2.0, 0.0]]),
    ] {
        let mut history = build_cylinders_part(&centers, r, h);
        apply_all_bodies_mirror(
            &mut history,
            doc,
            [0.0; 3],
            [0.0, 0.0, 1.0],
            MirrorSolidOperation::Join,
            false,
        );
        let eval = eval_doc(&history, doc);
        assert!(
            eval.health()
                .iter()
                .all(|rec| rec.status == FeatureEvaluationStatus::Healthy),
            "count={count} health={:?}",
            eval.health()
        );
        let solids: Vec<_> = eval.ordered_bodies().filter(|b| !b.is_surface()).collect();
        assert_eq!(solids.len(), count, "Join should keep {count} bodies");
        let total_vol: f64 = solids
            .iter()
            .map(|b| b.volume(&history, doc).unwrap())
            .sum();
        let expected = 2.0 * (count as f64) * single_cyl_vol;
        assert!(
            (total_vol - expected).abs() < 1e-4,
            "count={count}: expected total volume {expected:.5}, got {total_vol:.5}"
        );
    }

    // 2 cylinders NewSolid => 4 bodies total, doubled total volume.
    let mut history_new = build_cylinders_part(&[[0.0, 0.0], [1.0, 0.0]], r, h);
    apply_all_bodies_mirror(
        &mut history_new,
        doc,
        [0.0; 3],
        [0.0, 0.0, 1.0],
        MirrorSolidOperation::NewSolid,
        false,
    );
    let eval_new = eval_doc(&history_new, doc);
    assert!(
        eval_new
            .health()
            .iter()
            .all(|rec| rec.status == FeatureEvaluationStatus::Healthy)
    );
    let new_solids: Vec<_> = eval_new
        .ordered_bodies()
        .filter(|b| !b.is_surface())
        .collect();
    assert_eq!(new_solids.len(), 4);
    let new_vol: f64 = new_solids
        .iter()
        .map(|b| b.volume(&history_new, doc).unwrap())
        .sum();
    assert!((new_vol - 4.0 * single_cyl_vol).abs() < 1e-4);
    let orig_faces: std::collections::BTreeSet<Vec<u8>> = new_solids[..2]
        .iter()
        .flat_map(|b| b.face_reference_keys(&history_new, doc).unwrap())
        .collect();
    for mirrored in &new_solids[2..] {
        for key in mirrored.face_reference_keys(&history_new, doc).unwrap() {
            let derived = crate::identity::DerivedReferenceName::decode(&key)
                .expect("mirrored NewSolid face must derive from source face provenance");
            assert!(derived.parents().iter().any(|p| orig_faces.contains(p)));
        }
    }

    // 2 cylinders remove_original => 2 bodies total, original volume, all centroids at z <= 0.
    let mut history_rm = build_cylinders_part(&[[0.0, 0.0], [1.0, 0.0]], r, h);
    apply_all_bodies_mirror(
        &mut history_rm,
        doc,
        [0.0; 3],
        [0.0, 0.0, 1.0],
        MirrorSolidOperation::NewSolid,
        true,
    );
    let eval_rm = eval_doc(&history_rm, doc);
    assert!(
        eval_rm
            .health()
            .iter()
            .all(|rec| rec.status == FeatureEvaluationStatus::Healthy)
    );
    let rm_solids: Vec<_> = eval_rm
        .ordered_bodies()
        .filter(|b| !b.is_surface())
        .collect();
    assert_eq!(rm_solids.len(), 2);
    let rm_vol: f64 = rm_solids
        .iter()
        .map(|b| b.volume(&history_rm, doc).unwrap())
        .sum();
    assert!((rm_vol - 2.0 * single_cyl_vol).abs() < 1e-4);
    for body in &rm_solids {
        let key = body.body_reference_key(&history_rm, doc).unwrap();
        let center = body.body_bounds_center(&history_rm, doc, key).unwrap();
        assert!(center[2] < 0.0, "expected reflected z < 0, got {center:?}");
    }
}

#[test]
fn canonical_wire_add_mirror_mirrors_all_active_solids_when_body_keys_omitted() {
    use oblikovati_api::wire::METHOD_FEATURES_ADD;
    use oblikovati_foundation::DocumentId;

    let mut doc =
        crate::document::PartDocument::new(DocumentId::new(1).unwrap(), "MultibodyMirrorWire");
    let mut eval = crate::eval::PartEvaluationService::new();
    for (idx, cx) in [0.0f64, 1.0].into_iter().enumerate() {
        let mut sk = Sketch2D::default();
        let base = (idx as u64 + 1) * 10;
        sk.add_point(SketchEntityId(base + 1), [cx, 0.0]).unwrap();
        sk.add_circle(SketchEntityId(base + 2), SketchEntityId(base + 1), 0.3)
            .unwrap();
        let sk_name = format!("Sk{}", idx + 1);
        let sk_id = doc.add_sketch(&sk_name, SketchPlane::xy(), sk).unwrap();
        let req = serde_json::json!({
            "kind": "extrude",
            "args": {
                "sketchIndex": doc.sketches().wire_index(sk_id).unwrap(),
                "profileIndex": 0,
                "distance": 0.5,
                "operation": "new",
            }
        });
        crate::features::PartFeatureSlice::dispatch_wire(
            &mut doc,
            &mut eval,
            METHOD_FEATURES_ADD,
            &req.to_string(),
        )
        .unwrap();
    }
    let mirror_req = serde_json::json!({
        "kind": "mirror",
        "args": {
            "mode": "body",
            "operation": "join",
            "origin": [0.0, 0.0, 0.0],
            "normal": [0.0, 0.0, 1.0],
        }
    });
    crate::features::PartFeatureSlice::dispatch_wire(
        &mut doc,
        &mut eval,
        METHOD_FEATURES_ADD,
        &mirror_req.to_string(),
    )
    .unwrap();
    let evaluated = eval.evaluate(&mut doc).unwrap();
    let vols = evaluated.all_body_volumes().unwrap();
    assert_eq!(vols.len(), 2, "expected 2 joined mirrored cylinders");
    let total: f64 = vols.iter().map(|(_, _, v)| *v).sum();
    let expected = 4.0 * PI * 0.3 * 0.3 * 0.5;
    assert!(
        (total - expected).abs() < 1e-4,
        "expected {expected:.5} cm^3, got {total:.5}"
    );
}

fn build_wire_two_cylinder_doc() -> (
    crate::document::PartDocument,
    crate::eval::PartEvaluationService,
) {
    use oblikovati_api::wire::METHOD_FEATURES_ADD;
    use oblikovati_foundation::DocumentId;

    let mut doc =
        crate::document::PartDocument::new(DocumentId::new(2).unwrap(), "MirrorWireValidation");
    let mut eval = crate::eval::PartEvaluationService::new();
    for (idx, cx) in [1.0f64, 3.0].into_iter().enumerate() {
        let mut sk = Sketch2D::default();
        let base = (idx as u64 + 1) * 10;
        sk.add_point(SketchEntityId(base + 1), [cx, 0.0]).unwrap();
        sk.add_circle(SketchEntityId(base + 2), SketchEntityId(base + 1), 0.3)
            .unwrap();
        let sk_id = doc
            .add_sketch(&format!("Sk{}", idx + 1), SketchPlane::xy(), sk)
            .unwrap();
        let req = serde_json::json!({
            "kind": "extrude",
            "args": { "sketchIndex": doc.sketches().wire_index(sk_id).unwrap(), "profileIndex": 0, "distance": 0.5, "operation": "new" }
        });
        crate::features::PartFeatureSlice::dispatch_wire(
            &mut doc,
            &mut eval,
            METHOD_FEATURES_ADD,
            &req.to_string(),
        )
        .unwrap();
    }
    (doc, eval)
}

#[test]
fn wire_add_mirror_handles_features_mode_and_validates_mode_and_body_keys() {
    use crate::feature::part::PartFeatureDefinition;
    use oblikovati_api::wire::METHOD_FEATURES_ADD;

    // 1. Invalid mode must be rejected with offending value.
    let (mut doc, mut eval) = build_wire_two_cylinder_doc();
    let bad_mode = serde_json::json!({
        "kind": "mirror",
        "args": { "mode": "bogus", "origin": [0.0, 0.0, 0.0], "normal": [1.0, 0.0, 0.0] }
    });
    let err = crate::features::PartFeatureSlice::dispatch_wire(
        &mut doc,
        &mut eval,
        METHOD_FEATURES_ADD,
        &bad_mode.to_string(),
    )
    .unwrap_err()
    .to_string();
    assert!(err.contains("bogus"), "expected offending mode in {err}");

    // 2. Non-array or empty bodyKeys must be rejected (never fall through to all bodies).
    for bad_keys in [
        serde_json::json!("not-an-array"),
        serde_json::json!([]),
        serde_json::json!([42]),
    ] {
        let req = serde_json::json!({
            "kind": "mirror",
            "args": {
                "mode": "body",
                "bodyKeys": bad_keys,
                "origin": [0.0, 0.0, 0.0],
                "normal": [1.0, 0.0, 0.0],
            }
        });
        let res = crate::features::PartFeatureSlice::dispatch_wire(
            &mut doc,
            &mut eval,
            METHOD_FEATURES_ADD,
            &req.to_string(),
        );
        assert!(res.is_err(), "bad bodyKeys {bad_keys} must fail");
    }

    // 3. Features mode resolves sourceFeatures by name and builds MirrorMode::Features.
    let first = doc.features().features()[0].clone();
    let feat_req = serde_json::json!({
        "kind": "mirror",
        "args": {
            "mode": "features",
            "sourceFeatures": [first.name()],
            "origin": [0.0, 0.0, 0.0],
            "normal": [1.0, 0.0, 0.0],
        }
    });
    crate::features::PartFeatureSlice::dispatch_wire(
        &mut doc,
        &mut eval,
        METHOD_FEATURES_ADD,
        &feat_req.to_string(),
    )
    .unwrap();
    let added = doc.features().features().last().unwrap();
    let PartFeatureDefinition::Mirror(mirror_def) = added.definition() else {
        panic!("expected Mirror definition");
    };
    assert_eq!(mirror_def.mode(), MirrorMode::Features);
    assert_eq!(mirror_def.recipe().sources, vec![first.id()]);

    // 4. Explicit null bodyKey / bodyFeature is ignored and falls through to all active solids.
    let (mut doc2, mut eval2) = build_wire_two_cylinder_doc();
    let null_key_req = serde_json::json!({
        "kind": "mirror",
        "args": {
            "mode": "body",
            "bodyKey": null,
            "bodyFeature": null,
            "operation": "join",
            "origin": [0.0, 0.0, 0.0],
            "normal": [0.0, 0.0, 1.0],
        }
    });
    crate::features::PartFeatureSlice::dispatch_wire(
        &mut doc2,
        &mut eval2,
        METHOD_FEATURES_ADD,
        &null_key_req.to_string(),
    )
    .unwrap();
    let ev2 = eval2.evaluate(&mut doc2).unwrap();
    let vols = ev2.all_body_volumes().unwrap();
    assert_eq!(
        vols.len(),
        2,
        "expected both solids mirrored with null bodyKey"
    );
    let total: f64 = vols.iter().map(|(_, _, v)| *v).sum();
    let expected = 4.0 * PI * 0.3 * 0.3 * 0.5;
    assert!(
        (total - expected).abs() < 1e-4,
        "expected {expected:.5}, got {total:.5}"
    );
}
