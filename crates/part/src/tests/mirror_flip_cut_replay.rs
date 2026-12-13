// SPDX-License-Identifier: GPL-2.0-only
//! Regression tests for mirrored and patterned `flip_side_to_cut` extrusions (#4350).
use std::{collections::BTreeSet, f64::consts::FRAC_PI_3};

#[allow(unused_imports)]
use crate::tests::harness::TestSnapshotExt as _;
use crate::tests::harness::{
    document_snapshot,
    oblikovati_martensite::{
        CertifiedNamedSolidEvaluator, NamedSolid, PrismResolution, PrismResolutionPolicy,
    },
    oblikovati_model::{
        document_sketch::DocumentSketchId,
        feature::{
            FeatureEvaluationStatus, FeatureId,
            circular_pattern::{
                CircularPatternAxisRef, CircularPatternDefinition, CircularPatternOriginAxis,
                CircularPatternRecipe, CircularPatternSpacing,
            },
            mirror::{MirrorDefinition, MirrorRecipe},
            part::PartFeatureEvaluation,
            rectangular_pattern::{
                RectangularPatternDefinition, RectangularPatternOptions, RectangularPatternRecipe,
            },
            sketch_driven_pattern::{
                SketchDrivenPatternComputeMethod, SketchDrivenPatternDefinition,
                SketchDrivenPatternOrientation, SketchDrivenPatternRecipe,
            },
            sketch_prism::{
                PrismBoolean, SketchDirectedCurve, SketchPrismDefinition, SketchPrismDirection,
                SketchPrismSelection,
            },
            work_geometry::{DatumAngle, DatumLength},
        },
        history::{DocumentEditHistory, DocumentSnapshot},
        identity::{DocumentGuid, RecipeIdAllocator},
        sketch::{Sketch2D, SketchEntityId, SketchPlane},
    },
};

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
    snapshot.sketches = snapshot
        .solve_document_sketches(Default::default(), || false)
        .candidate;
}

fn add_circle_sketch(
    snapshot: &mut DocumentSnapshot,
    id: DocumentSketchId,
    name: &str,
    plane: SketchPlane,
    center: [f64; 2],
    radius: f64,
) -> SketchPrismSelection {
    let mut sketch = Sketch2D::default();
    let base = id.0 * 100;
    let (center_id, circle_id) = (SketchEntityId(base + 1), SketchEntityId(base + 2));
    sketch.add_point(center_id, center).unwrap();
    sketch.add_circle(circle_id, center_id, radius).unwrap();
    snapshot.sketches.add(id, name, plane, sketch).unwrap();
    solve(snapshot);
    SketchPrismSelection {
        outer: vec![SketchDirectedCurve {
            curve: circle_id,
            reversed: false,
        }],
        holes: Vec::new(),
    }
}

fn add_hex_sketch(snapshot: &mut DocumentSnapshot) -> SketchPrismSelection {
    let radius = 0.5 / 30.0_f64.to_radians().cos();
    let mut sketch = Sketch2D::default();
    let mut outer = Vec::with_capacity(6);
    for i in 0..6 {
        let theta = (i as f64) * FRAC_PI_3;
        sketch
            .add_point(
                SketchEntityId(i + 1),
                [radius * theta.cos(), radius * theta.sin()],
            )
            .unwrap();
    }
    for i in 0..6 {
        let line_id = SketchEntityId(10 + i);
        sketch
            .add_line(
                line_id,
                [SketchEntityId(i + 1), SketchEntityId((i + 1) % 6 + 1)],
            )
            .unwrap();
        outer.push(SketchDirectedCurve {
            curve: line_id,
            reversed: false,
        });
    }
    snapshot
        .sketches
        .add(DocumentSketchId(1), "HexSketch", SketchPlane::xy(), sketch)
        .unwrap();
    solve(snapshot);
    SketchPrismSelection {
        outer,
        holes: Vec::new(),
    }
}

fn commit_prism(
    history: &mut DocumentEditHistory,
    name: &str,
    definition: SketchPrismDefinition,
) -> FeatureId {
    let token = history.begin(name).unwrap();
    let id = history
        .edit(&token, |snap, ids| {
            snap.create_sketch_prism(name, definition, ids)
        })
        .unwrap();
    history.commit(&token, false).unwrap();
    id
}

