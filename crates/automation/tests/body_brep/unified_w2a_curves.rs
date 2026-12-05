// SPDX-License-Identifier: GPL-2.0-only
//! Wave 2A integration tests for G8 (`body.rangeBox` `precise: true` + curved B-spline strokes)
//! and `sketch3d.addSurfaceCurve` (`onFace`, `projectToSurface`, `intersection`, `silhouette`).

use super::{SilentObserver, TestGuids, wire_call};
use oblikovati_api::{
    json::JsonValue,
    types::DOCUMENT_PART,
    wire::*,
};
use oblikovati_automation::{FileHost, PartReplayService};
use oblikovati_martensite::{PrismResolution, PrismResolutionPolicy, TransientBrepRegistry};
use oblikovati_model::surfacing::NurbsCurve3D;
use oblikovati_persistence::{file_access::MemoryDocumentFiles, package::DocumentPackage};
use oblikovati_session::files::FileWorkspace;
use serde_json::json;
use std::path::Path;

fn fresh_part() -> (
    FileWorkspace<SilentObserver, SilentObserver, MemoryDocumentFiles>,
    TestGuids,
    PartReplayService,
    TransientBrepRegistry,
) {
    let mut files = FileWorkspace::new(SilentObserver, MemoryDocumentFiles::default());
    let mut guids = TestGuids(950);
    let contents = format!("schemaVersion: 2\ndocumentType: {}\n", DOCUMENT_PART.0);
    let package = DocumentPackage::decode(contents.as_bytes()).unwrap();
    let _ = files
        .create(
            Path::new("/fixtures/w2a_curves.obk"),
            package,
            SilentObserver,
            "test",
            &mut guids,
        )
        .unwrap();
    let policy = PrismResolutionPolicy::ModelRelative {
        reference: PrismResolution {
            version: 1,
            weld: 1e-9,
            sew: 1e-4,
            angular: 1e-9,
            display_chordal: 1e-3,
            display_angular: 0.1,
            maximum_tolerance: 1e-4,
        },
        reference_size: 1.0,
        minimum_size: 1e-9,
    };
    (
        files,
        guids,
        PartReplayService::with_policy(policy).unwrap(),
        TransientBrepRegistry::new(),
    )
}

fn add_feature_json(
    host: &FileHost<'_, SilentObserver, SilentObserver, MemoryDocumentFiles>,
    kind: &str,
    args: serde_json::Value,
) -> serde_json::Value {
    let raw = serde_json::to_string(&args).unwrap();
    wire_call(
        host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: kind.into(),
            args: JsonValue::parse(&raw).unwrap(),
        },
    )
    .unwrap_or_else(|e| panic!("features.add {kind} failed: {e}"))
}

#[test]
fn w2a_g8_precise_range_box_and_bspline_strokes_via_wire() {
    let (mut files, mut guids, mut replay, mut brep) = fresh_part();
    let host = FileHost::new(&mut files, &mut guids, "test")
        .with_part_topology(&mut replay)
        .with_transient_brep(&mut brep);

    let s_curve = NurbsCurve3D::from_explicit(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [1.0, 10.0, 0.0],
            [2.0, -10.0, 0.0],
            [3.0, 0.0, 0.0],
        ],
        Some(vec![1.0; 4]),
        vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
    )
    .unwrap();
    add_feature_json(
        &host,
        "curve3d",
        json!({ "name": "SCurve", "mode": "cv", "curve": s_curve }),
    );

    let rbox: BodyRangeBoxResult = wire_call(
        &host,
        METHOD_BODY_RANGE_BOX,
        &json!({ "bodyIndex": 0, "precise": true }),
    )
    .unwrap();
    let min = rbox.min.unwrap();
    let max = rbox.max.unwrap();
    assert!(
        max[1] < 3.0 && min[1] > -3.0,
        "expected tight S-curve bounds, got y=[{}, {}]",
        min[1],
        max[1]
    );

    let strokes: StrokeSetResult = wire_call(
        &host,
        METHOD_BODY_CALCULATE_STROKES,
        &CalculateStrokesArgs {
            body_index: 0,
            tolerance: 0.05,
        },
    )
    .unwrap();
    assert!(
        strokes.vertex_count > 2,
        "expected > 2 vertices, got {}",
        strokes.vertex_count
    );
}

