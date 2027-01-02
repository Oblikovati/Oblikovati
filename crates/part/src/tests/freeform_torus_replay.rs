// SPDX-License-Identifier: GPL-2.0-only
//! Certified Martensite B-rep replay tests for Part Freeform Torus (#3918).
#[allow(unused_imports)]
use crate::tests::harness::TestSnapshotExt as _;
use crate::tests::harness::document_snapshot;

use crate::tests::harness::oblikovati_martensite::{
    CertifiedNamedSolidEvaluator, PrismResolution, PrismResolutionPolicy,
};
use crate::tests::harness::oblikovati_model::{
    feature::{
        freeform::{FreeformDefinition, FreeformPrimitive, FreeformTorusSpec},
        work_plane::{WorkPlaneOrigin, WorkPlaneReference},
    },
    history::DocumentEditHistory,
    identity::{DocumentGuid, RecipeIdAllocator},
};
use std::f64::consts::PI;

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

fn analytic_torus_volume(major_cm: f64, minor_cm: f64) -> f64 {
    2.0 * PI * PI * major_cm * minor_cm * minor_cm
}

#[test]
fn unfinished_torus_produces_no_solid_until_finished() {
    let doc: DocumentGuid = DOC.parse().unwrap();
    let mut history = DocumentEditHistory::new(
        document_snapshot::empty_snapshot(),
        RecipeIdAllocator::default(),
    )
    .unwrap();
    let spec = FreeformTorusSpec::default();
    let def = FreeformDefinition::from_torus(spec.clone(), false).unwrap();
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
            "expected certified torus solid body, health={:?}",
            eval_finished.health()
        )
    });
    let key = body.body_reference_key(&history, doc).unwrap();
    let props = body.physical_properties(&history, doc, key).unwrap();
    let expected = analytic_torus_volume(spec.radius_cm, spec.ring_cm);
    assert!(!body.is_surface(), "expected a solid");
    // The smooth surface meets the torus at the vertices, and is inside of it between them.
    let share = props.geometry.volume / expected;
    assert!(
        (0.95..1.0).contains(&share),
        "expected torus volume ~{expected:.4} cm^3, got {:.4}",
        props.geometry.volume
    );
}

#[test]
fn multi_primitive_torus_compound_replays_cleanly() {
    let doc: DocumentGuid = DOC.parse().unwrap();
    let mut history = DocumentEditHistory::new(
        document_snapshot::empty_snapshot(),
        RecipeIdAllocator::default(),
    )
    .unwrap();
    let first = FreeformTorusSpec {
        plane: WorkPlaneReference::Origin(WorkPlaneOrigin::XY),
        center_cm: [0.0, 0.0],
        radius_cm: 5.0,
        ring_cm: 1.2,
        radius_faces: 9,
        ring_faces: 5,
        symmetry_x: true,
        symmetry_y: false,
        symmetry_z: false,
    };
    let second = FreeformTorusSpec {
        plane: WorkPlaneReference::Origin(WorkPlaneOrigin::XZ),
        center_cm: [20.0, 0.0],
        radius_cm: 8.0,
        ring_cm: 2.5,
        radius_faces: 8,
        ring_faces: 4,
        symmetry_x: false,
        symmetry_y: true,
        symmetry_z: true,
    };
    let expected = analytic_torus_volume(first.radius_cm, first.ring_cm)
        + analytic_torus_volume(second.radius_cm, second.ring_cm);
    let def = FreeformDefinition::from_torus(first, true)
        .unwrap()
        .with_appended_primitive(FreeformPrimitive::Torus(second))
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
        .expect("expected certified multi-torus freeform solid");
    let key = body.body_reference_key(&history, doc).unwrap();
    let props = body.physical_properties(&history, doc, key).unwrap();
    assert!(!body.is_surface(), "expected a solid");
    let share = props.geometry.volume / expected;
    assert!(
        (0.95..1.0).contains(&share),
        "expected combined two-torus volume ~{expected:.4} cm^3, got {:.4}",
        props.geometry.volume
    );
}
