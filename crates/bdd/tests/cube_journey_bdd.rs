// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Tier-3 BDD test for `#3857` — complete parameter-driven 10 mm -> 20 mm cube journey
//! against a live native `oblikovati` desktop window over `--automation-listen`:
//! - `size = 10 mm` user parameter
//! - XY sketch rectangle constrained to `DOF = 0` via coincident/horizontal/vertical/ground + dimensions
//! - Extrude driven by `"size"` -> exact 1000 mm³ / 600 mm² cube, 6 planar faces
//! - Parameter edit `size = 20 mm` -> exact 8000 mm³ / 2400 mm² cube
//! - Undo (`1000 mm³`) / Redo (`8000 mm³`)
//! - `.opd` save & reopen with persistent face reference key continuity
//! - Live `viewport.captureWindow` PNG verification and named declines on invalid inputs.
#![allow(unused_crate_dependencies)]
#![cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]

use oblikovati_api::{
    json::JsonValue,
    wire::{
        AddConstraintArgs, AddDimensionArgs, AddFeatureArgs, AddSketchEntityArgs,
        BodyFaceGeometryArgs, BodyPhysicalPropertiesArgs, CaptureWindowArgs, CreateDocumentArgs,
        CreateSketchArgs, OpenDocumentArgs, ParameterSetArgs, SaveDocumentAsArgs, SketchArgs,
    },
};
use oblikovati_bdd::{AppProcess, LaunchMode};
use serde_json::json;
use tempfile::TempDir;

fn assert_live_cube(proc: &AppProcess, edge_mm: f64) {
    let props = proc
        .client()
        .body()
        .physical_properties(&BodyPhysicalPropertiesArgs {
            body_index: 0,
            ..Default::default()
        })
        .expect("body.physicalProperties");
    let expected_vol = edge_mm.powi(3);
    let expected_area = 6.0 * edge_mm.powi(2);
    assert!(
        (props.volume_mm3 - expected_vol).abs() < 1e-1,
        "volume {} mm3 vs expected {expected_vol} mm3",
        props.volume_mm3
    );
    assert!(
        (props.surface_area_mm2 - expected_area).abs() < 1e-1,
        "area {} mm2 vs expected {expected_area} mm2",
        props.surface_area_mm2
    );
}

fn live_face_keys(proc: &AppProcess) -> Vec<String> {
    let ref_keys = proc
        .client()
        .model()
        .reference_keys()
        .expect("model.referenceKeys");
    let bodies = ref_keys.bodies.expect("bodies");
    assert_eq!(bodies.len(), 1);
    let faces = bodies[0].faces.as_deref().expect("faces");
    assert_eq!(faces.len(), 6);
    faces.iter().map(|f| f.key.clone()).collect()
}

