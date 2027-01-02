// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for 3D sketch Coincident (point-point & point-line) and Fix constraints.
use super::{line, point};
use crate::tests::model_compat::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{
        SpatialSketch, SpatialSketchCoincident, SpatialSketchFixConstraint,
        project_point_onto_supporting_line,
    },
};

#[test]
fn point_to_point_coincident_and_fix_constraints_validate_and_round_trip() {
    let pts = vec![
        point(1, [1.0, 1.0, 1.0]),
        point(2, [2.0, 2.0, 2.0]),
        point(3, [0.0, 0.0, 0.0]),
        point(4, [3.0, 0.0, 0.0]),
    ];
    let lines = vec![line(10, 3, 4)];
    let coincident = vec![SpatialSketchCoincident {
        id: SketchEntityId(20),
        point: SketchEntityId(1),
        curve: SketchEntityId(2),
        hidden: false,
        external_sketch: None,
    }];
    let fix = vec![SpatialSketchFixConstraint {
        id: SketchEntityId(21),
        entity: SketchEntityId(10),
        hidden: false,
    }];
    let sketch = SpatialSketch::with_full_geometry(
        DocumentSketchId(8),
        Some("3D Sketch1".into()),
        pts.clone(),
        lines.clone(),
        vec![],
        coincident.clone(),
        vec![],
        true,
    )
    .unwrap()
    .with_fix_constraints(fix.clone())
    .unwrap();
    assert_eq!(sketch.constraints(), &coincident);
    assert_eq!(sketch.fix_constraints(), &fix);
    let restored = SpatialSketch::from_recipe(&sketch.recipe()).unwrap();
    assert!(sketch.same_recipe(&restored));
    assert_eq!(restored.fix_constraints(), &fix);

    // Self-coincident point is rejected.
    let self_coincident = SpatialSketch::with_full_geometry(
        DocumentSketchId(9),
        None,
        pts.clone(),
        lines,
        vec![],
        vec![SpatialSketchCoincident {
            id: SketchEntityId(30),
            point: SketchEntityId(1),
            curve: SketchEntityId(1),
            hidden: false,
            external_sketch: None,
        }],
        vec![],
        true,
    );
    assert!(self_coincident.is_err());

    // Fix referencing an unknown entity is rejected.
    let bad_fix = sketch.with_fix_constraints(vec![SpatialSketchFixConstraint {
        id: SketchEntityId(31),
        entity: SketchEntityId(999),
        hidden: false,
    }]);
    assert!(bad_fix.is_err());
}

#[test]
fn supporting_line_projection_handles_interior_and_beyond_segment() {
    let a = [-0.6481, 0.4346, 1.0846];
    let b = [0.3855, 0.4346, 1.0846];
    let free_beyond = [-2.9610, 1.2, 2.5];
    let projected = project_point_onto_supporting_line(free_beyond, a, b).unwrap();
    assert!((projected[0] - (-2.9610)).abs() < 1e-9);
    assert!((projected[1] - 0.4346).abs() < 1e-9);
    assert!((projected[2] - 1.0846).abs() < 1e-9);

    let free_interior = [0.0, -1.0, 0.0];
    let proj_in = project_point_onto_supporting_line(free_interior, a, b).unwrap();
    assert!(proj_in[0].abs() < 1e-9);
    assert!((proj_in[1] - 0.4346).abs() < 1e-9);
    assert!((proj_in[2] - 1.0846).abs() < 1e-9);

    assert!(project_point_onto_supporting_line(free_beyond, a, a).is_err());
}

#[test]
fn wire_coincident_accepts_external_planar_sketch_reference() {
    use crate::{DocumentSketches, Sketch3D};
    use oblikovati_api::wire::{
        AddSketch3DConstraintArgs, AddSketch3DEntityArgs, CreateSketch3DArgs,
        METHOD_SKETCH3_D_ADD_CONSTRAINT, METHOD_SKETCH3_D_ADD_ENTITY, METHOD_SKETCH3_D_CREATE,
    };
    use oblikovati_foundation::{RecipeIdAllocator, UnitsOfMeasure};
    use oblikovati_parameters::ParameterSheet;

    let mut sketches = DocumentSketches::default();
    let mut ids = RecipeIdAllocator::default();
    let params = ParameterSheet::new(UnitsOfMeasure::default());
    let create = serde_json::to_vec(&CreateSketch3DArgs::default()).unwrap();
    Sketch3D::dispatch_wire_command(
        &mut sketches,
        &params,
        &mut ids,
        METHOD_SKETCH3_D_CREATE,
        &create,
    )
    .unwrap();
    let pt_req = serde_json::to_vec(&AddSketch3DEntityArgs {
        sketch_index: 0,
        kind: "point".into(),
        points: Some(vec![Some(vec![1.0, 0.0, 0.0])]),
        ..Default::default()
    })
    .unwrap();
    let pt_reply: oblikovati_api::wire::AddSketch3DEntityResult = serde_json::from_slice(
        &Sketch3D::dispatch_wire_command(
            &mut sketches,
            &params,
            &mut ids,
            METHOD_SKETCH3_D_ADD_ENTITY,
            &pt_req,
        )
        .unwrap(),
    )
    .unwrap();
    let c_req = serde_json::to_vec(&AddSketch3DConstraintArgs {
        sketch_index: 0,
        kind: "coincident".into(),
        entities: Some(vec![pt_reply.entity_id, 42]),
        face_ref: "planar_sketch:7".into(),
    })
    .unwrap();
    Sketch3D::dispatch_wire_command(
        &mut sketches,
        &params,
        &mut ids,
        METHOD_SKETCH3_D_ADD_CONSTRAINT,
        &c_req,
    )
    .unwrap();
    let saved = sketches.spatial_sketches()[0].constraints();
    assert_eq!(saved.len(), 1);
    assert_eq!(saved[0].point.0, pt_reply.entity_id);
    assert_eq!(saved[0].curve.0, 42);
    assert_eq!(saved[0].external_sketch, Some(DocumentSketchId(7)));
}
