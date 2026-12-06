// SPDX-License-Identifier: GPL-2.0-only
//! Certified Martensite B-rep replay tests for Part Freeform Box (#3918).
#[allow(unused_imports)]
use crate::tests::harness::TestSnapshotExt as _;
use crate::tests::harness::document_snapshot;

use crate::tests::harness::oblikovati_martensite::{
    CertifiedNamedSolidEvaluator, PrismResolution, PrismResolutionPolicy,
};
use crate::tests::harness::oblikovati_model::{
    feature::{
        freeform::{FreeformBoxDirection, FreeformBoxSpec, FreeformDefinition, FreeformPrimitive},
        work_plane::{WorkPlaneOrigin, WorkPlaneReference},
    },
    history::DocumentEditHistory,
    identity::{DocumentGuid, RecipeIdAllocator},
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

#[test]
fn unfinished_form_produces_no_solid_until_finished() {
    let doc: DocumentGuid = DOC.parse().unwrap();
    let mut history = DocumentEditHistory::new(
        document_snapshot::empty_snapshot(),
        RecipeIdAllocator::default(),
    )
    .unwrap();
    let def = FreeformDefinition::from_box(FreeformBoxSpec::default(), false).unwrap();
    let tok = history.begin("Create Form1").unwrap();
    let form_id = history
        .edit(&tok, |snapshot, ids| {
            snapshot.create_freeform("Form1", def.clone(), ids)
        })
        .unwrap();
    history.commit(&tok, false).unwrap();

    let mut evaluator =
        CertifiedNamedSolidEvaluator::with_optional_policy(&history, doc, Some(resolution()));
    let eval_unfinished = evaluator
        .evaluate_private_candidate(history.snapshot())
        .unwrap();
    assert!(eval_unfinished.body(form_id).is_none());

    let tok2 = history.begin("Finish Freeform").unwrap();
    history
        .edit(&tok2, |snapshot, _| {
            snapshot.edit_freeform(form_id, def.with_finished(true))
        })
        .unwrap();
    history.commit(&tok2, false).unwrap();

    let mut evaluator =
        CertifiedNamedSolidEvaluator::with_optional_policy(&history, doc, Some(resolution()));
    let eval_finished = evaluator
        .evaluate_private_candidate(history.snapshot())
        .unwrap();
    let body = eval_finished.body(form_id).unwrap_or_else(|| {
        panic!(
            "expected certified solid body, health={:?}",
            eval_finished.health()
        )
    });
    let key = body.body_reference_key(&history, doc).unwrap();
    let props = body.physical_properties(&history, doc, key).unwrap();
    // Rounded 7.5 x 5.0 x 2.5 cm box has volume strictly less than sharp 93.75 cm^3 and > 70 cm^3.
    assert!(
        props.geometry.volume > 70.0 && props.geometry.volume < 93.75,
        "expected rounded box volume in (70, 93.75) cm^3, got {}",
        props.geometry.volume
    );
}

#[test]
fn symmetric_and_multi_primitive_form_replays_cleanly() {
    let doc: DocumentGuid = DOC.parse().unwrap();
    let mut history = DocumentEditHistory::new(
        document_snapshot::empty_snapshot(),
        RecipeIdAllocator::default(),
    )
    .unwrap();
    let first = FreeformBoxSpec {
        plane: WorkPlaneReference::Origin(WorkPlaneOrigin::XY),
        center_cm: [0.0, 0.0],
        length_cm: 7.5,
        width_cm: 5.0,
        height_cm: 2.5,
        length_faces: 3,
        width_faces: 2,
        height_faces: 2,
        direction: FreeformBoxDirection::Symmetric,
        symmetry_length: true,
        symmetry_width: false,
        symmetry_height: false,
    };
    let second = FreeformBoxSpec {
        center_cm: [12.0, 0.0],
        length_cm: 15.0,
        ..FreeformBoxSpec::default()
    };
    let def = FreeformDefinition::from_box(first, true)
        .unwrap()
        .with_appended_primitive(FreeformPrimitive::Box(second))
        .unwrap();
    let tok = history.begin("Create Form1").unwrap();
    let form_id = history
        .edit(&tok, |snapshot, ids| {
            snapshot.create_freeform("Form1", def, ids)
        })
        .unwrap();
    history.commit(&tok, false).unwrap();

    let mut evaluator =
        CertifiedNamedSolidEvaluator::with_optional_policy(&history, doc, Some(resolution()));
    let eval = evaluator
        .evaluate_private_candidate(history.snapshot())
        .unwrap();
    let body = eval
        .body(form_id)
        .expect("expected certified multi-box freeform solid");
    let key = body.body_reference_key(&history, doc).unwrap();
    let props = body.physical_properties(&history, doc, key).unwrap();
    assert!(
        props.geometry.volume > 200.0,
        "expected combined two-box freeform volume > 200 cm^3, got {}",
        props.geometry.volume
    );
}
