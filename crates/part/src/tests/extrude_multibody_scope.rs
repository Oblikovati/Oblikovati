// SPDX-License-Identifier: GPL-2.0-only
//! Regression tests for multi-body and auto-scoped Extrude Cut/Join/Intersect (#4356).
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        FeatureId,
        mirror::MirrorRecipe,
        part::PartFeatureDefinition,
        sketch_prism::{PrismBoolean, SketchPrismDefinition, SketchPrismRecipe},
        work_geometry::DatumLength,
    },
    features::PartFeatureSlice,
};
use oblikovati_api::wire::METHOD_FEATURES_ADD;
use oblikovati_foundation::DocumentId;
use oblikovati_sketch::{DocumentSketchId, Sketch2D, SketchEntityId, SketchPlane};
use serde_json::json;

fn add_rect_sketch(
    doc: &mut PartDocument,
    name: &str,
    min: [f64; 2],
    max: [f64; 2],
) -> DocumentSketchId {
    static NEXT_BASE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    let base = NEXT_BASE.fetch_add(1, std::sync::atomic::Ordering::Relaxed) * 100;
    let mut sk = Sketch2D::default();
    let p0 = SketchEntityId(base + 1);
    let p1 = SketchEntityId(base + 2);
    let p2 = SketchEntityId(base + 3);
    let p3 = SketchEntityId(base + 4);
    sk.add_point(p0, [min[0], min[1]]).unwrap();
    sk.add_point(p1, [max[0], min[1]]).unwrap();
    sk.add_point(p2, [max[0], max[1]]).unwrap();
    sk.add_point(p3, [min[0], max[1]]).unwrap();
    sk.add_line(SketchEntityId(base + 5), [p0, p1]).unwrap();
    sk.add_line(SketchEntityId(base + 6), [p1, p2]).unwrap();
    sk.add_line(SketchEntityId(base + 7), [p2, p3]).unwrap();
    sk.add_line(SketchEntityId(base + 8), [p3, p0]).unwrap();
    doc.add_sketch(name, SketchPlane::xy(), sk).unwrap()
}

fn first_profile(
    doc: &PartDocument,
    sk: DocumentSketchId,
) -> crate::feature::sketch_prism::SketchPrismSelection {
    doc.discover_sketch_profiles(sk, crate::eval::default_part_policy())
        .unwrap()[0]
        .selection()
}

/// Build 3 disjoint 2x2x2 cm boxes (8.0 cm^3 each) along X:
/// - Solid1: x=[0,2], y=[0,2], z=[0,2]
/// - Solid2: x=[4,6], y=[0,2], z=[0,2]
/// - Solid3: x=[8,10], y=[0,2], z=[0,2]
fn three_disjoint_boxes() -> (PartDocument, PartEvaluationService, [FeatureId; 3]) {
    let mut doc = PartDocument::new(DocumentId::new(4356).unwrap(), "MultiBodyScope");
    let mut eval = PartEvaluationService::new();
    let mut ids = [FeatureId(0); 3];
    for (idx, x0) in [0.0, 4.0, 8.0].into_iter().enumerate() {
        let sk = add_rect_sketch(
            &mut doc,
            &format!("BoxSk{}", idx + 1),
            [x0, 0.0],
            [x0 + 2.0, 2.0],
        );
        let sel = first_profile(&doc, sk);
        let def = PartFeatureDefinition::extrude_new_body(sk, sel, 2.0, 0.0).unwrap();
        ids[idx] = doc.append_feature(&format!("Box{}", idx + 1), def).unwrap();
    }
    let evaluated = eval.evaluate(&mut doc).unwrap();
    assert_eq!(evaluated.evaluation().ordered_bodies().count(), 3);
    (doc, eval, ids)
}

fn sorted_solid_volumes(doc: &mut PartDocument, eval: &mut PartEvaluationService) -> Vec<f64> {
    let evaluated = eval.evaluate(doc).unwrap();
    let mut vols: Vec<f64> = evaluated
        .evaluation()
        .ordered_bodies()
        .filter(|b| !b.is_surface())
        .map(|b| {
            let key = b
                .body_reference_key(evaluated.scope(), evaluated.document_guid())
                .unwrap()
                .to_vec();
            b.physical_properties(evaluated.scope(), evaluated.document_guid(), &key)
                .unwrap()
                .geometry
                .volume
        })
        .collect();
    vols.sort_by(|a, b| a.total_cmp(b));
    vols
}

