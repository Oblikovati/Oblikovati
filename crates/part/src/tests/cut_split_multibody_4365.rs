// SPDX-License-Identifier: GPL-2.0-only
//! Regression tests for Cut operations that split a body into multiple solids (#4365).
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        combine::{CombineDefinition, CombineOperation, CombineRecipe},
        part::{DeleteBodyDefinition, PartFeatureDefinition},
        sketch_prism::{
            PrismBoolean, SketchPrismDefinition, SketchPrismOutput, SketchPrismSelection,
        },
        thin_feature::{ThinFeatureDirection, ThinFeatureSpec},
        work_geometry::DatumLength,
    },
};
use oblikovati_foundation::DocumentId;
use oblikovati_sketch::{DocumentSketchId, Sketch2D, SketchEntityId, SketchPlane};
use std::{collections::BTreeSet, f64::consts::PI};

fn next_entity_base() -> u64 {
    static NEXT_BASE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    NEXT_BASE.fetch_add(1, std::sync::atomic::Ordering::Relaxed) * 100
}

fn add_circle_sketch(doc: &mut PartDocument, name: &str, radius_cm: f64) -> DocumentSketchId {
    let base = next_entity_base();
    let mut sk = Sketch2D::default();
    let center = SketchEntityId(base + 1);
    sk.add_point(center, [0.0, 0.0]).unwrap();
    sk.add_circle(SketchEntityId(base + 2), center, radius_cm)
        .unwrap();
    doc.add_sketch(name, SketchPlane::xy(), sk).unwrap()
}

fn add_rects_sketch(
    doc: &mut PartDocument,
    name: &str,
    rects: &[([f64; 2], [f64; 2])],
) -> DocumentSketchId {
    let mut sk = Sketch2D::default();
    for &(min, max) in rects {
        let base = next_entity_base();
        let (p0, p1, p2, p3) = (
            SketchEntityId(base + 1),
            SketchEntityId(base + 2),
            SketchEntityId(base + 3),
            SketchEntityId(base + 4),
        );
        sk.add_point(p0, [min[0], min[1]]).unwrap();
        sk.add_point(p1, [max[0], min[1]]).unwrap();
        sk.add_point(p2, [max[0], max[1]]).unwrap();
        sk.add_point(p3, [min[0], max[1]]).unwrap();
        sk.add_line(SketchEntityId(base + 5), [p0, p1]).unwrap();
        sk.add_line(SketchEntityId(base + 6), [p1, p2]).unwrap();
        sk.add_line(SketchEntityId(base + 7), [p2, p3]).unwrap();
        sk.add_line(SketchEntityId(base + 8), [p3, p0]).unwrap();
    }
    doc.add_sketch(name, SketchPlane::xy(), sk).unwrap()
}

fn all_profiles(doc: &PartDocument, sk: DocumentSketchId) -> Vec<SketchPrismSelection> {
    doc.discover_sketch_profiles(sk, crate::eval::default_part_policy())
        .unwrap()
        .into_iter()
        .map(|region| region.selection())
        .collect()
}

struct SolidSummary {
    key: Vec<u8>,
    volume_cm3: f64,
    centroid: [f64; 3],
    face_keys: BTreeSet<Vec<u8>>,
}

fn inspect_solids(doc: &mut PartDocument, eval: &mut PartEvaluationService) -> Vec<SolidSummary> {
    let evaluated = eval.evaluate(doc).unwrap();
    let scope = evaluated.scope();
    let guid = evaluated.document_guid();
    evaluated
        .evaluation()
        .ordered_bodies()
        .filter(|body| !body.is_surface())
        .map(|body| {
            let key = body.body_reference_key(scope, guid).unwrap().to_vec();
            let props = body.physical_properties(scope, guid, &key).unwrap();
            let face_keys = body
                .face_reference_keys(scope, guid)
                .unwrap()
                .into_iter()
                .collect();
            SolidSummary {
                key,
                volume_cm3: props.geometry.volume,
                centroid: props.geometry.centroid,
                face_keys,
            }
        })
        .collect()
}

fn assert_distinct_keys(solids: &[SolidSummary]) {
    let body_keys: BTreeSet<&[u8]> = solids.iter().map(|s| s.key.as_slice()).collect();
    assert_eq!(body_keys.len(), solids.len(), "body keys must be unique");
    for i in 0..solids.len() {
        assert!(!solids[i].face_keys.is_empty(), "body {i} must have faces");
        for j in (i + 1)..solids.len() {
            assert!(
                solids[i].face_keys.is_disjoint(&solids[j].face_keys),
                "face keys of body {i} and body {j} must be disjoint"
            );
        }
    }
}

