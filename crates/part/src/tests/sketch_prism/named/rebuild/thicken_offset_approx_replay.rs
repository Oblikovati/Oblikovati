// SPDX-License-Identifier: GPL-2.0-only
//! Real-kernel verification of Thicken/Offset approximation type refusal and tolerance handling (#4423, #4425).
use super::*;
use crate::tests::harness::oblikovati_model::{
    document_sketch::DocumentSketchId,
    feature::{
        AuthoredFeature, FeatureEvaluationStatus,
        sketch_prism::{SketchDirectedCurve, SketchPrismSelection},
        thicken_offset::{
            ThickenApproximationTolerance, ThickenApproximationType, ThickenBoolean,
            ThickenDirection, ThickenOffsetDefinition, ThickenOffsetRecipe, ThickenOutputMode,
        },
        work_plane::WorkPlaneOrigin,
    },
    sketch::{Sketch2D, SketchEntityId},
};

fn base_recipe(body: Vec<u8>, faces: Vec<Vec<u8>>) -> ThickenOffsetRecipe {
    ThickenOffsetRecipe {
        version: 1,
        target_body: body,
        faces,
        output: ThickenOutputMode::Solid,
        distance: 0.1,
        direction: ThickenDirection::Positive,
        boolean: ThickenBoolean::NewSolid,
        automatic_face_chain: false,
        automatic_blending: false,
        allow_approximation: false,
        approximation_type: ThickenApproximationType::Mean,
        approximation_tolerance: ThickenApproximationTolerance::Optimized,
        approximation_percent: None,
    }
}

fn find_top_planar_face(
    history: &DocumentEditHistory,
    doc: DocumentGuid,
    body: &NamedSolid,
) -> Vec<u8> {
    body.face_reference_keys(history, doc)
        .unwrap()
        .into_iter()
        .max_by(|a, b| {
            let za = body.face_bounds_center(history, doc, a).unwrap()[2];
            let zb = body.face_bounds_center(history, doc, b).unwrap()[2];
            za.total_cmp(&zb)
        })
        .unwrap()
}

#[test]
fn thicken_offset_refuses_unsupported_approximation_types_by_name() {
    let base = selected_prism_document();
    let doc = document();
    let base_history = owner(base.clone());
    let mut base_eval =
        CertifiedNamedSolidEvaluator::new(&base_history, doc, certified_resolution());
    let base_part = base_history
        .snapshot()
        .evaluate_part_features(&mut base_eval)
        .unwrap();
    let block = base_part.body(FeatureId(1)).unwrap();
    let body_key = block
        .body_reference_key(&base_history, doc)
        .unwrap()
        .to_vec();
    let top_face = find_top_planar_face(&base_history, doc, block);

    for (approx_type, expected_label) in [
        (ThickenApproximationType::NeverTooThin, "Never too thin"),
        (ThickenApproximationType::NeverTooThick, "Never too thick"),
    ] {
        let mut snap = base.clone();
        let def = ThickenOffsetDefinition::from_recipe(ThickenOffsetRecipe {
            allow_approximation: true,
            approximation_type: approx_type,
            ..base_recipe(body_key.clone(), vec![top_face.clone()])
        })
        .unwrap();
        let reads = def.reads();
        snap.work_geometry
            .append(AuthoredFeature::new(
                FeatureId(2),
                "ThickenApproxRefused",
                PartFeatureDefinition::ThickenOffset(Box::new(def)),
                reads,
            ))
            .unwrap();
        let history = owner(snap);
        let mut eval = CertifiedNamedSolidEvaluator::new(&history, doc, certified_resolution());
        let part = history
            .snapshot()
            .evaluate_part_features(&mut eval)
            .unwrap();
        let record = part
            .health()
            .iter()
            .find(|r| r.feature == FeatureId(2))
            .expect("thicken health record");
        let FeatureEvaluationStatus::Failed(failure) = &record.status else {
            panic!("expected Failed status, got {:?}", record.status);
        };
        let diag = failure.to_string();
        assert!(
            diag.contains(expected_label),
            "expected refusal naming {expected_label:?}, got {diag:?}"
        );
    }

    // With allow_approximation disabled, non-default approximation_type is inactive and succeeds.
    let mut disabled = base;
    let def = ThickenOffsetDefinition::from_recipe(ThickenOffsetRecipe {
        allow_approximation: false,
        approximation_type: ThickenApproximationType::NeverTooThin,
        ..base_recipe(body_key, vec![top_face])
    })
    .unwrap();
    let reads = def.reads();
    disabled
        .work_geometry
        .append(AuthoredFeature::new(
            FeatureId(2),
            "ThickenApproxOff",
            PartFeatureDefinition::ThickenOffset(Box::new(def)),
            reads,
        ))
        .unwrap();
    let history = owner(disabled);
    let mut eval = CertifiedNamedSolidEvaluator::new(&history, doc, certified_resolution());
    let part = history
        .snapshot()
        .evaluate_part_features(&mut eval)
        .unwrap();
    assert!(
        part.health()
            .iter()
            .all(|r| r.status == FeatureEvaluationStatus::Healthy),
        "expected Healthy when allow_approximation is false, got {:?}",
        part.health()
    );
}

