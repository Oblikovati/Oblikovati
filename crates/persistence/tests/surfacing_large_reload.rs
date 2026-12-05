// SPDX-License-Identifier: GPL-2.0-only
//! Integration test for G31: saving and reloading a `.opd` document with 1,000 surfacing
//! skin bodies without hitting the YAML node-count limit (#4251, #4260).

use oblikovati_model::{
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{SurfacingFeatureDefinition, SurfacingOperation},
    },
    history::{DocumentEditHistory, DocumentSnapshot},
    identity::RecipeIdAllocator,
    parameter::ParameterCollection,
    surfacing::NurbsCurve3D,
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
fn g31_reload_opd_with_1000_surfacing_skin_bodies() {
    const BODY_COUNT: usize = 1_000;
    let mut history =
        DocumentEditHistory::new(empty_snapshot(), RecipeIdAllocator::default()).unwrap();

    let tok = history.begin("Create 1000 Skins").unwrap();
    history
        .edit(&tok, |snapshot, ids| {
            for idx in 0..BODY_COUNT {
                let z = idx as f64;
                let skin_def = SurfacingFeatureDefinition::new(SurfacingOperation::Skin {
                    sections: vec![
                        NurbsCurve3D::from_cvs(
                            3,
                            vec![
                                [0.0, 0.0, z],
                                [1.0, 0.0, z + 0.1],
                                [2.0, 0.0, z + 0.1],
                                [3.0, 0.0, z],
                            ],
                            None,
                        )
                        .unwrap(),
                        NurbsCurve3D::from_cvs(
                            3,
                            vec![
                                [0.0, 2.0, z],
                                [1.0, 2.0, z + 0.1],
                                [2.0, 2.0, z + 0.1],
                                [3.0, 2.0, z],
                            ],
                            None,
                        )
                        .unwrap(),
                    ],
                    options: None,
                })
                .unwrap();
                let name = format!("Skin{}", idx + 1);
                snapshot.create_surfacing_feature(&name, skin_def, ids)?;
            }
            Ok::<_, oblikovati_model::history::HistoryError>(())
        })
        .unwrap();
    history.commit(&tok, false).unwrap();

    let program = &history.snapshot().work_geometry;
    assert_eq!(program.features().len(), BODY_COUNT);

    let captured = base_package().with_work_planes(program, 2_000).unwrap();
    let encoded = captured.encode().unwrap();
    let decoded = DocumentPackage::decode(&encoded)
        .expect("1,000 surfacing skin bodies .opd must decode cleanly without hitting YAML limits");
    let restored = decoded.restore_work_planes().unwrap();

    assert_eq!(restored.program.features().len(), BODY_COUNT);
    assert_eq!(restored.program.features()[0].name(), "Skin1");
    assert_eq!(
        restored.program.features()[BODY_COUNT - 1].name(),
        "Skin1000"
    );
    assert!(matches!(
        restored.program.features()[BODY_COUNT - 1].definition(),
        PartFeatureDefinition::Surfacing(_)
    ));
    assert!(program.same_work_plane_recipe(&restored.program));
}
