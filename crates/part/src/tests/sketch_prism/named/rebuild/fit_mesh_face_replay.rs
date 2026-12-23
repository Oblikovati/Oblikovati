// SPDX-License-Identifier: GPL-2.0-only
//! Martensite unit and ordered replay tests for Part Surface Fit Mesh Face (#3918).
use super::*;
use crate::tests::harness::oblikovati_martensite::{
    CertifiedNamedSolidEvaluator, PrismSurfaceKind,
};
use crate::tests::harness::oblikovati_model::feature::{
    AuthoredFeature, FeatureEvaluationStatus,
    fit_mesh_face::{FitMeshFaceDefinition, FitMeshFaceRecipe, FitMeshFaceType},
    imported_model::{
        ImportMode, ImportedFileKind, ImportedModelDefinition, ImportedModelRecipe,
        StlImportOptions, StlImportUnits,
    },
};
use std::path::PathBuf;

fn tetrahedron_stl_path() -> PathBuf {
    PathBuf::from("/mnt/vininas-projects/MCAD-Scenarios/fixtures/cad/import/tetrahedron-20.stl")
}

fn imported_tetrahedron_snapshot() -> (DocumentSnapshot, Vec<u8>, Vec<Vec<u8>>) {
    let mut snapshot = selected_prism_document();
    snapshot.work_geometry = Default::default();
    snapshot.sketches = Default::default();
    let stl_path = tetrahedron_stl_path();
    let import_def = ImportedModelDefinition::from_recipe(&ImportedModelRecipe {
        version: 1,
        source_path: stl_path.to_string_lossy().into_owned(),
        source_name: "tetrahedron-20.stl".into(),
        source_file: None,
        file_kind: ImportedFileKind::Stl,
        import_mode: ImportMode::ConvertModel,
        body_names: vec!["tetrahedron".into()],
        link_suppressed: false,
        link_broken: false,
        unit_scale: StlImportUnits::Millimeter.scale_to_cm(0.1),
        stl_options: Some(StlImportOptions::default()),
        step_options: None,
    })
    .unwrap();
    snapshot
        .work_geometry
        .append(AuthoredFeature::new(
            FeatureId(1),
            "tetrahedron-20.stl",
            PartFeatureDefinition::ImportedModel(Box::new(import_def)),
            Default::default(),
        ))
        .unwrap();
    let history = owner(snapshot.clone());
    let doc = document();
    let mut evaluator = CertifiedNamedSolidEvaluator::new(&history, doc, certified_resolution());
    let eval = snapshot.evaluate_part_features(&mut evaluator).unwrap();
    let mesh_body = eval.body(FeatureId(1)).unwrap();
    let body_key = mesh_body
        .body_reference_key(&history, doc)
        .unwrap()
        .to_vec();
    let face_keys = mesh_body.face_reference_keys(&history, doc).unwrap();
    assert_eq!(face_keys.len(), 4, "tetrahedron STL should have 4 facets");
    (snapshot, body_key, face_keys)
}

