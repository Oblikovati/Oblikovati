// SPDX-License-Identifier: GPL-2.0-only
//! Certified Martensite B-rep replay tests for Part Freeform Cylinder (capped solid & open surface) (#3918).
#[allow(unused_imports)]
use crate::tests::harness::TestSnapshotExt as _;
use crate::tests::harness::document_snapshot;

use crate::tests::harness::oblikovati_martensite::{
    CertifiedNamedSolidEvaluator, PrismResolution, PrismResolutionPolicy,
};
use crate::tests::harness::oblikovati_model::{
    feature::{
        freeform::{FreeformCylinderDirection, FreeformCylinderSpec, FreeformDefinition},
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
fn open_cylinder_form_produces_certified_surface_body_when_finished() {
    let doc: DocumentGuid = DOC.parse().unwrap();
    let mut history = DocumentEditHistory::new(
        document_snapshot::empty_snapshot(),
        RecipeIdAllocator::default(),
    )
    .unwrap();
    let spec = FreeformCylinderSpec {
        plane: WorkPlaneReference::Origin(WorkPlaneOrigin::XY),
        center_cm: [0.0, 0.0],
        radius_cm: 5.0,
        height_cm: 5.0,
        diameter_faces: 5,
        height_faces: 2,
        direction: FreeformCylinderDirection::Symmetric,
        capped: false,
        symmetry_x: true,
        symmetry_y: false,
        symmetry_z: false,
    };
    let def = FreeformDefinition::from_cylinder(spec, false).unwrap();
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
            "expected certified surface body, health={:?}",
            eval_finished.health()
        )
    });
    assert!(
        body.is_surface(),
        "expected uncapped Freeform Cylinder to produce a surface body"
    );
}

#[test]
fn capped_cylinder_form_produces_certified_rounded_solid_body() {
    let doc: DocumentGuid = DOC.parse().unwrap();
    let mut history = DocumentEditHistory::new(
        document_snapshot::empty_snapshot(),
        RecipeIdAllocator::default(),
    )
    .unwrap();
    let spec = FreeformCylinderSpec {
        plane: WorkPlaneReference::Origin(WorkPlaneOrigin::XZ),
        center_cm: [0.0, 0.0],
        radius_cm: 8.0,
        height_cm: 5.0,
        diameter_faces: 4,
        height_faces: 2,
        direction: FreeformCylinderDirection::OneSide,
        capped: true,
        symmetry_x: false,
        symmetry_y: true,
        symmetry_z: true,
    };
    let def = FreeformDefinition::from_cylinder(spec, true).unwrap();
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
        .expect("expected certified capped cylinder solid");
    assert!(
        !body.is_surface(),
        "expected capped Freeform Cylinder to produce a solid body"
    );
    let key = body.body_reference_key(&history, doc).unwrap();
    let props = body.physical_properties(&history, doc, key).unwrap();
    // Sharp cylinder volume: pi * 8^2 * 5 ~= 1005.31 cm^3. The smooth surface of the cage has the
    // radius and the height of this cylinder, and round ends.
    assert!(
        props.geometry.volume > 750.0 && props.geometry.volume < 1006.0,
        "expected rounded capped cylinder volume in (750, 1006) cm^3, got {}",
        props.geometry.volume
    );
}
