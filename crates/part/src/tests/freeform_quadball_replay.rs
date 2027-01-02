// SPDX-License-Identifier: GPL-2.0-only
//! Certified Martensite B-rep replay tests for Part Freeform Quadball (#3918).
#[allow(unused_imports)]
use crate::tests::harness::TestSnapshotExt as _;
use crate::tests::harness::document_snapshot;

use crate::tests::harness::oblikovati_martensite::{
    CertifiedNamedSolidEvaluator, PrismResolution, PrismResolutionPolicy,
};
use crate::tests::harness::oblikovati_model::{
    feature::{
        freeform::{FreeformBoxSpec, FreeformDefinition, FreeformPrimitive, FreeformQuadballSpec},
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

#[test]
fn quadball_replays_as_a_solid_near_its_sphere() {
    let doc: DocumentGuid = DOC.parse().unwrap();
    let mut history = DocumentEditHistory::new(
        document_snapshot::empty_snapshot(),
        RecipeIdAllocator::default(),
    )
    .unwrap();
    let spec = FreeformQuadballSpec {
        plane: WorkPlaneReference::Origin(WorkPlaneOrigin::XY),
        center_cm: [0.0, 0.0],
        radius_cm: 3.0,
        faces: 3,
        symmetry_x: true,
        symmetry_y: true,
        symmetry_z: true,
    };
    let def = FreeformDefinition::from_quadball(spec, true).unwrap();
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
            "expected certified quadball solid body, health={:?}",
            eval.health()
        )
    });
    let key = body.body_reference_key(&history, doc).unwrap();
    let props = body.physical_properties(&history, doc, key).unwrap();
    let expected = (4.0 / 3.0) * PI * 27.0;
    assert!(!body.is_surface(), "expected a solid");
    // The smooth surface meets the sphere at the vertices of the cage only.
    assert!(
        (props.geometry.volume - expected).abs() < 0.01 * expected,
        "expected sphere volume ~{expected:.3} cm^3, got {}",
        props.geometry.volume
    );
}

#[test]
fn box_plus_quadball_form_replays_cleanly_on_finish() {
    let doc: DocumentGuid = DOC.parse().unwrap();
    let mut history = DocumentEditHistory::new(
        document_snapshot::empty_snapshot(),
        RecipeIdAllocator::default(),
    )
    .unwrap();
    let quadball = FreeformQuadballSpec {
        plane: WorkPlaneReference::Origin(WorkPlaneOrigin::XZ),
        center_cm: [12.0, 0.0],
        radius_cm: 3.0,
        faces: 2,
        symmetry_x: false,
        symmetry_y: false,
        symmetry_z: false,
    };
    let def = FreeformDefinition::from_box(FreeformBoxSpec::default(), false)
        .unwrap()
        .with_appended_primitive(FreeformPrimitive::Quadball(quadball))
        .unwrap();
    let tok = history.begin("Create Form1").unwrap();
    let form_id = history
        .edit(&tok, |snapshot, ids| {
            snapshot.create_freeform("Form1", def.clone(), ids)
        })
        .unwrap();
    history.commit(&tok, false).unwrap();

    let mut evaluator =
        CertifiedNamedSolidEvaluator::with_optional_policy(&history, doc, Some(resolution()));
    let unfinished = evaluator
        .evaluate_private_candidate(history.snapshot())
        .unwrap();
    assert!(unfinished.body(form_id).is_none());

    let tok2 = history.begin("Finish Freeform").unwrap();
    history
        .edit(&tok2, |snapshot, _| {
            snapshot.edit_freeform(form_id, def.with_finished(true))
        })
        .unwrap();
    history.commit(&tok2, false).unwrap();

    let mut evaluator =
        CertifiedNamedSolidEvaluator::with_optional_policy(&history, doc, Some(resolution()));
    let finished = evaluator
        .evaluate_private_candidate(history.snapshot())
        .unwrap();
    let body = finished
        .body(form_id)
        .expect("expected certified Box+Quadball freeform solid");
    let key = body.body_reference_key(&history, doc).unwrap();
    let props = body.physical_properties(&history, doc, key).unwrap();
    // Rounded box (~80 cm^3) + r=3 cm sphere (~113.1 cm^3) > 180 cm^3.
    assert!(
        props.geometry.volume > 180.0,
        "expected combined Box+Quadball volume > 180 cm^3, got {}",
        props.geometry.volume
    );
}
