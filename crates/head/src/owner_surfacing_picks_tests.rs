// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `SurfacingToolSession` pick gating, pick caps, and associative builders.

use super::*;
use oblikovati_model::{
    feature::surfacing_feature::SurfacingOperation,
    history::{DocumentEditHistory, DocumentSnapshot},
    identity::RecipeIdAllocator,
    parameter::ParameterCollection,
    units::UnitsOfMeasure,
};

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
fn pick_mode_gates_can_accept_and_builds_from_document_surfaces() {
    let mut skin = SurfacingToolSession::new_pick_mode(GuiSurfacingToolKind::Skin);
    assert!(!skin.can_accept(), "Skin in pick mode needs 2 curves");
    skin.add_pick(SurfacingGeometryRef::sketch_curve("Sketch1", Some(0)));
    assert!(!skin.can_accept(), "Skin still needs second curve");
    skin.add_pick(SurfacingGeometryRef::sketch_curve("Sketch2", Some(0)));
    assert!(skin.can_accept(), "Skin enabled once 2 curves picked");
    skin.clear_picks();
    assert!(!skin.can_accept(), "Skin disabled after clearing picks");

    // Unified UX: pick-requiring tools default to pick_mode == true (zero Demo Defaults bypass).
    let default_skin = SurfacingToolSession::new(GuiSurfacingToolKind::Skin);
    assert!(default_skin.pick_mode);
    assert!(!default_skin.can_accept());
    // Tools with required_picks == 0 (e.g. SurfacePrimitive) allow immediate OK.
    let prim = SurfacingToolSession::new(GuiSurfacingToolKind::SurfacePrimitive);
    assert!(!prim.pick_mode);
    assert!(prim.can_accept());

    // Build a Part DocumentSnapshot with an existing surface feature and extend it via pick.
    let mut history =
        DocumentEditHistory::new(empty_snapshot(), RecipeIdAllocator::default()).unwrap();
    let plane_def = SurfacingFeatureDefinition::new(SurfacingOperation::PrimitivePlane {
        origin: [0.0; 3],
        u_axis: [1.0, 0.0, 0.0],
        v_axis: [0.0, 1.0, 0.0],
        width: 4.0,
        height: 4.0,
        degree: None,
        spans: None,
    })
    .unwrap();
    let tok = history.begin("Create FloorPlane").unwrap();
    history
        .edit(&tok, |snap, ids| {
            snap.create_surfacing_feature("FloorPlane", plane_def, ids)
        })
        .unwrap();
    history.commit(&tok, false).unwrap();

    let mut ext = SurfacingToolSession::new_pick_mode(GuiSurfacingToolKind::ExtendSurface);
    assert!(
        !ext.can_accept(),
        "ExtendSurface in pick mode needs 1 surface"
    );
    assert!(
        ext.build_definition_from_snapshot(history.snapshot(), [0.0; 3])
            .is_err()
    );
    ext.try_add_pick(
        history.snapshot(),
        SurfacingGeometryRef::surface_body("FloorPlane", 0),
    )
    .expect("valid surface pick accepted");
    assert!(ext.can_accept());
    // Exceeding max_picks (1) must be rejected.
    assert!(
        ext.try_add_pick(
            history.snapshot(),
            SurfacingGeometryRef::surface_body("FloorPlane", 0),
        )
        .is_err()
    );
    let def = ext
        .build_definition_from_snapshot(history.snapshot(), [0.0; 3])
        .expect("build associative ExtendSurface from picked FloorPlane");
    assert_eq!(def.input_refs().body_refs.len(), 1);
    let patch = def.operation().build_patch().expect("extended patch");
    assert!(patch.eval(patch.u_domain().1, 0.5)[0] > 5.9);
}