fn eval_doc(
    history: &DocumentEditHistory,
    doc: DocumentGuid,
) -> PartFeatureEvaluation<
    NamedSolid,
    crate::tests::harness::oblikovati_martensite::EvaluationFailure,
> {
    let mut evaluator =
        CertifiedNamedSolidEvaluator::with_optional_policy(history, doc, Some(resolution()));
    evaluator
        .evaluate_private_candidate(history.snapshot())
        .unwrap()
}

fn assert_all_healthy(
    eval: &PartFeatureEvaluation<
        NamedSolid,
        crate::tests::harness::oblikovati_martensite::EvaluationFailure,
    >,
) {
    assert!(
        eval.health()
            .iter()
            .all(|record| record.status == FeatureEvaluationStatus::Healthy),
        "expected all features healthy, got {:?}",
        eval.health()
    );
}

fn volume_of(
    eval: &PartFeatureEvaluation<
        NamedSolid,
        crate::tests::harness::oblikovati_martensite::EvaluationFailure,
    >,
    feature: FeatureId,
    history: &DocumentEditHistory,
    doc: DocumentGuid,
) -> f64 {
    eval.body(feature).unwrap().volume(history, doc).unwrap()
}

/// Build the `#4350` base cylinder (`r = 1.0 cm, h = 0.5 cm`) plus offset `flip_side_to_cut` circle at `(0, 0.1 cm)`.
fn build_cylinder_with_flip_cut(doc: DocumentGuid) -> (DocumentEditHistory, FeatureId, FeatureId) {
    let mut snap = document_snapshot::empty_snapshot();
    let base_sel = add_circle_sketch(
        &mut snap,
        DocumentSketchId(1),
        "BaseCircle",
        SketchPlane::xy(),
        [0.0, 0.0],
        1.0,
    );
    let cut_sel = add_circle_sketch(
        &mut snap,
        DocumentSketchId(2),
        "CutCircle",
        SketchPlane::xy(),
        [0.0, 0.1],
        1.0,
    );
    let mut history = DocumentEditHistory::new(
        snap,
        RecipeIdAllocator::restore(Some(1000), &[1, 2]).unwrap(),
    )
    .unwrap();
    let depth = [
        DatumLength::Constant(0.0),
        DatumLength::Constant(0.0),
        DatumLength::Constant(0.5),
    ];
    let base_def = SketchPrismDefinition::new(DocumentSketchId(1), base_sel, depth).unwrap();
    let base_id = commit_prism(&mut history, "BaseCylinder", base_def);
    let base_eval = eval_doc(&history, doc);
    let base_vol = volume_of(&base_eval, base_id, &history, doc);
    assert!(
        (base_vol - std::f64::consts::FRAC_PI_2).abs() < 1e-4,
        "expected base volume ~1.5708 cm^3, got {base_vol}"
    );
    let target_key = base_eval
        .body(base_id)
        .unwrap()
        .body_reference_key(&history, doc)
        .unwrap()
        .to_vec();
    let cut_def = SketchPrismDefinition::new(DocumentSketchId(2), cut_sel, depth)
        .unwrap()
        .with_boolean_target(PrismBoolean::Cut, target_key)
        .unwrap()
        .with_flip_side_to_cut(true)
        .unwrap();
    let cut_id = commit_prism(&mut history, "FlipCut", cut_def);
    let cut_eval = eval_doc(&history, doc);
    assert_all_healthy(&cut_eval);
    let cut_vol = volume_of(&cut_eval, cut_id, &history, doc);
    assert!(
        (cut_vol - 1.4708).abs() < 0.002,
        "expected flip-cut volume ~1.4708 cm^3, got {cut_vol}"
    );
    (history, base_id, cut_id)
}

