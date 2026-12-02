// SPDX-License-Identifier: GPL-2.0-only
//! Document-unit sketch points and fixed-frame work-plane origins (#4214).
use super::*;
use crate::queries::file_discovery::sketch_api::configured_files;
use oblikovati_api::types::WORK_PLANE_FIXED;
use oblikovati_model::{
    feature::{
        AuthoredFeature, FeatureId, sketch_prism::SketchPrismDefinition,
        work_geometry::DatumLength, work_plane::WorkPlaneResolver,
    },
    quantity::Dimension,
};

fn add_rectangle(
    files: &mut DiscoveryWorkspace,
    source: &mut QueryGuids,
    points: Option<Vec<Option<Vec<f64>>>>,
    point_exprs: Option<Vec<Option<Vec<String>>>>,
) {
    Client::new(FileHost::new(files, source, "test"))
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            kind: "rectangle".into(),
            points,
            point_exprs,
            ..Default::default()
        })
        .unwrap();
}

fn test_policy() -> oblikovati_martensite::PrismResolutionPolicy {
    oblikovati_martensite::PrismResolutionPolicy::Fixed(oblikovati_martensite::PrismResolution {
        version: 1,
        weld: 1e-6,
        sew: 1e-7,
        angular: 1e-9,
        display_chordal: 1e-3,
        display_angular: 0.1,
        maximum_tolerance: 1e-5,
    })
}

fn extrude_sketch_volume_cm3(files: &mut DiscoveryWorkspace, document: u64, distance: &str) -> f64 {
    let feature = files
        .commands(document)
        .unwrap()
        .run(
            "Extrude rectangle",
            |snapshot, ids| -> Result<FeatureId, String> {
                let sketch = snapshot.sketches.sketches()[0].id();
                let region = oblikovati_martensite::certified_sketch_regions_with_policy(
                    snapshot,
                    sketch,
                    test_policy(),
                )
                .map_err(|cause| cause.to_string())?
                .into_iter()
                .next()
                .ok_or_else(|| "expected one closed profile region".to_string())?;
                let length = snapshot
                    .parameters
                    .evaluate_scalar_expression(distance, Dimension::Length)
                    .map_err(|cause| cause.to_string())?
                    .value;
                let id = ids.allocate_feature().map_err(|cause| cause.to_string())?;
                let definition = SketchPrismDefinition::new(
                    sketch,
                    region.selection().clone(),
                    [
                        DatumLength::Constant(0.0),
                        DatumLength::Constant(0.0),
                        DatumLength::Constant(length),
                    ],
                )
                .map_err(|cause| cause.to_string())?;
                let authored =
                    AuthoredFeature::sketch_prism(id, "Extrusion1", definition, snapshot)
                        .map_err(|cause| cause.to_string())?;
                snapshot
                    .work_geometry
                    .append(authored)
                    .map_err(|cause| cause.to_string())?;
                Ok(id)
            },
        )
        .unwrap();
    let guid = files.workspace().identity(document).unwrap().internal_name;
    let completed = {
        let session = files.workspace().session(document).unwrap();
        let mut evaluator =
            oblikovati_martensite::CertifiedNamedSolidEvaluator::with_optional_policy(
                session.history(),
                guid,
                None,
            );
        session
            .prepare_part_evaluation()
            .evaluate_checkpoints(&mut evaluator)
            .unwrap()
    };
    files
        .commands(document)
        .unwrap()
        .adopt_owned_full_checkpoints(None, completed)
        .unwrap();
    let session = files.workspace().session(document).unwrap();
    let scale = session.snapshot().parameters.units().working_scale();
    session
        .owned_part_slot(None)
        .unwrap()
        .current(session)
        .unwrap()
        .body(feature)
        .unwrap()
        .volume(session.history(), guid)
        .unwrap()
        * scale.powi(3)
}

fn sketch_entity_points(files: &DiscoveryWorkspace) -> Vec<Option<Vec<Option<Vec<f64>>>>> {
    Client::new(FileQueryHost::new(files))
        .sketch()
        .entities(&Default::default())
        .unwrap()
        .entities
        .unwrap()
        .into_iter()
        .map(|row| row.points)
        .collect()
}

fn create_fixed_plane(files: &mut DiscoveryWorkspace, source: &mut QueryGuids, origin: [f64; 3]) {
    Client::new(FileHost::new(files, source, "test"))
        .work_planes()
        .create(&CreateWorkPlaneArgs {
            kind: WORK_PLANE_FIXED.0.into_owned(),
            origin: Some(origin.to_vec()),
            x_axis: Some(vec![1.0, 0.0, 0.0]),
            y_axis: Some(vec![0.0, 1.0, 0.0]),
            ..Default::default()
        })
        .unwrap();
}

fn user_plane_origin(files: &DiscoveryWorkspace) -> Vec<f64> {
    Client::new(FileQueryHost::new(files))
        .work_planes()
        .list()
        .unwrap()
        .planes
        .unwrap()
        .into_iter()
        .find(|plane| !plane.is_origin)
        .unwrap()
        .origin
        .unwrap()
}

fn stored_plane_origin_cm(files: &DiscoveryWorkspace, document: u64) -> [f64; 3] {
    let snapshot = files.workspace().session(document).unwrap().snapshot();
    let id = snapshot.work_geometry.features()[0].id();
    let eval = snapshot
        .effective_work_geometry()
        .evaluate_work_geometry(&snapshot.parameters)
        .unwrap();
    let scale = snapshot.parameters.units().working_scale();
    eval.plane(id).unwrap().recipe().origin.map(|v| v * scale)
}

