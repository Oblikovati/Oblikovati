// SPDX-License-Identifier: GPL-2.0-only
//! Session undo/redo and continuity lifecycle for wrapped cylindrical sketches (#4187, #4189).
use oblikovati_model::{
    document_sketch::{SketchPlacement, WrappedCylinderPlacement},
    feature::{
        FeatureId,
        sketch_prism::{SketchDirectedCurve, SketchPrismDefinition, SketchPrismSelection},
        work_geometry::DatumLength,
        work_plane::{WorkPlaneFaceReference, WorkPlaneOrigin},
    },
    history::{DocumentEditHistory, DocumentSketchCreation, DocumentSnapshot},
    identity::{DocumentGuid, RecipeIdAllocator, SemanticReferenceName},
    parameter::ParameterCollection,
    sketch::{Sketch2D, SketchEntityId},
    units::UnitsOfMeasure,
};
use oblikovati_session::{DocumentSession, SketchStretchOptions, TransactionObserver};

struct NoopObserver;
impl TransactionObserver for NoopObserver {
    fn before(
        &mut self,
        _: &oblikovati_api::wire::TransactionEventPayload,
        _: &DocumentSnapshot,
    ) -> Result<(), String> {
        Ok(())
    }
    fn after(&mut self, _: &oblikovati_api::wire::TransactionEventPayload, _: &DocumentSnapshot) {}
    fn changed(&mut self, _: u64, _: u64) {}
}

fn empty_history() -> DocumentEditHistory {
    let snapshot = DocumentSnapshot {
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
    };
    DocumentEditHistory::new(snapshot, RecipeIdAllocator::default()).unwrap()
}

#[test]
fn wrapped_cylinder_sketch_supports_edit_undo_redo_and_continuity() {
    let mut session = DocumentSession::new(1, empty_history(), NoopObserver);
    // Create a base feature (FeatureId(1)) so the support feature exists in work_geometry.
    let base = session
        .create_sketch(&DocumentSketchCreation {
            name: "Base".into(),
            placement: SketchPlacement::OriginPlane(WorkPlaneOrigin::XY),
            orientation: None,
            project_origin: false,
        })
        .unwrap();
    let cyl_feature: FeatureId = session
        .run("Create Cylinder", |snapshot, ids| {
            let mut g = Sketch2D::default();
            let c = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
            let circ = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
            g.add_point(c, [0.0, 0.0]).map_err(|e| e.to_string())?;
            g.add_circle(circ, c, 10.0).map_err(|e| e.to_string())?;
            snapshot
                .sketches
                .replace_geometry(base, g)
                .map_err(|e| e.to_string())?;
            let sel = SketchPrismSelection {
                outer: vec![SketchDirectedCurve {
                    curve: circ,
                    reversed: false,
                }],
                holes: Vec::new(),
            };
            let def = SketchPrismDefinition::new(
                base,
                sel,
                [
                    DatumLength::Constant(0.0),
                    DatumLength::Constant(0.0),
                    DatumLength::Constant(20.0),
                ],
            )
            .map_err(|e| e.to_string())?;
            snapshot
                .create_sketch_prism("Cylinder1", def, ids)
                .map_err(|e| e.to_string())
        })
        .unwrap();

    let guid: DocumentGuid = "00000000-0000-4000-8000-000000000011".parse().unwrap();
    let face_key = SemanticReferenceName::new(guid, cyl_feature.0, 1, "prism", "side", &[1])
        .unwrap()
        .encode()
        .unwrap();
    let face = WorkPlaneFaceReference::new(face_key).unwrap();
    let wrapped = WrappedCylinderPlacement::new(face, 0.5).unwrap();

    let sketch = session
        .create_sketch(&DocumentSketchCreation {
            name: "Wrapped1".into(),
            placement: SketchPlacement::WrappedCylinder(wrapped.clone()),
            orientation: None,
            project_origin: false,
        })
        .unwrap();
    let watch = session.watch_sketch_continuity(sketch).unwrap();
    assert!(watch.is_live());

    let p0: SketchEntityId = session
        .run("Add Point", |snapshot, ids| {
            let p0 = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
            let mut g = Sketch2D::default();
            g.add_point(p0, [-1.0, 5.0]).map_err(|e| e.to_string())?;
            snapshot
                .sketches
                .replace_geometry(sketch, g)
                .map_err(|e| e.to_string())?;
            Ok::<_, String>(p0)
        })
        .unwrap();
    assert!(watch.is_live());

    // Move across the seam (s: -1.0 -> +1.5) and verify undo/redo.
    session
        .move_sketch_entities_with_options(
            sketch,
            &[p0],
            [2.5, 1.0],
            &SketchStretchOptions::default(),
        )
        .unwrap();
    assert!(watch.is_live());
    let moved = session
        .snapshot()
        .sketches
        .get(sketch)
        .unwrap()
        .geometry()
        .point(p0)
        .unwrap()
        .position;
    assert!((moved[0] - 1.5).abs() < 1e-9 && (moved[1] - 6.0).abs() < 1e-9);

    session.undo().unwrap();
    let undone = session
        .snapshot()
        .sketches
        .get(sketch)
        .unwrap()
        .geometry()
        .point(p0)
        .unwrap()
        .position;
    assert!((undone[0] - (-1.0)).abs() < 1e-9 && (undone[1] - 5.0).abs() < 1e-9);

    session.redo().unwrap();
    let redone = session
        .snapshot()
        .sketches
        .get(sketch)
        .unwrap()
        .geometry()
        .point(p0)
        .unwrap()
        .position;
    assert!((redone[0] - 1.5).abs() < 1e-9 && (redone[1] - 6.0).abs() < 1e-9);
}