#[test]
fn auto_cut_through_two_of_three_bodies_leaves_third_untouched() {
    let (mut doc, mut eval, _ids) = three_disjoint_boxes();
    // Profile spans x=[0.5, 5.5], y=[0.5, 1.5], depth z=[0, 1.0]:
    // Cuts 1.5*1.0*1.0 = 1.5 cm^3 from Solid1 and 1.5 cm^3 from Solid2; misses Solid3.
    let sk = add_rect_sketch(&mut doc, "CutTwo", [0.5, 0.5], [5.5, 1.5]);
    let sel = first_profile(&doc, sk);
    let prism = SketchPrismDefinition::new(
        sk,
        sel,
        [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(1.0),
        ],
    )
    .unwrap()
    .with_auto_boolean(PrismBoolean::Cut)
    .unwrap();
    doc.append_feature(
        "AutoCutTwo",
        PartFeatureDefinition::SketchPrism(Box::new(prism)),
    )
    .unwrap();

    let vols = sorted_solid_volumes(&mut doc, &mut eval);
    assert_eq!(vols.len(), 3, "expected 3 solids, got {vols:?}");
    assert!((vols[0] - 6.5).abs() < 1e-3, "vols={vols:?}");
    assert!((vols[1] - 6.5).abs() < 1e-3, "vols={vols:?}");
    assert!((vols[2] - 8.0).abs() < 1e-3, "vols={vols:?}");
}

#[test]
fn auto_cut_through_all_three_bodies_cuts_all_three() {
    let (mut doc, mut eval, _ids) = three_disjoint_boxes();
    // Profile spans x=[0.5, 9.5], y=[0.5, 1.5], depth z=[0, 1.0]:
    // Cuts 1.5 cm^3 from Solid1, 2.0 cm^3 from Solid2, 1.5 cm^3 from Solid3.
    let sk = add_rect_sketch(&mut doc, "CutAll", [0.5, 0.5], [9.5, 1.5]);
    let sel = first_profile(&doc, sk);
    let prism = SketchPrismDefinition::new(
        sk,
        sel,
        [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(1.0),
        ],
    )
    .unwrap()
    .with_auto_boolean(PrismBoolean::Cut)
    .unwrap();
    doc.append_feature(
        "AutoCutAll",
        PartFeatureDefinition::SketchPrism(Box::new(prism)),
    )
    .unwrap();

    let vols = sorted_solid_volumes(&mut doc, &mut eval);
    assert_eq!(vols.len(), 3, "expected 3 solids, got {vols:?}");
    assert!((vols[0] - 6.0).abs() < 1e-3, "vols={vols:?}");
    assert!((vols[1] - 6.5).abs() < 1e-3, "vols={vols:?}");
    assert!((vols[2] - 6.5).abs() < 1e-3, "vols={vols:?}");
}

#[test]
fn explicit_target_bodies_cuts_only_listed_subset() {
    let (mut doc, mut eval, ids) = three_disjoint_boxes();
    let k1 = eval
        .evaluate(&mut doc)
        .unwrap()
        .body_reference_key(ids[0])
        .unwrap();
    let k2 = eval
        .evaluate(&mut doc)
        .unwrap()
        .body_reference_key(ids[1])
        .unwrap();

    // Profile overlaps all 3 bodies, but explicit targetBodies lists only Solid1 & Solid2.
    let sk = add_rect_sketch(&mut doc, "SubsetCut", [0.5, 0.5], [9.5, 1.5]);
    let sel = first_profile(&doc, sk);
    let prism = SketchPrismDefinition::new(
        sk,
        sel,
        [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(1.0),
        ],
    )
    .unwrap()
    .with_boolean_targets(PrismBoolean::Cut, vec![k1, k2])
    .unwrap();

    // Verify recipe round-trip preserves version 7 and additional_target_bodies.
    let recipe = prism.recipe();
    assert_eq!(recipe.version, 7);
    assert_eq!(recipe.additional_target_bodies.len(), 1);
    let restored = SketchPrismDefinition::from_recipe(&recipe).unwrap();
    assert_eq!(restored, prism);

    doc.append_feature(
        "SubsetCut",
        PartFeatureDefinition::SketchPrism(Box::new(prism)),
    )
    .unwrap();

    let vols = sorted_solid_volumes(&mut doc, &mut eval);
    assert_eq!(vols.len(), 3, "expected 3 solids, got {vols:?}");
    assert!((vols[0] - 6.0).abs() < 1e-3, "Solid2 cut by 2.0: {vols:?}");
    assert!((vols[1] - 6.5).abs() < 1e-3, "Solid1 cut by 1.5: {vols:?}");
    assert!((vols[2] - 8.0).abs() < 1e-3, "Solid3 untouched: {vols:?}");
}