#[test]
fn mirror_flip_side_to_cut_reproducer_cuts_outside_mirrored_profile() {
    let doc: DocumentGuid = DOC.parse().unwrap();
    let (mut history, _, cut_id) = build_cylinder_with_flip_cut(doc);
    let def = MirrorDefinition::new(MirrorRecipe::v1_features(
        vec![cut_id],
        [0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
    ))
    .unwrap();
    let token = history.begin("MirrorFlipCut").unwrap();
    let mirror_id = history
        .edit(&token, |snap, ids| {
            snap.create_mirrored_features("MirrorFlipCut", def, ids)
        })
        .unwrap();
    history.commit(&token, false).unwrap();

    let eval = eval_doc(&history, doc);
    assert_all_healthy(&eval);
    let vol = volume_of(&eval, mirror_id, &history, doc);
    assert!(
        (vol - 1.3711).abs() < 0.002,
        "mirrored flip_side_to_cut must leave lens intersection ~1.3711 cm^3 (not ~0.0997 cm^3), got {vol}"
    );
}

#[test]
fn mirror_hex_nut_tapered_flip_side_to_cut_chamfer_is_symmetric() {
    let doc: DocumentGuid = DOC.parse().unwrap();
    let mut snap = document_snapshot::empty_snapshot();
    let hex_sel = add_hex_sketch(&mut snap);
    let top_plane = SketchPlane::new(
        [0.0, 0.0, 0.4],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        Default::default(),
    )
    .unwrap();
    let chamfer_sel = add_circle_sketch(
        &mut snap,
        DocumentSketchId(2),
        "TopChamferCircle",
        top_plane,
        [0.0, 0.0],
        0.48,
    );
    let mut history = DocumentEditHistory::new(
        snap,
        RecipeIdAllocator::restore(Some(1000), &[1, 2]).unwrap(),
    )
    .unwrap();
    let hex_def = SketchPrismDefinition::new(
        DocumentSketchId(1),
        hex_sel,
        [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.4),
        ],
    )
    .unwrap();
    let hex_id = commit_prism(&mut history, "HexNut", hex_def);
    let hex_eval = eval_doc(&history, doc);
    assert_all_healthy(&hex_eval);
    let vol_hex = volume_of(&hex_eval, hex_id, &history, doc);
    let target_key = hex_eval
        .body(hex_id)
        .unwrap()
        .body_reference_key(&history, doc)
        .unwrap()
        .to_vec();

    let top_chamfer_def = SketchPrismDefinition::new(
        DocumentSketchId(2),
        chamfer_sel,
        [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(5.2),
        ],
    )
    .unwrap()
    .with_direction(SketchPrismDirection::Negative)
    .unwrap()
    .with_taper(Some(DatumAngle::constant(FRAC_PI_3).unwrap()))
    .unwrap()
    .with_boolean_target(PrismBoolean::Cut, target_key)
    .unwrap()
    .with_flip_side_to_cut(true)
    .unwrap();
    let top_id = commit_prism(&mut history, "TopChamfer", top_chamfer_def);
    let top_eval = eval_doc(&history, doc);
    assert_all_healthy(&top_eval);
    let vol_after_top = volume_of(&top_eval, top_id, &history, doc);
    assert!(
        vol_after_top < vol_hex,
        "top chamfer must reduce hex volume: {vol_after_top} vs {vol_hex}"
    );

    let mirror_def = MirrorDefinition::new(MirrorRecipe::v1_features(
        vec![top_id],
        [0.0, 0.0, 0.2],
        [0.0, 0.0, 1.0],
    ))
    .unwrap();
    let token = history.begin("MirrorBottomChamfer").unwrap();
    let mirror_id = history
        .edit(&token, |snap, ids| {
            snap.create_mirrored_features("MirrorBottomChamfer", mirror_def, ids)
        })
        .unwrap();
    history.commit(&token, false).unwrap();

    let after_eval = eval_doc(&history, doc);
    assert_all_healthy(&after_eval);
    let vol_after_mirror = volume_of(&after_eval, mirror_id, &history, doc);
    let expected = 2.0 * vol_after_top - vol_hex;
    assert!(
        (vol_after_mirror - expected).abs() < 1e-4,
        "double-chamfer hex volume must be symmetric: got {vol_after_mirror:.6}, expected {expected:.6} (hex={vol_hex:.6}, top={vol_after_top:.6})"
    );
}

