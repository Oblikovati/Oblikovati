// SPDX-License-Identifier: GPL-2.0-only
//! Certified Martensite replay tests for generalized Rectangular Pattern (Emboss, Chamfer, irregular, boundary, #3918).
use super::*;
use crate::tests::harness::oblikovati_martensite::CertifiedNamedSolidEvaluator;
use crate::tests::harness::oblikovati_model::feature::{
    AuthoredFeature, FeatureEvaluationStatus, FeatureId,
    chamfer::ChamferDefinition,
    rectangular_pattern::{
        IrregularPatternDistance, PatternBoundaryInclusion, PatternBoundaryOptions,
        PatternCreationMethod, PatternDirectionRef, PatternPointRef, RectangularDistribution,
        RectangularPatternDefinition, RectangularPatternOptions, RectangularPatternRecipe,
    },
    sketch_emboss::{EmbossType, SketchEmbossDefinition, SketchEmbossRecipe},
    sketch_prism::{SketchDirectedCurve, SketchPrismSelection},
    work_geometry::{DatumAngle, DatumLength},
    work_plane::WorkPlaneDefinition,
};
use crate::tests::harness::oblikovati_model::{
    document_sketch::DocumentSketchId,
    history::DocumentEditHistory,
    identity::RecipeIdAllocator,
    sketch::{Sketch2D, SketchEntityId, SketchPlane, SketchPlaneOptions},
};
use std::collections::BTreeSet;