#[test]
fn live_parameter_driven_cube_journey_10mm_to_20mm_undo_reopen_and_png() {
    let dir = TempDir::new().expect("tempdir");
    let proc = AppProcess::spawn_with_env(
        LaunchMode::from_env(),
        &[],
        &[("OBLIKOVATI_DISABLE_AUTO_UPDATE", "1")],
    )
    .expect("spawn oblikovati");
    let client = proc.client();

    let doc = client
        .documents()
        .create(&CreateDocumentArgs {
            type_: "part".into(),
            name: "LiveCubeJourney".into(),
            ..Default::default()
        })
        .expect("documents.create(part)");
    client
        .parameters()
        .add(&ParameterSetArgs {
            name: "size".into(),
            expression: "10 mm".into(),
            ..Default::default()
        })
        .expect("parameters.add(size)");

    let sk = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("sketch.create(xy)")
        .sketch_index;

    // Author a 4-line rectangle and fully constrain it with coincident, horizontal, vertical,
    // ground, and `size`-driven dimensional constraints until DOF == 0.
    let add_line = |a: [f64; 2], b: [f64; 2]| {
        client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: sk,
                kind: "line".into(),
                points: Some(vec![Some(a.to_vec()), Some(b.to_vec())]),
                ..Default::default()
            })
            .expect("sketch.addEntity(line)")
    };
    let bot = add_line([0.0, 0.0], [10.0, 0.0]);
    let right = add_line([10.0, 0.0], [10.0, 10.0]);
    let top = add_line([10.0, 10.0], [0.0, 10.0]);
    let left = add_line([0.0, 10.0], [0.0, 0.0]);
    let b_pts = bot.point_i_ds.unwrap();
    let r_pts = right.point_i_ds.unwrap();
    let t_pts = top.point_i_ds.unwrap();
    let l_pts = left.point_i_ds.unwrap();

    for pair in [
        [b_pts[1], r_pts[0]],
        [r_pts[1], t_pts[0]],
        [t_pts[1], l_pts[0]],
        [l_pts[1], b_pts[0]],
    ] {
        client
            .constrain()
            .add(&AddConstraintArgs {
                sketch_index: sk,
                kind: "coincident".into(),
                entities: Some(pair.to_vec()),
                ..Default::default()
            })
            .expect("coincident");
    }
    client
        .constrain()
        .add(&AddConstraintArgs {
            sketch_index: sk,
            kind: "ground".into(),
            entities: Some(vec![b_pts[0]]),
            ..Default::default()
        })
        .expect("ground");
    for lid in [bot.entity_id, top.entity_id] {
        client
            .constrain()
            .add(&AddConstraintArgs {
                sketch_index: sk,
                kind: "horizontal".into(),
                entities: Some(vec![lid]),
                ..Default::default()
            })
            .expect("horizontal");
    }
    for lid in [right.entity_id, left.entity_id] {
        client
            .constrain()
            .add(&AddConstraintArgs {
                sketch_index: sk,
                kind: "vertical".into(),
                entities: Some(vec![lid]),
                ..Default::default()
            })
            .expect("vertical");
    }
    client
        .dimension()
        .add(&AddDimensionArgs {
            sketch_index: sk,
            kind: "distance".into(),
            orientation: "horizontal".into(),
            entities: Some(vec![b_pts[0], b_pts[1]]),
            expression: "size".into(),
            ..Default::default()
        })
        .expect("width dimension");
    let h_dim = client
        .dimension()
        .add(&AddDimensionArgs {
            sketch_index: sk,
            kind: "distance".into(),
            orientation: "vertical".into(),
            entities: Some(vec![b_pts[0], l_pts[0]]),
            expression: "size".into(),
            ..Default::default()
        })
        .expect("height dimension");
    assert_eq!(h_dim.dof, 0, "constrained cube sketch must have DOF = 0");
    let status = client
        .sketch()
        .constraint_status(&SketchArgs { sketch_index: sk })
        .expect("sketch.constraintStatus");
    assert_eq!(status.dof, 0);

    // Extrude by `"size"` -> 10 x 10 x 10 mm cube.
    client
        .features()
        .add(&AddFeatureArgs {
            kind: "extrude".into(),
            args: JsonValue(Some(json!({
                "sketchIndex": sk,
                "distance": "size",
            }))),
        })
        .expect("features.add(extrude)");
    assert_live_cube(&proc, 10.0);
    let initial_keys = live_face_keys(&proc);
    for face_key in &initial_keys {
        let fg = client
            .body()
            .face_geometry(&BodyFaceGeometryArgs {
                body_index: 0,
                face_key: face_key.clone(),
                ..Default::default()
            })
            .expect("body.faceGeometry");
        assert_eq!(fg.surface.kind.as_str(), "plane");
    }

    // Parameter edit: 10 mm -> 20 mm (8000 mm3, 2400 mm2).
    client
        .parameters()
        .set(&ParameterSetArgs {
            name: "size".into(),
            expression: "20 mm".into(),
            ..Default::default()
        })
        .expect("parameters.set(20 mm)");
    assert_live_cube(&proc, 20.0);
    assert_eq!(live_face_keys(&proc), initial_keys);

    // Undo -> 10 mm; Redo -> 20 mm.
    client.transactions().undo().expect("undo size edit");
    assert_live_cube(&proc, 10.0);
    client.transactions().redo().expect("redo size edit");
    assert_live_cube(&proc, 20.0);

    // Capture live window PNG.
    let png = dir.path().join("cube_20mm.png");
    let shot = client
        .view()
        .capture_window(&CaptureWindowArgs {
            path: png.to_string_lossy().into_owned(),
        })
        .expect("viewport.captureWindow");
    assert!(shot.width >= 640 && shot.height >= 400);
    assert!(std::fs::metadata(&png).expect("png metadata").len() > 2048);

    // Save & reopen .opd; persistent face reference keys remain valid.
    let save_path = dir.path().join("live_cube.opd");
    client
        .documents()
        .save_as(&SaveDocumentAsArgs {
            document: doc.id,
            new_full_document_name: save_path.to_string_lossy().into_owned(),
        })
        .expect("documents.saveAs");
    client
        .documents()
        .open(&OpenDocumentArgs {
            full_document_name: save_path.to_string_lossy().into_owned(),
            ..Default::default()
        })
        .expect("documents.open");
    assert_live_cube(&proc, 20.0);
    assert_eq!(live_face_keys(&proc), initial_keys);

    // Named decline for invalid zero / unresolved extrude distance.
    let bad = client.features().add(&AddFeatureArgs {
        kind: "extrude".into(),
        args: JsonValue(Some(json!({
            "sketchIndex": sk,
            "distance": "0 mm",
        }))),
    });
    assert!(bad.is_err(), "zero extrude distance must be refused");
}