#[test]
fn fit_mesh_face_evaluates_all_surface_types_and_roundtrips_v78() {
    if !tetrahedron_stl_path().exists() {
        return;
    }
    let (base_snapshot, body_key, face_keys) = imported_tetrahedron_snapshot();
    let cases = [
        (FitMeshFaceType::Automatic, PrismSurfaceKind::Plane),
        (FitMeshFaceType::Plane, PrismSurfaceKind::Plane),
        (FitMeshFaceType::Cylinder, PrismSurfaceKind::Cylinder),
        (FitMeshFaceType::Cone, PrismSurfaceKind::Cone),
        (FitMeshFaceType::Sphere, PrismSurfaceKind::Sphere),
        (FitMeshFaceType::Torus, PrismSurfaceKind::Torus),
        (FitMeshFaceType::Freeform, PrismSurfaceKind::Spline),
    ];
    for (idx, (face_type, expected_kind)) in cases.into_iter().enumerate() {
        let mut snapshot = base_snapshot.clone();
        let def = FitMeshFaceDefinition::from_recipe(FitMeshFaceRecipe {
            version: 1,
            target_body: body_key.clone(),
            facets: vec![face_keys[idx % face_keys.len()].clone()],
            face_type,
            brush_size: 25,
            tolerance_cm: 0.00484,
        })
        .unwrap();
        let reads = def.reads();
        snapshot
            .work_geometry
            .append(AuthoredFeature::new(
                FeatureId(2),
                "Surface1",
                PartFeatureDefinition::FitMeshFace(Box::new(def)),
                reads,
            ))
            .unwrap();

        let history = restored_owner(&snapshot);
        let recipe = history
            .snapshot()
            .work_geometry
            .work_plane_recipe()
            .unwrap();
        assert_eq!(
            recipe.version, 78,
            "expected Fit Mesh Face program version 78"
        );

        let doc = document();
        let mut evaluator =
            CertifiedNamedSolidEvaluator::new(&history, doc, certified_resolution());
        let eval = history
            .snapshot()
            .evaluate_part_features(&mut evaluator)
            .unwrap();
        assert!(
            eval.health()
                .iter()
                .all(|rec| rec.status == FeatureEvaluationStatus::Healthy),
            "expected healthy replay for {face_type:?}, got {:?}",
            eval.health()
        );
        // Source mesh body stays intact while new fitted surface body is added.
        assert!(eval.body(FeatureId(1)).is_some());
        let fitted = eval
            .body(FeatureId(2))
            .expect("expected fitted surface body");
        assert!(fitted.is_surface(), "fitted body must be a surface shell");
        let area = fitted.surface_area_mm2(&history, doc).unwrap();
        assert!(
            area > 10.0,
            "expected non-trivial fitted area for {face_type:?}, got {area} mm^2"
        );
        let fitted_faces = fitted.face_reference_keys(&history, doc).unwrap();
        assert_eq!(fitted_faces.len(), 1);
        let report = fitted
            .face_topology(&history, doc, &fitted_faces[0])
            .unwrap();
        assert_eq!(
            report.surface, expected_kind,
            "unexpected surface kind for {face_type:?}"
        );
    }
}

#[test]
fn fit_mesh_face_planar_fit_produces_rectangular_surface_and_brush_expansion() {
    if !tetrahedron_stl_path().exists() {
        return;
    }
    let (mut snapshot, body_key, face_keys) = imported_tetrahedron_snapshot();
    let history = owner(snapshot.clone());
    let doc = document();
    let mut evaluator = CertifiedNamedSolidEvaluator::new(&history, doc, certified_resolution());
    let eval = snapshot.evaluate_part_features(&mut evaluator).unwrap();
    let mesh_body = eval.body(FeatureId(1)).unwrap();

    // Sharp dihedral angles on the tetrahedron keep brush expansion on the clicked facet.
    let expanded = mesh_body
        .expand_mesh_brush_facets(&history, doc, &face_keys[0], 25, 0.00484)
        .unwrap();
    assert_eq!(expanded, vec![face_keys[0].clone()]);

    // Planar fit on a 20x20 mm right triangle produces a 4-edge rectangular planar surface.
    let def = FitMeshFaceDefinition::from_recipe(FitMeshFaceRecipe {
        version: 1,
        target_body: body_key,
        facets: expanded,
        face_type: FitMeshFaceType::Plane,
        brush_size: 25,
        tolerance_cm: 0.00484,
    })
    .unwrap();
    let reads = def.reads();
    snapshot
        .work_geometry
        .append(AuthoredFeature::new(
            FeatureId(2),
            "Surface1",
            PartFeatureDefinition::FitMeshFace(Box::new(def)),
            reads,
        ))
        .unwrap();

    let history2 = owner(snapshot.clone());
    let mut evaluator2 = CertifiedNamedSolidEvaluator::new(&history2, doc, certified_resolution());
    let eval2 = snapshot.evaluate_part_features(&mut evaluator2).unwrap();
    let fitted = eval2.body(FeatureId(2)).unwrap();
    let edges = fitted.edge_reference_keys(&history2, doc).unwrap();
    assert_eq!(edges.len(), 4, "planar fit must produce a 4-edge rectangle");
}
