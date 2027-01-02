// SPDX-License-Identifier: GPL-2.0-only
//! Martensite replay tests for Part Surface Sculpt (v73/v63, #3918).
use super::*;
use crate::tests::harness::oblikovati_martensite::preview_sculpt_curves;
use crate::tests::harness::oblikovati_model::feature::{
    freeform::{
        FreeformBoxSpec, FreeformCylinderDirection, FreeformCylinderSpec, FreeformDefinition,
        FreeformPrimitive, FreeformRecipe, FreeformSphereSpec,
    },
    sculpt::{
        SculptDefinition, SculptOperation, SculptRecipe, SculptSurfaceSelection, SculptSurfaceSide,
    },
    work_plane::{WorkPlaneOrigin, WorkPlaneReference},
};

fn finished_freeform(primitive: FreeformPrimitive) -> FreeformDefinition {
    FreeformDefinition::from_recipe(FreeformRecipe {
        version: crate::feature::freeform::FORM_VERSION,
        primitives: vec![primitive],
        thickens: Vec::new(),
        finished: true,
    })
    .unwrap()
}

#[test]
fn sculpt_remove_sphere_with_open_cylinder_consumes_both_and_emits_section_curves() {
    let mut history = owner(selected_prism_document());
    let doc = document();

    // Form1: default Box, Form2: 60 mm-radius Sphere at origin, Form3: uncapped 50 mm-radius 50 mm-tall Cylinder.
    let token = history.begin("Create Freeform Bodies").unwrap();
    let form1_id = history
        .edit(&token, |snap, ids| {
            snap.create_freeform(
                "Form1",
                finished_freeform(FreeformPrimitive::Box(FreeformBoxSpec::default())),
                ids,
            )
        })
        .unwrap();
    let form2_id = history
        .edit(&token, |snap, ids| {
            let sphere = FreeformSphereSpec {
                radius_cm: 6.0,
                ..Default::default()
            };
            snap.create_freeform(
                "Form2",
                finished_freeform(FreeformPrimitive::Sphere(sphere)),
                ids,
            )
        })
        .unwrap();
    let form3_id = history
        .edit(&token, |snap, ids| {
            let cyl = FreeformCylinderSpec {
                plane: WorkPlaneReference::Origin(WorkPlaneOrigin::XY),
                radius_cm: 5.0,
                height_cm: 5.0,
                direction: FreeformCylinderDirection::OneSide,
                capped: false,
                ..Default::default()
            };
            snap.create_freeform(
                "Form3",
                finished_freeform(FreeformPrimitive::Cylinder(cyl)),
                ids,
            )
        })
        .unwrap();
    history.commit(&token, false).unwrap();

    let mut evaluator = CertifiedNamedSolidEvaluator::new(&history, doc, certified_resolution());
    let before = history
        .snapshot()
        .evaluate_part_features(&mut evaluator)
        .unwrap();
    assert_eq!(before.ordered_bodies().count(), 4);
    let sphere_body = before.body(form2_id).unwrap();
    let cyl_body = before.body(form3_id).unwrap();
    assert!(!sphere_body.is_surface());
    assert!(cyl_body.is_surface());

    // Exact BRepAlgoAPISection preview curves must be found along Z ≈ 3.3166 cm.
    let report = preview_sculpt_curves(Some(sphere_body), &[cyl_body], &history, doc).unwrap();
    assert!(
        report.curve_count > 0 && !report.section_polylines.is_empty(),
        "expected non-empty intersection curves between 60mm sphere and 50mm cylinder"
    );
    let sample_z = report.section_polylines[0][0][2];
    let expected_z = (6.0_f64 * 6.0 - 5.0 * 5.0).sqrt();
    assert!(
        (sample_z - expected_z).abs() < 0.05,
        "expected intersection Z ≈ {expected_z:.4} cm, got {sample_z:.4} cm"
    );

    let sphere_key = sphere_body
        .body_reference_key(&history, doc)
        .unwrap()
        .to_vec();
    let cyl_key = cyl_body.body_reference_key(&history, doc).unwrap().to_vec();
    let sculpt_def = SculptDefinition::from_recipe(SculptRecipe {
        version: 1,
        operation: SculptOperation::Remove,
        surfaces: vec![SculptSurfaceSelection {
            body: cyl_key,
            side: SculptSurfaceSide::Direction1,
        }],
        target_solid: Some(sphere_key),
    })
    .unwrap();

    let token = history.begin("Sculpt").unwrap();
    let sculpt_id = history
        .edit(&token, |snap, ids| {
            snap.create_sculpt("Sculpt1", sculpt_def, ids)
        })
        .unwrap();
    history.commit(&token, false).unwrap();

    // Form3 must be marked hidden (greyed in browser).
    assert!(
        !history
            .snapshot()
            .work_geometry
            .get(form3_id)
            .unwrap()
            .is_visible(),
        "expected Form3 to be hidden after Sculpt1"
    );

    // Part replay after Sculpt1 leaves only Form1 (box); Form2 (sphere) and Form3 (surface) are consumed.
    let mut evaluator = CertifiedNamedSolidEvaluator::new(&history, doc, certified_resolution());
    let after = history
        .snapshot()
        .evaluate_part_features(&mut evaluator)
        .unwrap();
    assert!(
        after.health().iter().all(|h| matches!(
            h.status,
            crate::tests::harness::oblikovati_model::feature::FeatureEvaluationStatus::Healthy
        )),
        "expected all features healthy after Sculpt1, got {:?}",
        after.health()
    );
    assert_eq!(after.ordered_bodies().count(), 2);
    assert!(after.body(form1_id).is_some());
    assert!(after.body(form2_id).is_none());
    assert!(after.body(form3_id).is_none());
    assert!(after.body(sculpt_id).is_none());

    // Persistence roundtrip check.
    let program = history.snapshot().work_geometry.part_recipe().unwrap();
    let sculpt_entry = program
        .features
        .iter()
        .find(|f| f.name == "Sculpt1")
        .unwrap();
    assert_eq!(sculpt_entry.definition.version, 63);
    let restored =
        crate::tests::harness::oblikovati_model::feature::FeatureSequence::from_part_recipe(
            &program,
        )
        .unwrap();
    assert_eq!(
        restored.get(sculpt_id).unwrap().definition(),
        history
            .snapshot()
            .work_geometry
            .get(sculpt_id)
            .unwrap()
            .definition()
    );
}
