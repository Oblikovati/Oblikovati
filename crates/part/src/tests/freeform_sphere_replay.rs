// SPDX-License-Identifier: GPL-2.0-only
//! Certified Martensite B-rep replay tests for Part Freeform Sphere (#3918).
#[allow(unused_imports)]
use crate::tests::harness::TestSnapshotExt as _;
use crate::tests::harness::document_snapshot;

use crate::tests::harness::oblikovati_martensite::{
    CertifiedNamedSolidEvaluator, PrismResolution, PrismResolutionPolicy,
};
use crate::tests::harness::oblikovati_model::{
    feature::{
        freeform::{FreeformBoxSpec, FreeformDefinition, FreeformPrimitive, FreeformSphereSpec},
        work_plane::{WorkPlaneOrigin, WorkPlaneReference},
    },
    history::DocumentEditHistory,
    identity::{DocumentGuid, RecipeIdAllocator},
};
use std::f64::consts::PI;

const DOC: &str = "22222222-3333-4444-5555-666666666666";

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
fn freeform_sphere_replays_with_certified_analytic_volume() {
    let doc: DocumentGuid = DOC.parse().unwrap();
    let mut history = DocumentEditHistory::new(
        document_snapshot::empty_snapshot(),
        RecipeIdAllocator::default(),
    )
    .unwrap();
    let spec = FreeformSphereSpec::default();
    let def = FreeformDefinition::from_sphere(spec, false).unwrap();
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
            "expected certified freeform sphere solid, health={:?}",
            eval_finished.health()
        )
    });
    let key = body.body_reference_key(&history, doc).unwrap();
    let props = body.physical_properties(&history, doc, key).unwrap();
    let expected = (4.0 / 3.0) * PI * 5.0_f64.powi(3);
    assert!(
        (props.geometry.volume - expected).abs() < expected * 0.01,
        "expected sphere volume near {expected:.3} cm^3, got {:.3}",
        props.geometry.volume
    );
}

#[test]
fn box_plus_sphere_compound_form_replays_cleanly() {
    let doc: DocumentGuid = DOC.parse().unwrap();
    let mut history = DocumentEditHistory::new(
        document_snapshot::empty_snapshot(),
        RecipeIdAllocator::default(),
    )
    .unwrap();
    let sphere = FreeformSphereSpec {
        plane: WorkPlaneReference::Origin(WorkPlaneOrigin::XZ),
        center_cm: [15.0, 0.0],
        radius_cm: 5.0,
        longitude: 5,
        latitude: 5,
        symmetry_x: true,
        symmetry_y: false,
        symmetry_z: false,
    };
    let def = FreeformDefinition::from_box(FreeformBoxSpec::default(), true)
        .unwrap()
        .with_appended_primitive(FreeformPrimitive::Sphere(sphere))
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
    let body = eval.body(form_id).unwrap_or_else(|| {
        panic!(
            "expected certified box+sphere compound solid, health={:?}",
            eval.health()
        )
    });
    let key = body.body_reference_key(&history, doc).unwrap();
    let props = body.physical_properties(&history, doc, key).unwrap();
    let sphere_vol = (4.0 / 3.0) * PI * 5.0_f64.powi(3);
    assert!(
        props.geometry.volume > sphere_vol + 70.0,
        "expected combined box+sphere volume > {:.2}, got {:.2}",
        sphere_vol + 70.0,
        props.geometry.volume
    );
}