#[test]
fn w2a_sketch3d_add_surface_curve_all_modes_healthy() {
    let (mut files, mut guids, mut replay, mut brep) = fresh_part();
    let host = FileHost::new(&mut files, &mut guids, "test")
        .with_part_topology(&mut replay)
        .with_transient_brep(&mut brep);

    add_feature_json(
        &host,
        "surfacePrimitive",
        json!({
            "primitive": "cylinder",
            "name": "CylTarget",
            "origin": [0.0, 0.0, 0.0],
            "axis": [0.0, 0.0, 1.0],
            "radius": 4.0,
            "height": 8.0
        }),
    );

    let sk: CreateSketch3DResult =
        wire_call(&host, METHOD_SKETCH3_D_CREATE, &CreateSketch3DArgs::default()).unwrap();
    let line: AddSketch3DEntityResult = wire_call(
        &host,
        METHOD_SKETCH3_D_ADD_ENTITY,
        &AddSketch3DEntityArgs {
            sketch_index: sk.sketch_index,
            kind: "line".into(),
            points: Some(vec![
                Some(vec![6.0, -2.0, 1.0]),
                Some(vec![6.0, 2.0, 6.0]),
            ]),
            ..Default::default()
        },
    )
    .unwrap();

    let on_face: AddSketch3DSurfaceCurveResult = wire_call(
        &host,
        METHOD_SKETCH3_D_ADD_SURFACE_CURVE,
        &AddSketch3DSurfaceCurveArgs {
            sketch_index: sk.sketch_index,
            kind: "onFace".into(),
            face_refs: Some(vec!["CylTarget".into()]),
            uv: Some(vec![0.1, 0.2, 0.5, 0.5, 0.9, 0.8]),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(on_face.healthy && on_face.entity_id > 0);

    let proj: AddSketch3DSurfaceCurveResult = wire_call(
        &host,
        METHOD_SKETCH3_D_ADD_SURFACE_CURVE,
        &AddSketch3DSurfaceCurveArgs {
            sketch_index: sk.sketch_index,
            kind: "projectToSurface".into(),
            face_refs: Some(vec!["CylTarget".into()]),
            source_entity_id: line.entity_id,
            projection_type: "closestPoint".into(),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(proj.healthy && proj.entity_id > 0);

    let proj_vec: AddSketch3DSurfaceCurveResult = wire_call(
        &host,
        METHOD_SKETCH3_D_ADD_SURFACE_CURVE,
        &AddSketch3DSurfaceCurveArgs {
            sketch_index: sk.sketch_index,
            kind: "projectToSurface".into(),
            face_refs: Some(vec!["CylTarget".into()]),
            source_entity_id: line.entity_id,
            projection_type: "alongVector".into(),
            project_direction: Some(vec![-1.0, 0.0, 0.0]),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(proj_vec.healthy && proj_vec.entity_id > 0);

    let inter: AddSketch3DSurfaceCurveResult = wire_call(
        &host,
        METHOD_SKETCH3_D_ADD_SURFACE_CURVE,
        &AddSketch3DSurfaceCurveArgs {
            sketch_index: sk.sketch_index,
            kind: "intersection".into(),
            face_refs: Some(vec!["CylTarget".into()]),
            work_refs: Some(vec!["XZ Plane".into()]),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(inter.healthy && inter.entity_id > 0);

    let sil: AddSketch3DSurfaceCurveResult = wire_call(
        &host,
        METHOD_SKETCH3_D_ADD_SURFACE_CURVE,
        &AddSketch3DSurfaceCurveArgs {
            sketch_index: sk.sketch_index,
            kind: "silhouette".into(),
            face_refs: Some(vec!["CylTarget".into()]),
            view_dir: Some(vec![1.0, 0.0, 0.0]),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(sil.healthy && sil.entity_id > 0);

    let entities: serde_json::Value = wire_call(
        &host,
        METHOD_SKETCH3_D_ENTITIES,
        &Sketch3DArgs {
            sketch_index: sk.sketch_index,
        },
    )
    .unwrap();
    let list = entities["entities"].as_array().unwrap();
    for id in [
        on_face.entity_id,
        proj.entity_id,
        proj_vec.entity_id,
        inter.entity_id,
        sil.entity_id,
    ] {
        let ent = list
            .iter()
            .find(|e| e["id"].as_u64() == Some(id))
            .unwrap();
        assert!(!ent["points"].as_array().unwrap().is_empty());
    }
}