#[test]
fn auto_join_bridging_two_disjoint_bodies_merges_them_and_keeps_third_separate() {
    let (mut doc, mut eval, _ids) = three_disjoint_boxes();
    // Bridge x=[1.0, 5.0], y=[0.5, 1.5], z=[0, 1.0]:
    // Connects Solid1 (x=[0,2]) and Solid2 (x=[4,6]) across the x=[2,4] gap (gap volume = 2*1*1 = 2.0 cm^3).
    // Combined volume = 8.0 + 8.0 + 2.0 = 18.0 cm^3; Solid3 stays 8.0 cm^3.
    let sk = add_rect_sketch(&mut doc, "Bridge", [1.0, 0.5], [5.0, 1.5]);
    let sel = first_profile(&doc, sk);
    let prism = SketchPrismDefinition::new(
        sk,
        sel,
        [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(1.0),
        ],
    )
    .unwrap()
    .with_auto_boolean(PrismBoolean::Join)
    .unwrap();

    let recipe = prism.recipe();
    assert_eq!(recipe.version, 7);
    assert_eq!(recipe.auto_boolean_operation, Some(PrismBoolean::Join));
    assert_eq!(SketchPrismDefinition::from_recipe(&recipe).unwrap(), prism);

    doc.append_feature(
        "AutoJoinBridge",
        PartFeatureDefinition::SketchPrism(Box::new(prism)),
    )
    .unwrap();

    let vols = sorted_solid_volumes(&mut doc, &mut eval);
    assert_eq!(
        vols.len(),
        2,
        "expected 2 solids after bridging join, got {vols:?}"
    );
    assert!((vols[0] - 8.0).abs() < 1e-3, "Solid3 untouched: {vols:?}");
    assert!(
        (vols[1] - 18.0).abs() < 1e-3,
        "Solid1+Bridge+Solid2 = 18.0: {vols:?}"
    );
}

#[test]
fn non_intersecting_auto_cut_and_malformed_wire_target_bodies_return_clear_errors() {
    let (mut doc, mut eval, _ids) = three_disjoint_boxes();
    // Profile at x=[20, 22] misses all 3 bodies.
    let miss_sk = add_rect_sketch(&mut doc, "MissSk", [20.0, 0.0], [22.0, 2.0]);
    let sel = first_profile(&doc, miss_sk);
    let miss_prism = SketchPrismDefinition::new(
        miss_sk,
        sel,
        [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(1.0),
        ],
    )
    .unwrap()
    .with_auto_boolean(PrismBoolean::Cut)
    .unwrap();
    let miss_id = doc
        .append_feature(
            "MissCut",
            PartFeatureDefinition::SketchPrism(Box::new(miss_prism)),
        )
        .unwrap();
    let evaluated = eval.evaluate(&mut doc).unwrap();
    let miss_record = evaluated
        .evaluation()
        .health()
        .iter()
        .find(|r| r.feature == miss_id)
        .expect("MissCut health record");
    let err = format!("{:?}", miss_record.status);
    assert!(
        err.contains("0 of 3"),
        "expected error with body count, got: {err}"
    );

    // Malformed wire targetBodies cases on a fresh 3-body doc.
    let (mut doc2, mut eval2, _ids2) = three_disjoint_boxes();
    let sk2 = add_rect_sketch(&mut doc2, "WireSk", [0.5, 0.5], [5.5, 1.5]);
    for bad in [
        json!({ "sketchIndex": doc2.sketches().wire_index(sk2).unwrap(), "distance": "1 cm", "operation": "cut", "targetBodies": "Solid1" }),
        json!({ "sketchIndex": doc2.sketches().wire_index(sk2).unwrap(), "distance": "1 cm", "operation": "cut", "targetBodies": [] }),
        json!({ "sketchIndex": doc2.sketches().wire_index(sk2).unwrap(), "distance": "1 cm", "operation": "cut", "targetBodies": [123] }),
        json!({ "sketchIndex": doc2.sketches().wire_index(sk2).unwrap(), "distance": "1 cm", "operation": "cut", "targetBodies": ["  "] }),
        json!({ "sketchIndex": doc2.sketches().wire_index(sk2).unwrap(), "distance": "1 cm", "operation": "cut", "targetBodies": ["Solid1", "Solid1"] }),
        json!({ "sketchIndex": doc2.sketches().wire_index(sk2).unwrap(), "distance": "1 cm", "operation": "cut", "targetBodies": ["Solid99"] }),
        json!({ "sketchIndex": doc2.sketches().wire_index(sk2).unwrap(), "distance": "1 cm", "operation": "new", "targetBodies": ["Solid1"] }),
    ] {
        let req = json!({ "kind": "extrude", "args": bad });
        assert!(
            PartFeatureSlice::dispatch_wire(
                &mut doc2,
                &mut eval2,
                METHOD_FEATURES_ADD,
                &req.to_string()
            )
            .is_err(),
            "expected error for malformed targetBodies payload: {req}"
        );
    }

    // Valid wire targetBodies by name cuts only Solid1 & Solid2.
    let valid_req = json!({
        "kind": "extrude",
        "args": {
            "sketchIndex": doc2.sketches().wire_index(sk2).unwrap(),
            "distance": "1 cm",
            "operation": "cut",
            "targetBodies": ["Solid1", "Solid2"],
        }
    });
    PartFeatureSlice::dispatch_wire(
        &mut doc2,
        &mut eval2,
        METHOD_FEATURES_ADD,
        &valid_req.to_string(),
    )
    .expect("valid targetBodies dispatch_wire");
    let vols = sorted_solid_volumes(&mut doc2, &mut eval2);
    assert_eq!(vols.len(), 3);
    assert!((vols[0] - 6.5).abs() < 1e-3);
    assert!((vols[1] - 6.5).abs() < 1e-3);
    assert!((vols[2] - 8.0).abs() < 1e-3);
}

