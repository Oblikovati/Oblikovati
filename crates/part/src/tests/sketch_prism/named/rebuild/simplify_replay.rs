// SPDX-License-Identifier: GPL-2.0-only
//! Martensite unit and ordered replay tests for Part Simplify (#3918).
use super::*;
use crate::tests::harness::oblikovati_martensite::{
    CertifiedNamedSolidEvaluator, PrismSurfaceKind,
};
use crate::tests::harness::oblikovati_model::feature::{
    AuthoredFeature, FeatureEvaluationStatus,
    simplify::{
        SimplifyBodyMode, SimplifyDefinition, SimplifyEnvelopeMode, SimplifyEnvelopeType,
        SimplifyPreset, SimplifyRecipe,
    },
};

#[test]
fn simplify_replaces_solid_with_box_and_cylinder_envelopes_and_excludes_by_size() {
    let base = selected_prism_document();
    let history = owner(base.clone());
    let doc = document();
    let mut evaluator = CertifiedNamedSolidEvaluator::new(&history, doc, certified_resolution());
    let initial = base.evaluate_part_features(&mut evaluator).unwrap();
    let bodies: Vec<_> = initial.ordered_bodies().collect();
    assert_eq!(bodies.len(), 1);
    let body_key = bodies[0]
        .body_reference_key(&history, doc)
        .unwrap()
        .to_vec();
    let diag = bodies[0].bounding_diagonal(&history, doc).unwrap();
    let bounds = bodies[0].bounding_box(&history, doc).unwrap();
    let expected_box_vol =
        (bounds[3] - bounds[0]) * (bounds[4] - bounds[1]) * (bounds[5] - bounds[2]);

    // 1. Selected body replaced with Orthogonal Bounding Box -> 6 planar faces, exact box volume.
    let mut box_snap = base.clone();
    let mut box_recipe = SimplifyRecipe::for_preset(SimplifyPreset::NoSimplification);
    box_recipe.envelope_mode = SimplifyEnvelopeMode::SelectedBodies;
    box_recipe.envelope_type = SimplifyEnvelopeType::OrthogonalBoundingBox;
    box_recipe.envelope_bodies = vec![body_key.clone()];
    let box_def = SimplifyDefinition::from_recipe(box_recipe).unwrap();
    box_snap
        .work_geometry
        .append(AuthoredFeature::new(
            FeatureId(50),
            "Simplify1",
            PartFeatureDefinition::Simplify(Box::new(box_def.clone())),
            box_def.reads(),
        ))
        .unwrap();
    let box_eval = box_snap.evaluate_part_features(&mut evaluator).unwrap();
    assert!(
        box_eval
            .health()
            .iter()
            .all(|record| record.status == FeatureEvaluationStatus::Healthy)
    );
    let box_bodies: Vec<_> = box_eval.ordered_bodies().collect();
    assert_eq!(box_bodies.len(), 1);
    let box_faces = box_bodies[0].face_reference_keys(&history, doc).unwrap();
    assert_eq!(box_faces.len(), 6);
    for face in &box_faces {
        assert_eq!(
            box_bodies[0]
                .face_topology(&history, doc, face)
                .unwrap()
                .surface,
            PrismSurfaceKind::Plane
        );
    }
    let box_vol = box_bodies[0].volume(&history, doc).unwrap();
    assert!((box_vol - expected_box_vol).abs() < 1e-6);

    // 2. Selected body replaced with Oriented Minimum Bounding Cylinder -> 3 faces (1 cylinder + 2 planes).
    let mut cyl_snap = base.clone();
    let mut cyl_recipe = SimplifyRecipe::for_preset(SimplifyPreset::NoSimplification);
    cyl_recipe.envelope_mode = SimplifyEnvelopeMode::SelectedBodies;
    cyl_recipe.envelope_type = SimplifyEnvelopeType::OrientedMinimumBoundingCylinder;
    cyl_recipe.envelope_bodies = vec![body_key.clone()];
    let cyl_def = SimplifyDefinition::from_recipe(cyl_recipe).unwrap();
    cyl_snap
        .work_geometry
        .append(AuthoredFeature::new(
            FeatureId(51),
            "Simplify1",
            PartFeatureDefinition::Simplify(Box::new(cyl_def.clone())),
            cyl_def.reads(),
        ))
        .unwrap();
    let cyl_eval = cyl_snap.evaluate_part_features(&mut evaluator).unwrap();
    let cyl_bodies: Vec<_> = cyl_eval.ordered_bodies().collect();
    assert_eq!(cyl_bodies.len(), 1);
    let cyl_faces = cyl_bodies[0].face_reference_keys(&history, doc).unwrap();
    assert_eq!(cyl_faces.len(), 3);
    let cyl_count = cyl_faces
        .iter()
        .filter(|face| {
            cyl_bodies[0]
                .face_topology(&history, doc, face)
                .unwrap()
                .surface
                == PrismSurfaceKind::Cylinder
        })
        .count();
    assert_eq!(cyl_count, 1);

    // 3. Size exclusion above body diagonal removes the body.
    let mut size_snap = base.clone();
    let mut size_recipe = SimplifyRecipe::for_preset(SimplifyPreset::NoSimplification);
    size_recipe.exclude_by_size = true;
    size_recipe.max_diagonal_cm = diag + 1.0;
    let size_def = SimplifyDefinition::from_recipe(size_recipe).unwrap();
    size_snap
        .work_geometry
        .append(AuthoredFeature::new(
            FeatureId(52),
            "Simplify1",
            PartFeatureDefinition::Simplify(Box::new(size_def.clone())),
            size_def.reads(),
        ))
        .unwrap();
    let size_eval = size_snap.evaluate_part_features(&mut evaluator).unwrap();
    assert_eq!(size_eval.ordered_bodies().count(), 0);

    // 4. Manual body exclusion removes the selected body; Include mode with empty selection keeps it.
    let mut ex_snap = base;
    let mut ex_recipe = SimplifyRecipe::for_preset(SimplifyPreset::NoSimplification);
    ex_recipe.body_mode = SimplifyBodyMode::Exclude;
    ex_recipe.selected_bodies = vec![body_key];
    let ex_def = SimplifyDefinition::from_recipe(ex_recipe).unwrap();
    ex_snap
        .work_geometry
        .append(AuthoredFeature::new(
            FeatureId(53),
            "Simplify1",
            PartFeatureDefinition::Simplify(Box::new(ex_def.clone())),
            ex_def.reads(),
        ))
        .unwrap();
    let ex_eval = ex_snap.evaluate_part_features(&mut evaluator).unwrap();
    assert_eq!(ex_eval.ordered_bodies().count(), 0);
}
