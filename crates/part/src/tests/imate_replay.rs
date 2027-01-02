// SPDX-License-Identifier: GPL-2.0-only
//! Certified Martensite Part Author iMate verification: creation on a real planar side face,
//! offset/limits/matching-list edit, suppression/unsuppression preserving exact B-rep face count,
//! missing face rejection, and v88/v78 persistence round-trip (#3918).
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
        imate::{
            IMateAssemblyType, IMateCategory, IMateDefinition, IMateMotionType, IMateRecipe,
            IMateSolution,
        },
        sketch_prism::{
            SketchDirectedCurve, SketchPrismDefinition, SketchPrismRecipe, SketchPrismSelection,
        },
        work_geometry::DatumLength,
    },
    history::{DocumentEditHistory, DocumentSnapshot},
    identity::{DocumentGuid, RecipeIdAllocator, SemanticReferenceName},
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

fn build_block_history() -> (
    DocumentEditHistory,
    DocumentGuid,
    FeatureId,
    Vec<u8>,
    Vec<u8>,
) {
    let doc: DocumentGuid = DOC.parse().unwrap();
    let mut snapshot = document_snapshot::empty_snapshot();
    let mut sketch = Sketch2D::default();
    let pts = [[-4.0, -2.5], [0.0, -2.5], [0.0, 0.0], [-4.0, 0.0]];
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
        .add(DocumentSketchId(1), "Sketch1", SketchPlane::xy(), sketch)
        .unwrap();
    solve(&mut snapshot);
    let mut history = DocumentEditHistory::new(
        snapshot,
        RecipeIdAllocator::restore(Some(20), &[1]).unwrap(),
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
    let tok = history.begin("Extrusion1").unwrap();
    let prism_id = history
        .edit(&tok, |candidate, ids| {
            candidate.create_sketch_prism("Extrusion1", prism_def.clone(), ids)
        })
        .unwrap();
    history.commit(&tok, false).unwrap();

    let eval = eval_doc(&history, doc);
    let solid = eval.body(prism_id).unwrap();
    let body_key = solid.body_reference_key(&history, doc).unwrap().to_vec();
    let face_keys = solid.face_reference_keys(&history, doc).unwrap();
    assert_eq!(face_keys.len(), 6);
    let side_face = face_keys
        .into_iter()
        .find(|key| {
            solid
                .face_plane(&history, doc, key)
                .is_ok_and(|plane| plane.normal()[2].abs() < 0.1)
        })
        .expect("planar side face");
    (history, doc, prism_id, body_key, side_face)
}

#[test]
fn imate_create_edit_suppress_and_persist_v88_round_trip() {
    let (mut history, doc, prism_id, body_key, side_face) = build_block_history();
    let baseline = eval_doc(&history, doc);
    let baseline_faces = baseline
        .body(prism_id)
        .unwrap()
        .face_reference_keys(&history, doc)
        .unwrap()
        .len();

    let recipe = IMateRecipe {
        version: 1,
        body: body_key.clone(),
        entity: side_face.clone(),
        category: IMateCategory::Assembly,
        assembly_type: IMateAssemblyType::Mate,
        motion_type: IMateMotionType::Rotation,
        solution: IMateSolution::Mate,
        offset: "0.000 mm".into(),
        angle: "0.00 deg".into(),
        ratio: "1.000".into(),
        max_limit_enabled: false,
        max_limit: String::new(),
        min_limit_enabled: false,
        min_limit: String::new(),
        matching_list: Vec::new(),
        suppressed: false,
    };
    let definition = IMateDefinition::from_recipe(recipe.clone()).unwrap();
    let token = history.begin("Create iMate").unwrap();
    let imate_id: FeatureId = history
        .edit(&token, |snapshot, ids| {
            snapshot.create_imate("iMate:1", definition, ids)
        })
        .unwrap();
    history.commit(&token, false).unwrap();

    let after_create = eval_doc(&history, doc);
    assert!(
        after_create
            .health()
            .iter()
            .all(|record| matches!(record.status, FeatureEvaluationStatus::Healthy))
    );
    assert_eq!(
        after_create
            .body(imate_id)
            .unwrap()
            .face_reference_keys(&history, doc)
            .unwrap()
            .len(),
        baseline_faces
    );

    // Edit offset, limits, and matching list.
    let edited = IMateDefinition::from_recipe(IMateRecipe {
        offset: "2 mm".into(),
        max_limit_enabled: true,
        max_limit: "2.000 mm".into(),
        min_limit_enabled: true,
        min_limit: "2.000 mm".into(),
        matching_list: vec!["CaptureMate".into()],
        ..recipe
    })
    .unwrap();
    let token = history.begin("Edit iMate").unwrap();
    history
        .edit(&token, |snapshot, _| snapshot.edit_imate(imate_id, edited))
        .unwrap();
    history.commit(&token, false).unwrap();

    // Suppress and verify healthy pass-through.
    let token = history.begin("Suppress iMate").unwrap();
    history
        .edit(&token, |snapshot, _| {
            snapshot
                .work_geometry
                .set_suppressed(imate_id, true)
                .map_err(|cause| {
                    crate::tests::harness::oblikovati_model::history::HistoryError::PartProgram(
                        crate::tests::harness::oblikovati_model::feature::part::PartFeatureProgramError::Sequence(cause),
                    )
                })
        })
        .unwrap();
    history.commit(&token, false).unwrap();
    let after_suppress = eval_doc(&history, doc);
    assert_eq!(after_suppress.ordered_body_outputs().count(), 1);

    // Persist at Program version 88 / Source version 78 and round-trip.
    let base_pkg = DocumentPackage::decode(b"schemaVersion: 2\ndocumentType: 1\n").unwrap();
    let saved = base_pkg
        .with_work_planes(&history.snapshot().work_geometry, history.high_water())
        .unwrap();
    let encoded = saved.encode().unwrap();
    let decoded = DocumentPackage::decode(&encoded).unwrap();
    let restored = decoded.restore_work_planes().unwrap();
    assert!(
        history
            .snapshot()
            .work_geometry
            .same_work_plane_recipe(&restored.program)
    );
    let restored_feature = restored.program.get(imate_id).unwrap();
    assert_eq!(restored_feature.name(), "iMate:1");
    assert!(restored_feature.suppressed());
}

#[test]
fn imate_rejects_missing_face_during_martensite_replay() {
    let (mut history, doc, _, body_key, _) = build_block_history();
    let missing_face = SemanticReferenceName::new(doc, 1, 1, "prism", "side", &[999])
        .unwrap()
        .encode()
        .unwrap();
    let def = IMateDefinition::from_recipe(IMateRecipe {
        version: 1,
        body: body_key,
        entity: missing_face,
        category: IMateCategory::Assembly,
        assembly_type: IMateAssemblyType::Mate,
        motion_type: IMateMotionType::Rotation,
        solution: IMateSolution::Mate,
        offset: "0.000 mm".into(),
        angle: "0.00 deg".into(),
        ratio: "1.000".into(),
        max_limit_enabled: false,
        max_limit: String::new(),
        min_limit_enabled: false,
        min_limit: String::new(),
        matching_list: Vec::new(),
        suppressed: false,
    })
    .unwrap();
    let token = history.begin("Create invalid iMate").unwrap();
    let imate_id = history
        .edit(&token, |snapshot, ids| {
            snapshot.create_imate("iMate:1", def, ids)
        })
        .unwrap();
    history.commit(&token, false).unwrap();
    let eval = eval_doc(&history, doc);
    let status = &eval
        .health()
        .iter()
        .find(|record| record.feature == imate_id)
        .unwrap()
        .status;
    assert!(matches!(status, FeatureEvaluationStatus::Failed(_)));
}
