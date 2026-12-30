// SPDX-License-Identifier: GPL-2.0-only
//! Regression tests for feature mirror with cuts (#4220):
//! - mirroring multiple cuts (including touching/coplanar cuts)
//! - mirroring boss + cut together
//! - mirroring an already-symmetric cut as a clean no-op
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
        mirror::{MirrorDefinition, MirrorRecipe},
        sketch_prism::{
            SketchDirectedCurve, SketchPrismDefinition, SketchPrismRecipe, SketchPrismSelection,
        },
        work_geometry::DatumLength,
    },
    history::{DocumentEditHistory, DocumentSnapshot},
    identity::{DocumentGuid, RecipeIdAllocator},
    sketch::{Sketch2D, SketchEntityId, SketchPlane},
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

fn rect_sketch(base_id: u64, x0: f64, x1: f64, y0: f64, y1: f64) -> Sketch2D {
    let mut sketch = Sketch2D::default();
    let pts = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
    for (i, pos) in pts.iter().enumerate() {
        sketch
            .add_point(SketchEntityId(base_id + (i + 1) as u64), *pos)
            .unwrap();
    }
    for i in 0..4 {
        let a = SketchEntityId(base_id + (i + 1) as u64);
        let b = SketchEntityId(base_id + ((i + 1) % 4 + 1) as u64);
        sketch
            .add_line(SketchEntityId(base_id + 10 + i as u64), [a, b])
            .unwrap();
    }
    sketch
}

fn rect_selection(base_id: u64) -> SketchPrismSelection {
    SketchPrismSelection {
        outer: (10..14)
            .map(|id| SketchDirectedCurve {
                curve: SketchEntityId(base_id + id),
                reversed: false,
            })
            .collect(),
        holes: Vec::new(),
    }
}

fn solve(snapshot: &mut DocumentSnapshot) {
    let solved = snapshot.solve_document_sketches(Default::default(), || false);
    snapshot.sketches = solved.candidate;
}