#[test]
fn thin_extrude_cut_splits_disc_into_two_solids_and_supports_delete_body() {
    // Exact #4365 repro (cm internal units):
    // 1. Circle r=20 mm (2.0 cm) -> extrude 10 mm (1.0 cm) new.
    // 2. Circle r=10 mm (1.0 cm) -> extrude cut 10 mm (1.0 cm), thin 1 mm (0.1 cm) mid-plane.
    let mut doc = PartDocument::new(DocumentId::new(43651).unwrap(), "ThinCutSplit");
    let mut eval = PartEvaluationService::new();

    let sk1 = add_circle_sketch(&mut doc, "OuterDisc", 2.0);
    let sel1 = all_profiles(&doc, sk1).remove(0);
    let base_def = PartFeatureDefinition::extrude_new_body(sk1, sel1, 1.0, 0.0).unwrap();
    doc.append_feature("BaseDisc", base_def).unwrap();
    let initial = inspect_solids(&mut doc, &mut eval);
    assert_eq!(initial.len(), 1);

    let sk2 = add_circle_sketch(&mut doc, "RingCut", 1.0);
    let sel2 = all_profiles(&doc, sk2).remove(0);
    let cut = SketchPrismDefinition::new(
        sk2,
        sel2,
        [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(1.0),
        ],
    )
    .unwrap()
    .with_boolean_target(PrismBoolean::Cut, initial[0].key.clone())
    .unwrap()
    .with_thin_feature(Some(ThinFeatureSpec {
        thickness: DatumLength::Constant(0.1),
        direction: ThinFeatureDirection::MidPlane,
        thickness2: None,
    }))
    .unwrap();
    doc.append_feature(
        "ThinRingCut",
        PartFeatureDefinition::SketchPrism(Box::new(cut)),
    )
    .unwrap();

    let after = inspect_solids(&mut doc, &mut eval);
    assert_eq!(after.len(), 2, "annular thin cut must produce 2 solids");
    assert_distinct_keys(&after);

    let expected_outer = PI * (2.0_f64.powi(2) - 1.05_f64.powi(2)) * 1.0;
    let expected_inner = PI * 0.95_f64.powi(2) * 1.0;
    assert!(
        (after[0].volume_cm3 - expected_outer).abs() < 1e-3,
        "outer volume={} expected={expected_outer}",
        after[0].volume_cm3
    );
    assert!(
        (after[1].volume_cm3 - expected_inner).abs() < 1e-3,
        "inner volume={} expected={expected_inner}",
        after[1].volume_cm3
    );

    // Downstream DeleteBody on the inner disc leaves only the outer ring intact.
    let delete = DeleteBodyDefinition::new(after[1].key.clone()).unwrap();
    doc.append_feature("DeleteInner", PartFeatureDefinition::DeleteBody(delete))
        .unwrap();
    let remaining = inspect_solids(&mut doc, &mut eval);
    assert_eq!(remaining.len(), 1);
    assert!((remaining[0].volume_cm3 - expected_outer).abs() < 1e-3);
}

#[test]
fn multiprofile_cut_splits_bar_into_three_solids_with_deterministic_order() {
    let mut doc = PartDocument::new(DocumentId::new(43652).unwrap(), "ThreePieceSplit");
    let mut eval = PartEvaluationService::new();

    let sk_bar = add_rects_sketch(&mut doc, "Bar", &[([0.0, 0.0], [6.0, 2.0])]);
    let sel_bar = all_profiles(&doc, sk_bar).remove(0);
    doc.append_feature(
        "Bar",
        PartFeatureDefinition::extrude_new_body(sk_bar, sel_bar, 1.0, 0.0).unwrap(),
    )
    .unwrap();
    let initial = inspect_solids(&mut doc, &mut eval);
    assert_eq!(initial.len(), 1);

    let sk_slots = add_rects_sketch(
        &mut doc,
        "TwoSlots",
        &[([1.5, -0.5], [2.0, 2.5]), ([4.0, -0.5], [4.5, 2.5])],
    );
    let mut profiles = all_profiles(&doc, sk_slots);
    assert_eq!(profiles.len(), 2);
    let first = profiles.remove(0);
    let second = SketchPrismOutput {
        slot: 1,
        selection: profiles.remove(0),
    };
    let cut = SketchPrismDefinition::new(
        sk_slots,
        first,
        [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(1.0),
        ],
    )
    .unwrap()
    .with_additional_outputs(vec![second])
    .unwrap()
    .with_boolean_target(PrismBoolean::Cut, initial[0].key.clone())
    .unwrap();
    doc.append_feature(
        "TwoSlotCut",
        PartFeatureDefinition::SketchPrism(Box::new(cut)),
    )
    .unwrap();

    let pieces = inspect_solids(&mut doc, &mut eval);
    assert_eq!(pieces.len(), 3, "two through-slots must produce 3 solids");
    assert_distinct_keys(&pieces);
    // Ordered descending by volume, tie-broken by centroid X ascending:
    // middle (vol=4.0, cx=3.0), left (vol=3.0, cx=0.75), right (vol=3.0, cx=5.25).
    assert!((pieces[0].volume_cm3 - 4.0).abs() < 1e-3);
    assert!((pieces[1].volume_cm3 - 3.0).abs() < 1e-3);
    assert!((pieces[2].volume_cm3 - 3.0).abs() < 1e-3);
    assert!(pieces[1].centroid[0] < pieces[2].centroid[0]);
}