#[test]
fn metric_rectangle_points_point_exprs_and_work_plane_origin_use_mm() {
    let (mut files, document, mut source) = configured_files(DOCUMENT_PART, Default::default());
    assert_eq!(
        Client::new(FileQueryHost::new(&files))
            .documents()
            .get_units()
            .unwrap()
            .length_unit,
        "mm"
    );
    Client::new(FileHost::new(&mut files, &mut source, "test"))
        .sketch()
        .create(&Default::default())
        .unwrap();
    add_rectangle(
        &mut files,
        &mut source,
        Some(vec![Some(vec![0.0, 0.0]), Some(vec![10.0, 10.0])]),
        None,
    );
    let numeric_points = sketch_entity_points(&files);
    let numeric_volume = extrude_sketch_volume_cm3(&mut files, document, "1 mm");
    assert!(
        (numeric_volume - 0.1).abs() < 1e-9,
        "expected 0.1 cm3 (100 mm3), got {numeric_volume}"
    );

    let (mut expr_files, expr_doc, mut expr_source) =
        configured_files(DOCUMENT_PART, Default::default());
    Client::new(FileHost::new(&mut expr_files, &mut expr_source, "test"))
        .sketch()
        .create(&Default::default())
        .unwrap();
    add_rectangle(
        &mut expr_files,
        &mut expr_source,
        None,
        Some(vec![
            Some(vec!["0 mm".into(), "0 mm".into()]),
            Some(vec!["10 mm".into(), "10 mm".into()]),
        ]),
    );
    assert_eq!(sketch_entity_points(&expr_files), numeric_points);
    let expr_volume = extrude_sketch_volume_cm3(&mut expr_files, expr_doc, "1 mm");
    assert!((expr_volume - 0.1).abs() < 1e-9);

    let (mut plane_files, plane_doc, mut plane_source) =
        configured_files(DOCUMENT_PART, Default::default());
    create_fixed_plane(&mut plane_files, &mut plane_source, [0.0, 0.0, 23.0]);
    let listed = user_plane_origin(&plane_files);
    assert!((listed[0]).abs() < 1e-12 && (listed[1]).abs() < 1e-12);
    assert!((listed[2] - 23.0).abs() < 1e-12, "got {listed:?}");
    let stored = stored_plane_origin_cm(&plane_files, plane_doc);
    assert!((stored[2] - 2.3).abs() < 1e-12, "got {stored:?}");
}

#[test]
fn inch_document_scales_numeric_sketch_points_and_work_plane_origins_to_inches() {
    let (mut files, document, mut source) = configured_files(DOCUMENT_PART, Default::default());
    Client::new(FileHost::new(&mut files, &mut source, "test"))
        .documents()
        .set_units(&SetDocumentUnitsArgs {
            length_unit: Some(Box::new("in".into())),
            ..Default::default()
        })
        .unwrap();
    Client::new(FileHost::new(&mut files, &mut source, "test"))
        .sketch()
        .create(&Default::default())
        .unwrap();
    add_rectangle(
        &mut files,
        &mut source,
        Some(vec![Some(vec![0.0, 0.0]), Some(vec![10.0, 10.0])]),
        None,
    );
    let numeric_points = sketch_entity_points(&files);
    let expected_volume = 100.0 * 2.54_f64.powi(3);
    let numeric_volume = extrude_sketch_volume_cm3(&mut files, document, "1 in");
    assert!(
        (numeric_volume - expected_volume).abs() < 1e-6,
        "expected {expected_volume} cm3 (100 in3), got {numeric_volume}"
    );

    let (mut expr_files, expr_doc, mut expr_source) =
        configured_files(DOCUMENT_PART, Default::default());
    Client::new(FileHost::new(&mut expr_files, &mut expr_source, "test"))
        .documents()
        .set_units(&SetDocumentUnitsArgs {
            length_unit: Some(Box::new("in".into())),
            ..Default::default()
        })
        .unwrap();
    Client::new(FileHost::new(&mut expr_files, &mut expr_source, "test"))
        .sketch()
        .create(&Default::default())
        .unwrap();
    add_rectangle(
        &mut expr_files,
        &mut expr_source,
        None,
        Some(vec![
            Some(vec!["0 in".into(), "0 in".into()]),
            Some(vec!["10 in".into(), "10 in".into()]),
        ]),
    );
    assert_eq!(sketch_entity_points(&expr_files), numeric_points);
    let expr_volume = extrude_sketch_volume_cm3(&mut expr_files, expr_doc, "1 in");
    assert!((expr_volume - expected_volume).abs() < 1e-6);

    let (mut plane_files, plane_doc, mut plane_source) =
        configured_files(DOCUMENT_PART, Default::default());
    Client::new(FileHost::new(&mut plane_files, &mut plane_source, "test"))
        .documents()
        .set_units(&SetDocumentUnitsArgs {
            length_unit: Some(Box::new("in".into())),
            ..Default::default()
        })
        .unwrap();
    create_fixed_plane(&mut plane_files, &mut plane_source, [0.0, 0.0, 2.0]);
    let listed = user_plane_origin(&plane_files);
    assert!((listed[2] - 2.0).abs() < 1e-12, "got {listed:?}");
    let stored = stored_plane_origin_cm(&plane_files, plane_doc);
    assert!((stored[2] - 5.08).abs() < 1e-12, "got {stored:?}");

    Client::new(FileHost::new(&mut plane_files, &mut plane_source, "test"))
        .documents()
        .set_units(&SetDocumentUnitsArgs {
            length_unit: Some(Box::new("mm".into())),
            ..Default::default()
        })
        .unwrap();
    let listed_mm = user_plane_origin(&plane_files);
    assert!((listed_mm[2] - 50.8).abs() < 1e-12, "got {listed_mm:?}");
}