fn emboss_seed_history() -> (DocumentEditHistory, FeatureId, Vec<u8>) {
    let mut snapshot = cube_document();
    let top_plane = SketchPlane::from_axis_directions(
        [0.0, 0.0, 1.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        SketchPlaneOptions::default(),
    )
    .unwrap();
    let wp_id = FeatureId(10);
    snapshot
        .work_geometry
        .append(AuthoredFeature::work_plane(
            wp_id,
            "Work Plane1",
            WorkPlaneDefinition::Fixed(top_plane),
        ))
        .unwrap();
    let mut sketch = Sketch2D::default();
    let center = SketchEntityId(201);
    let circle = SketchEntityId(202);
    sketch.add_point(center, [0.2, 0.8]).unwrap();
    sketch.add_circle(circle, center, 0.05).unwrap();
    let emboss_sketch_id = DocumentSketchId(11);
    snapshot
        .sketches
        .add_on_work_plane(emboss_sketch_id, "Sketch2", wp_id, sketch)
        .unwrap();
    solve_selected_sketches(&mut snapshot);
    let mut history =
        DocumentEditHistory::new(snapshot, RecipeIdAllocator::restore(Some(30), &[]).unwrap())
            .unwrap();
    let emboss_def = SketchEmbossDefinition::from_recipe(&SketchEmbossRecipe {
        text: None,
        version: 1,
        sketch: emboss_sketch_id,
        selection: SketchPrismSelection {
            outer: vec![SketchDirectedCurve {
                curve: circle,
                reversed: false,
            }],
            holes: Vec::new(),
        },
        depth: DatumLength::Constant(0.1),
        emboss_type: EmbossType::EmbossFromFace,
        direction_reversed: false,
        taper: DatumAngle::constant(0.0).unwrap(),
        wrap_to_face: false,
        wrap_face: None,
        target_body: key("body", &[1]),
    })
    .unwrap();
    let token = history.begin("Emboss seed").unwrap();
    let emboss_id = history
        .edit(&token, |snapshot, ids| {
            snapshot.create_sketch_emboss("Emboss1", emboss_def, ids)
        })
        .unwrap();
    history.commit(&token, false).unwrap();
    (history, emboss_id, key("end", &[1]))
}

#[test]
fn rectangular_pattern_replays_emboss_two_directions_and_irregular_spacing() {
    let (mut history, emboss_id, _) = emboss_seed_history();
    let options = RectangularPatternOptions {
        direction_axes: [
            Some(PatternDirectionRef::OriginY),
            Some(PatternDirectionRef::OriginX),
        ],
        direction_reversed: [true, false],
        distribution: [
            RectangularDistribution::Spacing,
            RectangularDistribution::Spacing,
        ],
        irregular_distances: [
            Vec::new(),
            vec![IrregularPatternDistance {
                members: vec![[0, 1]],
                distance_cm: 0.25,
            }],
        ],
        creation_method: PatternCreationMethod::Optimized,
        ..Default::default()
    };
    let def = RectangularPatternDefinition::from_parts(RectangularPatternRecipe {
        version: 2,
        sources: vec![emboss_id],
        counts: [3, 2],
        steps: [[0.0, -0.3, 0.0], [0.4, 0.0, 0.0]],
        mid_plane: [false, false],
        fitted: false,
        suppressed: BTreeSet::new(),
        options,
    })
    .unwrap();
    let token = history.begin("Rectangular Pattern").unwrap();
    let pattern_id = history
        .edit(&token, |snapshot, ids| {
            snapshot.create_rectangular_feature_pattern("Rectangular Pattern1", def, ids)
        })
        .unwrap();
    history.commit(&token, false).unwrap();
    let mut evaluator =
        CertifiedNamedSolidEvaluator::new(&history, document(), certified_resolution());
    let eval = evaluator
        .evaluate_private_candidate(history.snapshot())
        .unwrap();
    assert!(
        eval.health()
            .iter()
            .all(|record| matches!(record.status, FeatureEvaluationStatus::Healthy)),
        "expected all features healthy, saw {:?}",
        eval.health()
    );
    let body = eval.body(pattern_id).expect("expected patterned body");
    let body_key = body.body_reference_key(&history, document()).unwrap();
    let summary = body
        .topology_summary(&history, document(), body_key)
        .unwrap();
    assert_eq!(summary.faces, 18, "expected 18 faces for 3x2 emboss grid");
    let vol = body.volume(&history, document()).unwrap();
    let expected = 1.0 + 6.0 * (std::f64::consts::PI * 0.05 * 0.05 * 0.1);
    assert!(
        (vol - expected).abs() < 1e-4,
        "got volume {vol}, expected {expected}"
    );
}

#[test]
fn rectangular_pattern_boundary_occurrence_base_at_origin_fails_cleanly() {
    let (mut history, emboss_id, top_face) = emboss_seed_history();
    let options = RectangularPatternOptions {
        direction_axes: [
            Some(PatternDirectionRef::OriginY),
            Some(PatternDirectionRef::OriginX),
        ],
        direction_reversed: [true, false],
        boundary: Some(PatternBoundaryOptions {
            face: top_face,
            offset_cm: 0.0,
            inclusion: PatternBoundaryInclusion::OccurrenceBase,
            occurrence_base: Some(PatternPointRef::OriginCenter),
        }),
        ..Default::default()
    };
    let def = RectangularPatternDefinition::from_parts(RectangularPatternRecipe {
        version: 2,
        sources: vec![emboss_id],
        counts: [3, 2],
        steps: [[0.0, -0.3, 0.0], [0.4, 0.0, 0.0]],
        mid_plane: [false, false],
        fitted: false,
        suppressed: BTreeSet::new(),
        options,
    })
    .unwrap();
    let token = history.begin("Rectangular Pattern").unwrap();
    let pattern_id = history
        .edit(&token, |snapshot, ids| {
            snapshot.create_rectangular_feature_pattern("Rectangular Pattern1", def, ids)
        })
        .unwrap();
    history.commit(&token, false).unwrap();
    let mut evaluator =
        CertifiedNamedSolidEvaluator::new(&history, document(), certified_resolution());
    let eval = evaluator
        .evaluate_private_candidate(history.snapshot())
        .unwrap();
    let record = eval
        .health()
        .iter()
        .find(|r| r.feature == pattern_id)
        .expect("expected pattern health record");
    assert!(
        matches!(record.status, FeatureEvaluationStatus::Failed(_)),
        "expected boundary occurrence-base failure, saw {:?}",
        record.status
    );
}

fn chamfer_pattern_resolution() -> crate::tests::harness::oblikovati_martensite::PrismResolution {
    let mut res = certified_resolution();
    res.maximum_tolerance = 1e-4;
    res
}

#[test]
fn rectangular_pattern_replays_chamfer_seed_feature() {
    let mut history = DocumentEditHistory::new(
        cube_document(),
        RecipeIdAllocator::restore(Some(30), &[]).unwrap(),
    )
    .unwrap();
    let mut base_eval =
        CertifiedNamedSolidEvaluator::new(&history, document(), chamfer_pattern_resolution());
    let base_res = base_eval
        .evaluate_private_candidate(history.snapshot())
        .unwrap();
    let base_body = base_res.body(FeatureId(1)).unwrap();
    let edge_key = base_body
        .subentity_reference_keys(&history, document())
        .unwrap()
        .into_iter()
        .find(|k| {
            crate::tests::harness::oblikovati_model::identity::ReferenceEnvelope::decode(k)
                .ok()
                .is_some_and(|e| e.kind == 2)
                && base_body
                    .edge_span(&history, document(), k)
                    .ok()
                    .is_some_and(|(a, b, _)| {
                        a[0].abs() < 1e-4
                            && b[0].abs() < 1e-4
                            && (a[2] - 1.0).abs() < 1e-4
                            && (b[2] - 1.0).abs() < 1e-4
                    })
        })
        .expect("expected top x=0 edge");
    let token = history.begin("Chamfer + Pattern").unwrap();
    let chamfer = ChamferDefinition::new(
        key("body", &[1]),
        vec![edge_key],
        DatumLength::Constant(0.1),
    )
    .unwrap();
    let chamfer_id = history
        .edit(&token, |snapshot, ids| {
            snapshot.create_chamfer("Chamfer1", chamfer, ids)
        })
        .unwrap();
    let mut options = RectangularPatternOptions::default();
    options.direction_axes[0] = Some(PatternDirectionRef::OriginX);
    let def = RectangularPatternDefinition::from_parts(RectangularPatternRecipe {
        version: 2,
        sources: vec![chamfer_id],
        counts: [2, 1],
        steps: [[0.5, 0.0, 0.0], [0.0, 0.0, 0.0]],
        mid_plane: [false, false],
        fitted: false,
        suppressed: BTreeSet::new(),
        options,
    })
    .unwrap();
    let pattern_id = history
        .edit(&token, |snapshot, ids| {
            snapshot.create_rectangular_feature_pattern("Rectangular Pattern1", def, ids)
        })
        .unwrap();
    history.commit(&token, false).unwrap();
    let mut evaluator =
        CertifiedNamedSolidEvaluator::new(&history, document(), chamfer_pattern_resolution());
    let eval = evaluator
        .evaluate_private_candidate(history.snapshot())
        .unwrap();
    assert!(
        eval.health()
            .iter()
            .all(|record| matches!(record.status, FeatureEvaluationStatus::Healthy)),
        "expected chamfer pattern healthy, saw {:?}",
        eval.health()
    );
    let patterned = eval
        .body(pattern_id)
        .expect("expected chamfer pattern body");
    let body_key = patterned.body_reference_key(&history, document()).unwrap();
    let summary = patterned
        .topology_summary(&history, document(), body_key)
        .unwrap();
    assert!(
        summary.faces > 7,
        "expected patterned chamfer to add groove faces, saw {}",
        summary.faces
    );
}