#[test]
fn thicken_offset_honors_specified_approximation_tolerance_on_curved_surface() {
    let mut snap = selected_prism_document();
    let mut geometry = Sketch2D::default();
    geometry.add_point(SketchEntityId(201), [8.0, 0.0]).unwrap();
    geometry
        .add_circle(SketchEntityId(202), SketchEntityId(201), 1.0)
        .unwrap();
    snap.sketches
        .add_on_origin_plane(
            DocumentSketchId(2),
            "Sketch2",
            WorkPlaneOrigin::XY,
            geometry,
        )
        .unwrap();
    let prism_def = SketchPrismDefinition::new(
        DocumentSketchId(2),
        SketchPrismSelection {
            outer: vec![SketchDirectedCurve {
                curve: SketchEntityId(202),
                reversed: false,
            }],
            holes: vec![],
        },
        [0.0, 0.0, 2.0].map(DatumLength::Constant),
    )
    .unwrap();
    let reads = prism_def.reads(&snap).unwrap();
    snap.work_geometry
        .append(AuthoredFeature::new(
            FeatureId(2),
            "Extrusion2",
            PartFeatureDefinition::SketchPrism(Box::new(prism_def)),
            reads,
        ))
        .unwrap();
    solve_selected_sketches(&mut snap);
    let doc = document();
    let base_history = owner(snap.clone());
    let mut base_eval =
        CertifiedNamedSolidEvaluator::new(&base_history, doc, certified_resolution());
    let base_part = base_history
        .snapshot()
        .evaluate_part_features(&mut base_eval)
        .unwrap();
    let cyl = base_part.body(FeatureId(2)).unwrap();
    let body_key = cyl.body_reference_key(&base_history, doc).unwrap().to_vec();
    let cyl_face = cyl
        .face_reference_keys(&base_history, doc)
        .unwrap()
        .into_iter()
        .find(|k| {
            cyl.face_topology(&base_history, doc, k)
                .is_ok_and(|t| t.surface == PrismSurfaceKind::Cylinder)
        })
        .unwrap();

    let def = ThickenOffsetDefinition::from_recipe(ThickenOffsetRecipe {
        output: ThickenOutputMode::Surface,
        distance: 0.2,
        direction: ThickenDirection::Positive,
        allow_approximation: true,
        approximation_type: ThickenApproximationType::Mean,
        approximation_tolerance: ThickenApproximationTolerance::Specified,
        approximation_percent: Some(5.0),
        ..base_recipe(body_key, vec![cyl_face])
    })
    .unwrap();
    let reads = def.reads();
    snap.work_geometry
        .append(AuthoredFeature::new(
            FeatureId(3),
            "OffsetSrfApprox",
            PartFeatureDefinition::ThickenOffset(Box::new(def)),
            reads,
        ))
        .unwrap();
    let history = owner(snap);
    let mut eval = CertifiedNamedSolidEvaluator::new(&history, doc, certified_resolution());
    let part = history
        .snapshot()
        .evaluate_part_features(&mut eval)
        .unwrap();
    assert!(
        part.health()
            .iter()
            .all(|r| r.status == FeatureEvaluationStatus::Healthy),
        "expected Healthy curved offset with Specified 5% tolerance, got {:?}",
        part.health()
    );
}