#[test]
fn disconnected_join_is_still_refused_with_expected_exactly_one() {
    let mut doc = PartDocument::new(DocumentId::new(43653).unwrap(), "DisconnectedJoin");
    let mut eval = PartEvaluationService::new();

    let sk1 = add_rects_sketch(&mut doc, "Box1", &[([0.0, 0.0], [2.0, 2.0])]);
    let sel1 = all_profiles(&doc, sk1).remove(0);
    doc.append_feature(
        "Box1",
        PartFeatureDefinition::extrude_new_body(sk1, sel1, 2.0, 0.0).unwrap(),
    )
    .unwrap();
    let initial = inspect_solids(&mut doc, &mut eval);

    let sk2 = add_rects_sketch(&mut doc, "Detached", &[([5.0, 0.0], [7.0, 2.0])]);
    let sel2 = all_profiles(&doc, sk2).remove(0);
    let join = SketchPrismDefinition::new(
        sk2,
        sel2,
        [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(2.0),
        ],
    )
    .unwrap()
    .with_boolean_target(PrismBoolean::Join, initial[0].key.clone())
    .unwrap();
    doc.append_feature(
        "DetachedJoin",
        PartFeatureDefinition::SketchPrism(Box::new(join)),
    )
    .unwrap();

    let evaluated = eval.evaluate(&mut doc).unwrap();
    let health = evaluated.evaluation().health();
    let failed = health.last().unwrap();
    let detail = format!("{failed:?}");
    assert!(
        detail.contains("expected exactly one"),
        "disconnected Join must still fail with 'expected exactly one', got: {detail}"
    );
}

#[test]
fn combine_cut_splits_bar_into_two_solids() {
    let mut doc = PartDocument::new(DocumentId::new(43654).unwrap(), "CombineCutSplit");
    let mut eval = PartEvaluationService::new();

    let sk_bar = add_rects_sketch(&mut doc, "Bar", &[([0.0, 0.0], [6.0, 2.0])]);
    let sel_bar = all_profiles(&doc, sk_bar).remove(0);
    doc.append_feature(
        "Bar",
        PartFeatureDefinition::extrude_new_body(sk_bar, sel_bar, 1.0, 0.0).unwrap(),
    )
    .unwrap();

    let sk_cutter = add_rects_sketch(&mut doc, "Cutter", &[([2.5, -0.5], [3.5, 2.5])]);
    let sel_cutter = all_profiles(&doc, sk_cutter).remove(0);
    doc.append_feature(
        "Cutter",
        PartFeatureDefinition::extrude_new_body(sk_cutter, sel_cutter, 1.0, 0.0).unwrap(),
    )
    .unwrap();

    let before = inspect_solids(&mut doc, &mut eval);
    assert_eq!(before.len(), 2);
    let combine = CombineDefinition::from_recipe(CombineRecipe {
        version: 1,
        base_body: before[0].key.clone(),
        tool_bodies: vec![before[1].key.clone()],
        operation: CombineOperation::Cut,
        keep_toolbodies: false,
    })
    .unwrap();
    doc.append_feature(
        "CombineCut",
        PartFeatureDefinition::Combine(Box::new(combine)),
    )
    .unwrap();

    let after = inspect_solids(&mut doc, &mut eval);
    assert_eq!(after.len(), 2, "combine cut must produce 2 split solids");
    assert_distinct_keys(&after);
    assert!((after[0].volume_cm3 - 5.0).abs() < 1e-3);
    assert!((after[1].volume_cm3 - 5.0).abs() < 1e-3);
}