#[test]
fn rectangular_pattern_flip_side_to_cut_cuts_outside_patterned_profile() {
    let doc: DocumentGuid = DOC.parse().unwrap();
    let (mut history, _, cut_id) = build_cylinder_with_flip_cut(doc);
    let def = RectangularPatternDefinition::from_parts(RectangularPatternRecipe {
        version: 2,
        sources: vec![cut_id],
        counts: [2, 1],
        steps: [[0.0, -0.2, 0.0], [1.0, 0.0, 0.0]],
        mid_plane: [false, false],
        fitted: false,
        suppressed: BTreeSet::new(),
        options: RectangularPatternOptions::default(),
    })
    .unwrap();
    let token = history.begin("RectPatternFlipCut").unwrap();
    let pat_id = history
        .edit(&token, |snap, ids| {
            snap.create_rectangular_feature_pattern("RectPatternFlipCut", def, ids)
        })
        .unwrap();
    history.commit(&token, false).unwrap();

    let eval = eval_doc(&history, doc);
    assert_all_healthy(&eval);
    let vol = volume_of(&eval, pat_id, &history, doc);
    assert!(
        (vol - 1.3711).abs() < 0.002,
        "rectangular pattern flip_side_to_cut must leave ~1.3711 cm^3, got {vol}"
    );
}

#[test]
fn circular_pattern_flip_side_to_cut_cuts_outside_rotated_profile() {
    let doc: DocumentGuid = DOC.parse().unwrap();
    let (mut history, _, cut_id) = build_cylinder_with_flip_cut(doc);
    let mut recipe = CircularPatternRecipe::v1(
        vec![cut_id],
        2,
        DatumAngle::constant(std::f64::consts::TAU).unwrap(),
        [0.0; 3],
        [0.0, 0.0, 1.0],
        false,
        CircularPatternSpacing::Sweep,
        BTreeSet::new(),
    );
    recipe.axis_ref = Some(CircularPatternAxisRef::Origin(CircularPatternOriginAxis::Z));
    let def = CircularPatternDefinition::new(recipe).unwrap();
    let token = history.begin("CircPatternFlipCut").unwrap();
    let pat_id = history
        .edit(&token, |snap, ids| {
            snap.create_circular_feature_pattern("CircPatternFlipCut", def, ids)
        })
        .unwrap();
    history.commit(&token, false).unwrap();

    let eval = eval_doc(&history, doc);
    assert_all_healthy(&eval);
    let vol = volume_of(&eval, pat_id, &history, doc);
    assert!(
        (vol - 1.3711).abs() < 0.002,
        "circular pattern flip_side_to_cut must leave ~1.3711 cm^3, got {vol}"
    );
}

#[test]
fn sketch_driven_pattern_flip_side_to_cut_cuts_outside_translated_profile() {
    let doc: DocumentGuid = DOC.parse().unwrap();
    let (mut history, _, cut_id) = build_cylinder_with_flip_cut(doc);
    let token = history.begin("PointSketch").unwrap();
    let (point_sketch, pt_id) = history
        .edit(&token, |snap, ids| {
            let sid = ids.allocate_sketch()?;
            let pid = ids.allocate_sketch_entity()?;
            let mut sketch = Sketch2D::default();
            sketch.add_point(pid, [0.0, -0.1]).unwrap();
            snap.sketches
                .add(sid, "Points", SketchPlane::xy(), sketch)
                .unwrap();
            solve(snap);
            Ok::<_, crate::tests::harness::oblikovati_model::history::HistoryError>((sid, pid))
        })
        .unwrap();
    history.commit(&token, false).unwrap();

    let def = SketchDrivenPatternDefinition::new(SketchDrivenPatternRecipe {
        sources: vec![cut_id],
        point_sketch,
        points: vec![pt_id],
        orientation: SketchDrivenPatternOrientation::Identical,
        reference_face: None,
        base_point: None,
        target_body: None,
        compute_method: SketchDrivenPatternComputeMethod::Identical,
    })
    .unwrap();
    let token = history.begin("SketchPatternFlipCut").unwrap();
    let pat_id = history
        .edit(&token, |snap, ids| {
            snap.create_sketch_driven_pattern("SketchPatternFlipCut", def, ids)
        })
        .unwrap();
    history.commit(&token, false).unwrap();

    let eval = eval_doc(&history, doc);
    assert_all_healthy(&eval);
    let vol = volume_of(&eval, pat_id, &history, doc);
    assert!(
        (vol - 1.3711).abs() < 0.002,
        "sketch-driven pattern flip_side_to_cut must leave ~1.3711 cm^3, got {vol}"
    );
}