#[test]
fn mirror_feature_referencing_multibody_cut_mirrors_across_affected_bodies() {
    let (mut doc, mut eval, _ids) = three_disjoint_boxes();
    // Cut near y=[0.2, 0.7] across Solid1 and Solid2 (leaving y=[1.3, 1.8] clear for mirror across y=1.0).
    let sk = add_rect_sketch(&mut doc, "SlotCut", [0.5, 0.2], [5.5, 0.7]);
    let sel = first_profile(&doc, sk);
    let prism = SketchPrismDefinition::new(
        sk,
        sel,
        [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(1.0),
        ],
    )
    .unwrap()
    .with_auto_boolean(PrismBoolean::Cut)
    .unwrap();
    let cut_id = doc
        .append_feature(
            "MultiCut",
            PartFeatureDefinition::SketchPrism(Box::new(prism)),
        )
        .unwrap();

    // Mirror MultiCut across plane y = 1.0 (normal [0, 1, 0]).
    let mirror = MirrorRecipe::v1_features(vec![cut_id], [0.0, 1.0, 0.0], [0.0, 1.0, 0.0]);
    let mirror_def = crate::feature::mirror::MirrorDefinition::new(mirror).unwrap();
    doc.append_feature(
        "MirrorMultiCut",
        PartFeatureDefinition::Mirror(Box::new(mirror_def)),
    )
    .unwrap();

    // Each cut removes 1.5 * 0.5 * 1.0 = 0.75 cm^3; mirrored removes another 0.75 cm^3 -> 6.5 cm^3 each.
    let vols = sorted_solid_volumes(&mut doc, &mut eval);
    assert_eq!(vols.len(), 3, "expected 3 solids, got {vols:?}");
    assert!(
        (vols[0] - 6.5).abs() < 1e-3,
        "Solid1 mirrored cut: {vols:?}"
    );
    assert!(
        (vols[1] - 6.5).abs() < 1e-3,
        "Solid2 mirrored cut: {vols:?}"
    );
    assert!((vols[2] - 8.0).abs() < 1e-3, "Solid3 untouched: {vols:?}");
}

#[test]
fn recipe_rejects_conflicting_auto_and_explicit_targets() {
    let (mut doc, mut eval, ids) = three_disjoint_boxes();
    let k1 = eval
        .evaluate(&mut doc)
        .unwrap()
        .body_reference_key(ids[0])
        .unwrap();
    let sk = add_rect_sketch(&mut doc, "BadRecipeSk", [0.5, 0.5], [1.5, 1.5]);
    let sel = first_profile(&doc, sk);
    let base = SketchPrismDefinition::new(
        sk,
        sel,
        [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(1.0),
        ],
    )
    .unwrap();
    assert!(
        base.clone()
            .with_boolean_targets(PrismBoolean::Cut, vec![])
            .is_err()
    );
    assert!(
        base.clone()
            .with_boolean_targets(PrismBoolean::Cut, vec![k1.clone(), k1.clone()])
            .is_err()
    );

    let mut bad: SketchPrismRecipe = base
        .clone()
        .with_auto_boolean(PrismBoolean::Cut)
        .unwrap()
        .recipe();
    bad.cut_target = Some(k1.clone());
    assert!(SketchPrismDefinition::from_recipe(&bad).is_err());

    let mut multi_target = base
        .with_boolean_target(PrismBoolean::Cut, k1.clone())
        .unwrap()
        .recipe();
    multi_target.join_target = Some(k1);
    let err = SketchPrismDefinition::from_recipe(&multi_target)
        .unwrap_err()
        .to_string();
    assert!(
        err.contains("cut_target") && err.contains("join_target"),
        "err={err}"
    );
}