fn base_part(x0: f64, x1: f64, y0: f64, y1: f64, height: f64) -> DocumentEditHistory {
    let mut snapshot = document_snapshot::empty_snapshot();
    snapshot
        .sketches
        .add(
            DocumentSketchId(1),
            "Sketch1",
            SketchPlane::xy(),
            rect_sketch(100, x0, x1, y0, y1),
        )
        .unwrap();
    solve(&mut snapshot);
    let mut history = DocumentEditHistory::new(
        snapshot,
        RecipeIdAllocator::restore(Some(1000), &[1]).unwrap(),
    )
    .unwrap();
    let prism = SketchPrismDefinition::from_recipe(&SketchPrismRecipe {
        end_faces: crate::feature::sketch_prism::EndFaceUse::default(),
        version: 1,
        sketch: DocumentSketchId(1),
        selection: rect_selection(100),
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
    let token = history.begin("Extrude1").unwrap();
    history
        .edit(&token, |snap, ids| {
            snap.create_sketch_prism("Extrude1", prism.clone(), ids)
        })
        .unwrap();
    history.commit(&token, false).unwrap();
    history
}

#[allow(clippy::too_many_arguments)]
fn add_boolean_extrude(
    history: &mut DocumentEditHistory,
    sketch_id: u64,
    name: &str,
    plane: SketchPlane,
    rect: [f64; 4],
    height: f64,
    target_key: Vec<u8>,
    is_cut: bool,
) -> FeatureId {
    let token = history.begin(name).unwrap();
    let mut created = None;
    history
        .edit(&token, |snap, ids| {
            let reserved = ids.allocate_sketch()?;
            let mut sketch = Sketch2D::default();
            let pts = [
                [rect[0], rect[2]],
                [rect[1], rect[2]],
                [rect[1], rect[3]],
                [rect[0], rect[3]],
            ];
            let mut pt_ids = Vec::with_capacity(4);
            for pos in pts {
                let id = ids.allocate_sketch_entity()?;
                sketch.add_point(id, pos).unwrap();
                pt_ids.push(id);
            }
            let mut line_ids = Vec::with_capacity(4);
            for i in 0..4 {
                let id = ids.allocate_sketch_entity()?;
                sketch
                    .add_line(id, [pt_ids[i], pt_ids[(i + 1) % 4]])
                    .unwrap();
                line_ids.push(id);
            }
            let sketch_name = format!("Sketch{sketch_id}");
            snap.sketches
                .add(reserved, &sketch_name, plane, sketch)
                .unwrap();
            solve(snap);
            let selection = SketchPrismSelection {
                outer: line_ids
                    .into_iter()
                    .map(|curve| SketchDirectedCurve {
                        curve,
                        reversed: false,
                    })
                    .collect(),
                holes: Vec::new(),
            };
            let prism = SketchPrismDefinition::from_recipe(&SketchPrismRecipe {
                end_faces: crate::feature::sketch_prism::EndFaceUse::default(),
                version: 1,
                sketch: reserved,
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
                cut_target: is_cut.then_some(target_key.clone()),
                join_target: (!is_cut).then_some(target_key.clone()),
                intersection_target: None,
                additional_target_bodies: Vec::new(),
                auto_boolean_operation: None,
            })
            .unwrap();
            let id = snap.create_sketch_prism(name, prism, ids)?;
            created = Some(id);
            Ok::<(), crate::tests::harness::oblikovati_model::history::HistoryError>(())
        })
        .unwrap();
    history.commit(&token, false).unwrap();
    created.unwrap()
}

fn add_mirror(
    history: &mut DocumentEditHistory,
    sources: Vec<FeatureId>,
    origin: [f64; 3],
    normal: [f64; 3],
) -> FeatureId {
    let def = MirrorDefinition::new(MirrorRecipe::v1_features(sources, origin, normal)).unwrap();
    let token = history.begin("Mirror1").unwrap();
    let mut created = None;
    history
        .edit(&token, |snap, ids| {
            let id = snap.create_mirrored_features("Mirror1", def.clone(), ids)?;
            created = Some(id);
            Ok::<(), crate::tests::harness::oblikovati_model::history::HistoryError>(())
        })
        .unwrap();
    history.commit(&token, false).unwrap();
    created.unwrap()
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

fn assert_all_healthy(
    eval: &crate::tests::harness::oblikovati_model::feature::part::PartFeatureEvaluation<
        crate::tests::harness::oblikovati_martensite::NamedSolid,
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
    eval: &crate::tests::harness::oblikovati_model::feature::part::PartFeatureEvaluation<
        crate::tests::harness::oblikovati_martensite::NamedSolid,
        crate::tests::harness::oblikovati_martensite::EvaluationFailure,
    >,
    feature: FeatureId,
    history: &DocumentEditHistory,
    doc: DocumentGuid,
) -> f64 {
    eval.body(feature).unwrap().volume(history, doc).unwrap()
}

#[test]
fn mirror_multiple_cuts_including_touching_cuts_succeeds() {
    let doc: DocumentGuid = DOC.parse().unwrap();
    // Base block: X in [-5, 5], Y in [-4, 4], Z in [0, 2] => volume = 160.
    let mut history = base_part(-5.0, 5.0, -4.0, 4.0, 2.0);
    let base_key = eval_doc(&history, doc)
        .body(FeatureId(1))
        .unwrap()
        .body_reference_key(&history, doc)
        .unwrap()
        .to_vec();

    // Two asymmetric cuts on X > 0 that share a coplanar face along Y = 1.
    let cut1 = add_boolean_extrude(
        &mut history,
        2,
        "Cut1",
        SketchPlane::xy(),
        [1.0, 3.0, -2.0, 1.0],
        2.0,
        base_key.clone(),
        true,
    );
    let cut2 = add_boolean_extrude(
        &mut history,
        3,
        "Cut2",
        SketchPlane::xy(),
        [2.0, 4.0, 1.0, 3.0],
        2.0,
        base_key,
        true,
    );
    let mirror = add_mirror(&mut history, vec![cut1, cut2], [0.0; 3], [1.0, 0.0, 0.0]);

    let eval = eval_doc(&history, doc);
    assert_all_healthy(&eval);
    let vol = volume_of(&eval, mirror, &history, doc);
    // 160 - 2 * (12 + 8) = 120.
    assert!((vol - 120.0).abs() < 1e-6, "expected 120.0, got {vol}");
}

#[test]
fn mirror_boss_and_cut_together_matches_hand_mirrored_volume() {
    let doc: DocumentGuid = DOC.parse().unwrap();
    // Base block: X in [-5, 5], Y in [-3, 3], Z in [0, 2] => volume = 120.
    let mut history = base_part(-5.0, 5.0, -3.0, 3.0, 2.0);
    let base_key = eval_doc(&history, doc)
        .body(FeatureId(1))
        .unwrap()
        .body_reference_key(&history, doc)
        .unwrap()
        .to_vec();

    // Boss on XY extruded to Z = 4: X in [2, 4], Y in [-1, 1] => +8 above base.
    let boss = add_boolean_extrude(
        &mut history,
        2,
        "Boss1",
        SketchPlane::xy(),
        [2.0, 4.0, -1.0, 1.0],
        4.0,
        base_key.clone(),
        false,
    );
    // Cut through boss and base: X in [2.5, 3.5], Y in [-0.5, 0.5], Z in [0, 4] => -4.
    let cut = add_boolean_extrude(
        &mut history,
        3,
        "Cut1",
        SketchPlane::xy(),
        [2.5, 3.5, -0.5, 0.5],
        4.0,
        base_key,
        true,
    );
    let mirror = add_mirror(&mut history, vec![boss, cut], [0.0; 3], [1.0, 0.0, 0.0]);

    let eval = eval_doc(&history, doc);
    assert_all_healthy(&eval);
    let vol = volume_of(&eval, mirror, &history, doc);
    // 120 + 2*8 - 2*4 = 128.
    assert!((vol - 128.0).abs() < 1e-6, "expected 128.0, got {vol}");
}

#[test]
fn mirror_symmetric_cut_is_clean_noop_without_health_error() {
    let doc: DocumentGuid = DOC.parse().unwrap();
    // Base block: X in [-5, 5], Y in [-3, 3], Z in [0, 2] => volume = 120.
    let mut history = base_part(-5.0, 5.0, -3.0, 3.0, 2.0);
    let base_key = eval_doc(&history, doc)
        .body(FeatureId(1))
        .unwrap()
        .body_reference_key(&history, doc)
        .unwrap()
        .to_vec();

    // Cut symmetric about YZ plane (X = 0): X in [-1, 1], Y in [-1, 1], Z in [0, 2] => -8.
    let sym_cut = add_boolean_extrude(
        &mut history,
        2,
        "SymCut",
        SketchPlane::xy(),
        [-1.0, 1.0, -1.0, 1.0],
        2.0,
        base_key.clone(),
        true,
    );
    let before = eval_doc(&history, doc);
    let before_faces = before
        .body(sym_cut)
        .unwrap()
        .face_reference_keys(&history, doc)
        .unwrap();

    let mirror = add_mirror(&mut history, vec![sym_cut], [0.0; 3], [1.0, 0.0, 0.0]);
    let after = eval_doc(&history, doc);
    assert_all_healthy(&after);
    let vol = volume_of(&after, mirror, &history, doc);
    assert!((vol - 112.0).abs() < 1e-6, "expected 112.0, got {vol}");
    let after_faces = after
        .body(mirror)
        .unwrap()
        .face_reference_keys(&history, doc)
        .unwrap();
    assert_eq!(before_faces, after_faces);
    assert_eq!(
        after
            .body(mirror)
            .unwrap()
            .body_reference_key(&history, doc)
            .unwrap(),
        base_key.as_slice()
    );
}

#[test]
fn mirror_symmetric_and_asymmetric_cut_applies_only_asymmetric_cut() {
    let doc: DocumentGuid = DOC.parse().unwrap();
    // Base block: X in [-5, 5], Y in [-3, 3], Z in [0, 2] => volume = 120.
    let mut history = base_part(-5.0, 5.0, -3.0, 3.0, 2.0);
    let base_key = eval_doc(&history, doc)
        .body(FeatureId(1))
        .unwrap()
        .body_reference_key(&history, doc)
        .unwrap()
        .to_vec();

    // Cut 1 is symmetric about YZ plane (-8), Cut 2 is asymmetric on X > 0 (-8).
    let sym_cut = add_boolean_extrude(
        &mut history,
        2,
        "SymCut",
        SketchPlane::xy(),
        [-1.0, 1.0, -1.0, 1.0],
        2.0,
        base_key.clone(),
        true,
    );
    let asym_cut = add_boolean_extrude(
        &mut history,
        3,
        "AsymCut",
        SketchPlane::xy(),
        [2.0, 4.0, -1.0, 1.0],
        2.0,
        base_key,
        true,
    );
    let mirror = add_mirror(
        &mut history,
        vec![sym_cut, asym_cut],
        [0.0; 3],
        [1.0, 0.0, 0.0],
    );

    let eval = eval_doc(&history, doc);
    assert_all_healthy(&eval);
    let vol = volume_of(&eval, mirror, &history, doc);
    // 120 - 8 (sym) - 2*8 (asym + mirrored asym) = 96.
    assert!((vol - 96.0).abs() < 1e-6, "expected 96.0, got {vol}");
}
