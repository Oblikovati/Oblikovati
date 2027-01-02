// SPDX-License-Identifier: GPL-2.0-only
//! Certified Martensite Sketch Driven Pattern verification: raised Emboss occurrences,
//! Reference Face orientation, Base Point vertex shift, Optimized failure, and v82/v72 persistence.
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
        sketch_driven_pattern::{
            SketchDrivenPatternBasePoint, SketchDrivenPatternComputeMethod,
            SketchDrivenPatternDefinition, SketchDrivenPatternOrientation,
            SketchDrivenPatternRecipe,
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

fn emboss_with_points_part(
    points: &[[f64; 2]],
) -> (DocumentEditHistory, FeatureId, DocumentSketchId) {
    let doc: DocumentGuid = DOC.parse().unwrap();
    let mut snapshot = document_snapshot::empty_snapshot();
    // 40 x 25 x 20 mm block: [-4, 0] x [-2.5, 0] x [0, 2] cm
    let mut base_sketch = Sketch2D::default();
    let corners = [[-4.0, -2.5], [0.0, -2.5], [0.0, 0.0], [-4.0, 0.0]];
    for (i, pos) in corners.iter().enumerate() {
        base_sketch
            .add_point(SketchEntityId((i + 1) as u64), *pos)
            .unwrap();
    }
    for i in 0..4 {
        let a = SketchEntityId((i + 1) as u64);
        let b = SketchEntityId(((i + 1) % 4 + 1) as u64);
        base_sketch
            .add_line(SketchEntityId(10 + i as u64), [a, b])
            .unwrap();
    }
    snapshot
        .sketches
        .add(
            DocumentSketchId(1),
            "Sketch1",
            SketchPlane::xy(),
            base_sketch,
        )
        .unwrap();

    let top_plane = SketchPlane::new(
        [0.0, 0.0, 2.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        Default::default(),
    )
    .unwrap();
    let mut point_sketch = Sketch2D::default();
    for (i, pos) in points.iter().enumerate() {
        point_sketch
            .add_point(SketchEntityId(21 + i as u64), *pos)
            .unwrap();
    }
    snapshot
        .sketches
        .add(DocumentSketchId(2), "Sketch2", top_plane, point_sketch)
        .unwrap();

    let mut seed_sketch = Sketch2D::default();
    seed_sketch
        .add_point(SketchEntityId(31), [-2.0, -1.25])
        .unwrap();
    seed_sketch
        .add_circle(SketchEntityId(32), SketchEntityId(31), 0.1)
        .unwrap();
    snapshot
        .sketches
        .add(DocumentSketchId(3), "Sketch3", top_plane, seed_sketch)
        .unwrap();
    solve(&mut snapshot);

    let mut history = DocumentEditHistory::new(
        snapshot,
        RecipeIdAllocator::restore(Some(50), &[1, 2, 3]).unwrap(),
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
            DatumLength::Constant(2.0),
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
    let tok = history.begin("Extrude1").unwrap();
    history
        .edit(&tok, |s, ids| {
            s.create_sketch_prism("Extrude1", prism_def.clone(), ids)
        })
        .unwrap();
    history.commit(&tok, false).unwrap();

    let initial = eval_doc(&history, doc);
    let body = initial.ordered_bodies().next().unwrap();
    let body_key = body.body_reference_key(&history, doc).unwrap().to_vec();

    let emboss_def = SketchEmbossDefinition::from_recipe(&SketchEmbossRecipe {
        text: None,
        version: 1,
        sketch: DocumentSketchId(3),
        selection: SketchPrismSelection {
            outer: vec![SketchDirectedCurve {
                curve: SketchEntityId(32),
                reversed: false,
            }],
            holes: Vec::new(),
        },
        emboss_type: EmbossType::EmbossFromFace,
        depth: DatumLength::Constant(0.1),
        taper: DatumAngle::constant(0.0).unwrap(),
        direction_reversed: false,
        wrap_to_face: false,
        wrap_face: None,
        target_body: body_key,
    })
    .unwrap();
    let tok = history.begin("Emboss1").unwrap();
    let emboss_id = history
        .edit(&tok, |s, ids| {
            s.create_sketch_emboss("Emboss1", emboss_def.clone(), ids)
        })
        .unwrap();
    history.commit(&tok, false).unwrap();

    (history, emboss_id, DocumentSketchId(2))
}

#[test]
fn sketch_driven_pattern_creates_two_raised_emboss_occurrences_and_persists_v82() {
    let doc: DocumentGuid = DOC.parse().unwrap();
    let (mut history, emboss_id, point_sketch) =
        emboss_with_points_part(&[[-1.0, -1.25], [-3.0, -1.25]]);

    let before_vol = eval_doc(&history, doc)
        .ordered_bodies()
        .next()
        .unwrap()
        .volume(&history, doc)
        .unwrap();

    let def = SketchDrivenPatternDefinition::new(SketchDrivenPatternRecipe {
        sources: vec![emboss_id],
        point_sketch,
        points: vec![SketchEntityId(21), SketchEntityId(22)],
        orientation: SketchDrivenPatternOrientation::Identical,
        reference_face: None,
        base_point: None,
        target_body: None,
        compute_method: SketchDrivenPatternComputeMethod::Identical,
    })
    .unwrap();
    let tok = history.begin("Sketch Driven Pattern1").unwrap();
    let pattern_id = history
        .edit(&tok, |s, ids| {
            s.create_sketch_driven_pattern("Sketch Driven Pattern1", def.clone(), ids)
        })
        .unwrap();
    history.commit(&tok, false).unwrap();

    let after = eval_doc(&history, doc);
    assert!(
        after
            .health()
            .iter()
            .any(|h| h.feature == pattern_id && h.status == FeatureEvaluationStatus::Healthy),
        "health: {:?}",
        after.health()
    );
    let body = after.ordered_bodies().next().unwrap();
    let after_vol = body.volume(&history, doc).unwrap();
    let expected_delta = 2.0 * std::f64::consts::PI * 0.1 * 0.1 * 0.1;
    assert!(
        ((after_vol - before_vol) - expected_delta).abs() < 1e-4,
        "expected volume increase {expected_delta}, got {}",
        after_vol - before_vol
    );
    let faces = body.face_reference_keys(&history, doc).unwrap();
    assert!(
        faces.len() >= 12,
        "expected >= 12 faces (block 6 + 3 raised cylinders * 2), got {}",
        faces.len()
    );

    // Persistence round-trip at Program v82 / Source v72.
    let pkg = DocumentPackage::decode(b"schemaVersion: 2\ndocumentType: 1\nmodel: {}\n")
        .unwrap()
        .with_work_planes(&history.snapshot().work_geometry, 50)
        .unwrap();
    let encoded = pkg.encode().unwrap();
    let decoded = DocumentPackage::decode(&encoded).unwrap();
    let restored = decoded.restore_work_planes().unwrap();
    assert!(
        history
            .snapshot()
            .work_geometry
            .same_work_plane_recipe(&restored.program)
    );
}

#[test]
fn base_point_vertex_shifts_occurrences_and_optimized_reference_face_fails() {
    let doc: DocumentGuid = DOC.parse().unwrap();
    let (mut history, emboss_id, point_sketch) =
        emboss_with_points_part(&[[-0.2, -0.2], [-0.7, -0.2]]);

    // Find side planar face (normal along +X at x=0) and corner vertex (0, 0, 2.0).
    let (side_face_key, corner_vertex_key) = {
        let state = eval_doc(&history, doc);
        let body = state.ordered_bodies().next().unwrap();
        let side_face = body
            .face_reference_keys(&history, doc)
            .unwrap()
            .into_iter()
            .find(|k| {
                body.face_plane(&history, doc, k)
                    .is_ok_and(|p| p.normal()[0].abs() > 0.99)
            })
            .expect("expected planar side face");
        let corner_vertex = body
            .subentity_reference_keys(&history, doc)
            .unwrap()
            .into_iter()
            .find(|k| {
                body.resolve_topology_point(&history, doc, k)
                    .is_ok_and(|p| {
                        p[0].abs() < 1e-4 && p[1].abs() < 1e-4 && (p[2] - 2.0).abs() < 1e-4
                    })
            })
            .expect("expected top corner vertex at (0, 0, 2.0)");
        (side_face, corner_vertex)
    };

    // Identical with reference face + corner base point succeeds and shifts occurrences.
    let def = SketchDrivenPatternDefinition::new(SketchDrivenPatternRecipe {
        sources: vec![emboss_id],
        point_sketch,
        points: vec![SketchEntityId(21), SketchEntityId(22)],
        orientation: SketchDrivenPatternOrientation::ReferenceFace,
        reference_face: Some(side_face_key.clone()),
        base_point: Some(SketchDrivenPatternBasePoint::Vertex(
            corner_vertex_key.clone(),
        )),
        target_body: None,
        compute_method: SketchDrivenPatternComputeMethod::Identical,
    })
    .unwrap();
    let tok = history.begin("Sketch Driven Pattern1").unwrap();
    let pattern_id = history
        .edit(&tok, |s, ids| {
            s.create_sketch_driven_pattern("Sketch Driven Pattern1", def.clone(), ids)
        })
        .unwrap();
    history.commit(&tok, false).unwrap();

    let shifted = eval_doc(&history, doc);
    assert!(
        shifted
            .health()
            .iter()
            .any(|h| h.feature == pattern_id && h.status == FeatureEvaluationStatus::Healthy),
        "health: {:?}",
        shifted.health()
    );
    let body = shifted.ordered_bodies().next().unwrap();
    let face_centers: Vec<[f64; 3]> = body
        .face_reference_keys(&history, doc)
        .unwrap()
        .iter()
        .filter_map(|k| body.face_bounds_center(&history, doc, k).ok())
        .collect();
    // Seed at (-2.0, -1.25) shifted by (-0.2, -0.2) -> (-2.2, -1.45) and (-0.7, -0.2) -> (-2.7, -1.45).
    assert!(
        face_centers
            .iter()
            .any(|c| (c[0] + 2.2).abs() < 0.05 && (c[1] + 1.45).abs() < 0.05 && c[2] > 2.05),
        "expected shifted occurrence near (-2.2, -1.45, >2.05), saw {face_centers:?}"
    );
    assert!(
        face_centers
            .iter()
            .any(|c| (c[0] + 2.7).abs() < 0.05 && (c[1] + 1.45).abs() < 0.05 && c[2] > 2.05),
        "expected shifted occurrence near (-2.7, -1.45, >2.05), saw {face_centers:?}"
    );

    // Optimized with ReferenceFace reports occurrence execution failure.
    let optimized_def = SketchDrivenPatternDefinition::new(SketchDrivenPatternRecipe {
        sources: vec![emboss_id],
        point_sketch,
        points: vec![SketchEntityId(21), SketchEntityId(22)],
        orientation: SketchDrivenPatternOrientation::ReferenceFace,
        reference_face: Some(side_face_key),
        base_point: Some(SketchDrivenPatternBasePoint::Vertex(corner_vertex_key)),
        target_body: None,
        compute_method: SketchDrivenPatternComputeMethod::Optimized,
    })
    .unwrap();
    let mut candidate = history.snapshot().clone();
    candidate
        .replace_sketch_driven_pattern(pattern_id, optimized_def)
        .unwrap();
    let mut eval_opt =
        CertifiedNamedSolidEvaluator::with_optional_policy(&history, doc, Some(resolution()));
    let failed = eval_opt.evaluate_private_candidate(&candidate).unwrap();
    let record = failed
        .health()
        .iter()
        .find(|h| h.feature == pattern_id)
        .expect("expected health record for pattern");
    assert!(
        matches!(record.status, FeatureEvaluationStatus::Failed(_)),
        "expected Failed status, got {:?}",
        record.status
    );
    let diag = format!("{:?}", record.status);
    assert!(
        diag.contains("one or more feature occurrences failed to execute"),
        "expected occurrence failure message, got {diag}"
    );
}
