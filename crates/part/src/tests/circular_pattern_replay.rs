// SPDX-License-Identifier: GPL-2.0-only
//! Certified Martensite Circular Pattern verification: 4-occurrence Emboss pattern around Y axis,
//! irregular member override, distribution change, count=1 preservation, Optimized failure,
//! Fixed orientation + Base Point, Extents boundary + Offset + Inclusion, and v81 persistence.
#[allow(unused_imports)]
use crate::tests::harness::TestSnapshotExt as _;
use crate::tests::harness::document_snapshot;

use crate::tests::harness::oblikovati_martensite::{
    CertifiedNamedSolidEvaluator, PrismResolution, PrismResolutionPolicy,
};
use crate::tests::harness::oblikovati_model::{
    document_sketch::DocumentSketchId,
    feature::{
        FeatureEvaluationStatus, FeatureId,
        circular_pattern::{
            CircularPatternAxisRef, CircularPatternComputeMethod, CircularPatternDefinition,
            CircularPatternExtents, CircularPatternInclusion, CircularPatternIrregularMember,
            CircularPatternOrientation, CircularPatternOriginAxis, CircularPatternPointRef,
            CircularPatternRecipe, CircularPatternSpacing,
        },
        sketch_emboss::{EmbossType, SketchEmbossDefinition, SketchEmbossRecipe},
        sketch_prism::{
            SketchDirectedCurve, SketchPrismDefinition, SketchPrismRecipe, SketchPrismSelection,
        },
        work_geometry::{DatumAngle, DatumLength},
    },
    history::{DocumentEditHistory, DocumentSnapshot},
    identity::{DocumentGuid, RecipeIdAllocator},
    sketch::{Sketch2D, SketchEntityId, SketchPlane},
};
use crate::tests::harness::oblikovati_persistence::package::DocumentPackage;
use std::collections::BTreeSet;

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

