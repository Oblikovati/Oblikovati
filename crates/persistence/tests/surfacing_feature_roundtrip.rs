// SPDX-License-Identifier: GPL-2.0-only
//! Persistence, undo/redo, suppress/unsuppress, and construction-plane promotion tests
//! for first-class M49 `Surfacing` features (#4251, #4261).

use oblikovati_model::{
    feature::{
        AuthoredFeature,
        part::PartFeatureDefinition,
        surfacing_feature::{SurfacingFeatureDefinition, SurfacingOperation},
        work_plane::WorkPlaneDefinition,
    },
    history::{DocumentEditHistory, DocumentSnapshot, HistoryError},
    identity::RecipeIdAllocator,
    parameter::ParameterCollection,
    surfacing::{ConstructionPlaneAid, NurbsCurve3D},
    units::UnitsOfMeasure,
};
use oblikovati_persistence::package::DocumentPackage;

fn base_package() -> DocumentPackage {
    DocumentPackage::decode(b"schemaVersion: 2\ndocumentType: 1\nmodel: {}\n").unwrap()
}

fn empty_snapshot() -> DocumentSnapshot {
    DocumentSnapshot {
        work_geometry: Default::default(),
        sketches: Default::default(),
        attributes: Default::default(),
        attachments: Default::default(),
        interests: Default::default(),
        resources: Default::default(),
        assets: Default::default(),
        model_states: None,
        ipart_factory: None,
        assembly: None,
        drawing: None,
        body_names: Default::default(),
        origin_visibility: Default::default(),
        export_objects: Default::default(),
        design_views: Default::default(),
        part_design_views: None,
        sketch_settings: None,
        parameters: ParameterCollection::new(UnitsOfMeasure::default()),
        properties: Default::default(),
    }
}

#[test]
fn surfacing_features_and_promoted_construction_plane_round_trip_in_opd_with_undo_redo() {
    let mut history =
        DocumentEditHistory::new(empty_snapshot(), RecipeIdAllocator::default()).unwrap();

    let skin_def = SurfacingFeatureDefinition::new(SurfacingOperation::Skin {
        sections: vec![
            NurbsCurve3D::line([0.0, 0.0, 0.0], [4.0, 0.0, 0.0]),
            NurbsCurve3D::line([0.0, 3.0, 0.0], [4.0, 3.0, 0.0]),
        ],
    })
    .unwrap();
    let plane_def = SurfacingFeatureDefinition::new(SurfacingOperation::PrimitivePlane {
        origin: [0.0, 0.0, 1.0],
        u_axis: [1.0, 0.0, 0.0],
        v_axis: [0.0, 1.0, 0.0],
        width: 5.0,
        height: 2.0,
    })
    .unwrap();

    // Promote a 3-point ConstructionPlaneAid into a persisted WorkPlaneDefinition.
    let cplane = ConstructionPlaneAid::from_three_points(
        "cplane#1",
        [0.0, 0.0, 2.0],
        [1.0, 0.0, 2.0],
        [0.0, 1.0, 2.0],
    )
    .unwrap();
    let promoted_wp: WorkPlaneDefinition = cplane.to_work_plane_definition();

    let tok1 = history.begin("Create Skin1").unwrap();
    let skin_id = history
        .edit(&tok1, |snapshot, ids| {
            snapshot.create_surfacing_feature("Skin1", skin_def.clone(), ids)
        })
        .unwrap();
    history.commit(&tok1, false).unwrap();

    let tok2 = history.begin("Create PrimitivePlane1").unwrap();
    let plane_id = history
        .edit(&tok2, |snapshot, ids| {
            snapshot.create_surfacing_feature("PrimitivePlane1", plane_def.clone(), ids)
        })
        .unwrap();
    history.commit(&tok2, false).unwrap();

    let tok3 = history.begin("Promote cplane#1").unwrap();
    let wp_id = history
        .edit(&tok3, |snapshot, ids| {
            let id = ids.allocate_feature()?;
            snapshot
                .work_geometry
                .append(AuthoredFeature::work_plane(
                    id,
                    "Work Plane1",
                    promoted_wp.clone(),
                ))
                .unwrap();
            Ok::<_, HistoryError>(id)
        })
        .unwrap();
    history.commit(&tok3, false).unwrap();

    let find_name = |history: &DocumentEditHistory, id| {
        history
            .snapshot()
            .work_geometry
            .features()
            .iter()
            .find(|f| f.id() == id)
            .unwrap()
            .name()
            .to_string()
    };
    let is_suppressed = |history: &DocumentEditHistory, id| {
        history
            .snapshot()
            .work_geometry
            .features()
            .iter()
            .find(|f| f.id() == id)
            .unwrap()
            .suppressed()
    };

    assert_eq!(history.snapshot().work_geometry.features().len(), 3);
    assert_eq!(find_name(&history, skin_id), "Skin1");
    assert_eq!(find_name(&history, plane_id), "PrimitivePlane1");
    assert_eq!(find_name(&history, wp_id), "Work Plane1");

    // Verify undo/redo preserves exact surfacing history.
    assert!(history.undo().is_ok());
    assert_eq!(history.snapshot().work_geometry.features().len(), 2);
    assert!(history.redo().is_ok());
    assert_eq!(history.snapshot().work_geometry.features().len(), 3);

    // Verify suppress/unsuppress works on surfacing features.
    let tok_sup = history.begin("Suppress Skin1").unwrap();
    history
        .edit(&tok_sup, |snapshot, _| {
            snapshot
                .work_geometry
                .set_suppressed(skin_id, true)
                .unwrap();
            Ok::<_, HistoryError>(())
        })
        .unwrap();
    history.commit(&tok_sup, false).unwrap();
    assert!(is_suppressed(&history, skin_id));

    let tok_unsup = history.begin("Unsuppress Skin1").unwrap();
    history
        .edit(&tok_unsup, |snapshot, _| {
            snapshot
                .work_geometry
                .set_suppressed(skin_id, false)
                .unwrap();
            Ok::<_, HistoryError>(())
        })
        .unwrap();
    history.commit(&tok_unsup, false).unwrap();
    assert!(!is_suppressed(&history, skin_id));

    // Verify .opd DocumentPackage encode/decode round-trip (program v98, source v88).
    let program = &history.snapshot().work_geometry;
    let part_recipe = program.part_recipe().unwrap();
    assert_eq!(part_recipe.version, 98);
    assert_eq!(part_recipe.features[0].definition.version, 88);

    let captured = base_package().with_work_planes(program, 10).unwrap();
    let encoded = captured.encode().unwrap();
    let decoded = DocumentPackage::decode(&encoded).unwrap();
    let restored = decoded.restore_work_planes().unwrap();
    assert!(program.same_work_plane_recipe(&restored.program));
    let PartFeatureDefinition::Surfacing(restored_skin) =
        restored.program.features()[0].definition()
    else {
        panic!("expected restored Surfacing feature for Skin1");
    };
    assert_eq!(restored_skin.as_ref(), &skin_def);
}