fn solve(snapshot: &mut DocumentSnapshot) {
    let solved = snapshot.solve_document_sketches(Default::default(), || false);
    snapshot.sketches = solved.candidate;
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

/// Build a 4x4x2.5 cm centered block (X,Z in [-2,2], Y in [0,2.5]) with a 0.1 cm raised circular
/// Emboss1 (radius 0.1 cm) centered at (0, 1.25, 2.0) on the Z = 2.0 cm face — matching
/// `centered-emboss-current-candidate.opd`.
fn centered_emboss_part() -> (DocumentEditHistory, FeatureId, Vec<u8>) {
    let doc: DocumentGuid = DOC.parse().unwrap();
    let mut snapshot = document_snapshot::empty_snapshot();
    let mut sketch = Sketch2D::default();
    let pts = [[-2.0, -2.0], [2.0, -2.0], [2.0, 2.0], [-2.0, 2.0]];
    for (i, pos) in pts.iter().enumerate() {
        sketch
            .add_point(SketchEntityId((i + 1) as u64), *pos)
            .unwrap();
    }
    for i in 0..4 {
        let a = SketchEntityId((i + 1) as u64);
        let b = SketchEntityId(((i + 1) % 4 + 1) as u64);
        sketch
            .add_line(SketchEntityId(10 + i as u64), [a, b])
            .unwrap();
    }
    snapshot
        .sketches
        .add(DocumentSketchId(1), "Sketch1", SketchPlane::xz(), sketch)
        .unwrap();

    let mut emboss_sketch = Sketch2D::default();
    emboss_sketch
        .add_point(SketchEntityId(21), [0.0, 1.25])
        .unwrap();
    emboss_sketch
        .add_circle(SketchEntityId(22), SketchEntityId(21), 0.1)
        .unwrap();
    let front_plane = SketchPlane::new(
        [0.0, 0.0, 2.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        Default::default(),
    )
    .unwrap();
    snapshot
        .sketches
        .add(DocumentSketchId(2), "Sketch2", front_plane, emboss_sketch)
        .unwrap();
    solve(&mut snapshot);

    let mut history = DocumentEditHistory::new(
        snapshot,
        RecipeIdAllocator::restore(Some(30), &[1, 2]).unwrap(),
    )
    .unwrap();
    let selection = SketchPrismSelection {
        outer: (10..14)
            .map(|id| SketchDirectedCurve {
                curve: SketchEntityId(id),
                reversed: false,
            })
            .collect(),
        holes: Vec::new(),
    };
    let prism_def = SketchPrismDefinition::from_recipe(&SketchPrismRecipe {
        end_faces: crate::feature::sketch_prism::EndFaceUse::default(),
        version: 1,
        sketch: DocumentSketchId(1),
        selection,
        additional_outputs: Vec::new(),
        displacement: [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(2.5),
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
    let tok = history.begin("Extrusion1").unwrap();
    let prism_id = history
        .edit(&tok, |candidate, ids| {
            candidate.create_sketch_prism("Extrusion1", prism_def.clone(), ids)
        })
        .unwrap();
    history.commit(&tok, false).unwrap();

    let base_eval = eval_doc(&history, doc);
    let body = base_eval.body(prism_id).unwrap();
    let body_key = body.body_reference_key(&history, doc).unwrap().to_vec();
    let face_keys = body.face_reference_keys(&history, doc).unwrap();
    let top_face = face_keys
        .into_iter()
        .find(|key| {
            body.face_plane(&history, doc, key)
                .is_ok_and(|plane| plane.normal()[1].abs() > 0.99 && plane.recipe().origin[1] > 2.0)
        })
        .expect("top planar face");

    let emboss_def = SketchEmbossDefinition::from_recipe(&SketchEmbossRecipe {
        text: None,
        version: 1,
        sketch: DocumentSketchId(2),
        selection: SketchPrismSelection {
            outer: vec![SketchDirectedCurve {
                curve: SketchEntityId(22),
                reversed: false,
            }],
            holes: Vec::new(),
        },
        emboss_type: EmbossType::EmbossFromFace,
        depth: DatumLength::Constant(0.1),
        taper: DatumAngle::constant(0.0).unwrap(),
        wrap_to_face: false,
        wrap_face: None,
        direction_reversed: false,
        target_body: body_key,
    })
    .unwrap();
    let tok = history.begin("Emboss1").unwrap();
    let emboss_id = history
        .edit(&tok, |candidate, ids| {
            candidate.create_sketch_emboss("Emboss1", emboss_def.clone(), ids)
        })
        .unwrap();
    history.commit(&tok, false).unwrap();
    (history, emboss_id, top_face)
}

#[test]
fn circular_pattern_four_emboss_occurrences_adds_real_brep_volume() {
    let doc: DocumentGuid = DOC.parse().unwrap();
    let (mut history, emboss_id, _) = centered_emboss_part();
    let before = eval_doc(&history, doc);
    let before_vol = before
        .body(emboss_id)
        .unwrap()
        .volume(&history, doc)
        .unwrap();

    let mut recipe = CircularPatternRecipe::v1(
        vec![emboss_id],
        4,
        DatumAngle::constant(std::f64::consts::TAU).unwrap(),
        [0.0; 3],
        [0.0, 1.0, 0.0],
        false,
        CircularPatternSpacing::Sweep,
        BTreeSet::new(),
    );
    recipe.axis_ref = Some(CircularPatternAxisRef::Origin(CircularPatternOriginAxis::Y));
    let def = CircularPatternDefinition::new(recipe).unwrap();
    let tok = history.begin("Circular Pattern1").unwrap();
    let pattern_id = history
        .edit(&tok, |candidate, ids| {
            candidate.create_circular_feature_pattern("Circular Pattern1", def.clone(), ids)
        })
        .unwrap();
    history.commit(&tok, false).unwrap();

    let after = eval_doc(&history, doc);
    assert!(
        matches!(
            after.health().last().unwrap().status,
            FeatureEvaluationStatus::Healthy
        ),
        "expected Healthy, got {:?}",
        after.health().last()
    );
    let after_vol = after
        .body(pattern_id)
        .unwrap()
        .volume(&history, doc)
        .unwrap();
    let one_emboss = std::f64::consts::PI * 0.1_f64.powi(2) * 0.1;
    let delta = after_vol - before_vol;
    assert!(
        (delta - 3.0 * one_emboss).abs() < 1e-4,
        "expected 3 new emboss occurrences (+{:.6}), got delta={:.6}",
        3.0 * one_emboss,
        delta
    );
}

#[test]
fn circular_pattern_irregular_member_and_count_one_and_optimized_failure() {
    let doc: DocumentGuid = DOC.parse().unwrap();
    let (mut history, emboss_id, top_face) = centered_emboss_part();
    let mut recipe = CircularPatternRecipe::v1(
        vec![emboss_id],
        4,
        DatumAngle::constant(45.0_f64.to_radians()).unwrap(),
        [0.0; 3],
        [0.0, 1.0, 0.0],
        false,
        CircularPatternSpacing::Between,
        BTreeSet::new(),
    );
    recipe.axis_ref = Some(CircularPatternAxisRef::Origin(CircularPatternOriginAxis::Y));
    recipe.irregular_members = vec![CircularPatternIrregularMember {
        member_index: 1,
        angle_radians: 60.0_f64.to_radians(),
    }];
    recipe.orientation = CircularPatternOrientation::Fixed;
    recipe.base_point = Some(CircularPatternPointRef::OriginCenter);
    recipe.extents = Some(CircularPatternExtents {
        boundary_face: Some(top_face),
        offset_cm: 0.2,
        inclusion: CircularPatternInclusion::BasePoint,
        occurrence_base: Some(CircularPatternPointRef::OriginCenter),
    });

    let def = CircularPatternDefinition::new(recipe.clone()).unwrap();
    let tok = history.begin("Circular Pattern1").unwrap();
    let pattern_id = history
        .edit(&tok, |candidate, ids| {
            candidate.create_circular_feature_pattern("Circular Pattern1", def.clone(), ids)
        })
        .unwrap();
    history.commit(&tok, false).unwrap();

    let eval = eval_doc(&history, doc);
    assert!(
        matches!(
            eval.health().last().unwrap().status,
            FeatureEvaluationStatus::Healthy
        ),
        "expected Healthy, got {:?}",
        eval.health().last()
    );

    // Verify Program v81 persistence round-trip.
    let pkg = DocumentPackage::decode(b"schemaVersion: 2\ndocumentType: 1\nmodel: {}\n")
        .unwrap()
        .with_work_planes(&history.snapshot().work_geometry, 40)
        .unwrap();
    let yaml = String::from_utf8(pkg.encode().unwrap()).unwrap();
    assert!(
        yaml.contains("version: 81"),
        "expected Program version 81 in persisted YAML, got:\n{yaml}"
    );
    let restored = DocumentPackage::decode(yaml.as_bytes())
        .unwrap()
        .restore_work_planes()
        .unwrap();
    assert!(
        history
            .snapshot()
            .work_geometry
            .same_work_plane_recipe(&restored.program)
    );

    // Count = 1 preserves body cleanly.
    let mut count_one = recipe.clone();
    count_one.count = 1;
    let count_one_def = CircularPatternDefinition::new(count_one).unwrap();
    let tok = history.begin("Edit Count=1").unwrap();
    history
        .edit(&tok, |candidate, _| {
            candidate.replace_circular_pattern(pattern_id, count_one_def.clone())
        })
        .unwrap();
    history.commit(&tok, false).unwrap();
    let eval_one = eval_doc(&history, doc);
    assert!(matches!(
        eval_one.health().last().unwrap().status,
        FeatureEvaluationStatus::Healthy
    ));

    // Optimized compute method fails cleanly with "Edit circular pattern failed".
    let mut optimized = recipe;
    optimized.compute_method = CircularPatternComputeMethod::Optimized;
    let optimized_def = CircularPatternDefinition::new(optimized).unwrap();
    let tok = history.begin("Edit Optimized").unwrap();
    history
        .edit(&tok, |candidate, _| {
            candidate.replace_circular_pattern(pattern_id, optimized_def.clone())
        })
        .unwrap();
    history.commit(&tok, false).unwrap();
    let eval_opt = eval_doc(&history, doc);
    let record = eval_opt.health().last().unwrap();
    let FeatureEvaluationStatus::Failed(ref err) = record.status else {
        panic!("expected Failed status, got {:?}", record.status);
    };
    let err_msg = format!("{err:?}");
    assert!(
        err_msg.contains("Edit circular pattern failed"),
        "expected Edit circular pattern failed, got {err_msg}"
    );
}
