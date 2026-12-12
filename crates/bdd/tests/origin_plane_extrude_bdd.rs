// SPDX-License-Identifier: GPL-2.0-only
//! Live Xvfb black-box regression test for `#4346`:
//! positive default extrusion on `YZ` (`+X`), `XZ` (`+Y`), and `XY` (`+Z`) origin planes.
#![allow(unused_crate_dependencies)]
#![cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]

use oblikovati_api::{
    client::Client,
    wire::{
        AddConstraintArgs, AddSketchEntityArgs, BodyFaceGeometryArgs, BodyPhysicalPropertiesArgs,
        CreateDocumentArgs, CreateSketchArgs, featureargs,
    },
};
use oblikovati_bdd::{AppProcess, LaunchMode, WireCaller};

const SKETCH_SIDE_MM: f64 = 10.0;
const EXTRUDE_DIST_CM: f64 = 2.0;
const EXPECTED_CENTROID_MM: f64 = 10.0;
const EXPECTED_VOLUME_MM3: f64 = 2000.0;
const BOUNDS_TOL_CM: f64 = 1.0e-4; // tol:metric
const CENTROID_TOL_MM: f64 = 1.0e-3; // tol:metric
const VOLUME_TOL_MM3: f64 = 1.0e-2; // tol:metric
const AXIS_ALIGN_TOL: f64 = 0.99; // tol:unit_normal

#[test]
fn live_default_extrude_extends_positive_along_yz_xz_and_xy_normals() {
    let proc = spawn_live_desktop();
    let client = proc.client();
    let cases = [
        ("yz", 0usize, "OriginYzPositiveX"),
        ("xz", 1usize, "OriginXzPositiveY"),
        ("xy", 2usize, "OriginXyPositiveZ"),
    ];
    for (plane, axis, name) in cases {
        verify_origin_plane_positive_extrude(&client, plane, axis, name);
    }
}

fn spawn_live_desktop() -> AppProcess {
    let proc = AppProcess::spawn_with_env(
        LaunchMode::LiveWindowTcp,
        &[],
        &[
            ("OBLIKOVATI_DISABLE_AUTO_UPDATE", "1"),
            ("WAYLAND_DISPLAY", ""),
            ("WINIT_UNIX_BACKEND", "x11"),
        ],
    )
    .expect("spawn live oblikovati desktop window");
    #[cfg(target_os = "linux")]
    {
        let win = proc
            .wait_for_os_window(150)
            .expect("mapped live X11 window");
        assert!(win.bounds[2] >= 640 && win.bounds[3] >= 400);
    }
    proc
}

fn verify_origin_plane_positive_extrude(
    client: &Client<&WireCaller>,
    plane: &str,
    axis: usize,
    doc_name: &str,
) {
    let sketch_index = create_part_and_origin_sketch(client, plane, doc_name);
    draw_closed_square(client, sketch_index);
    extrude_with_default_direction(client, sketch_index);
    assert_positive_axis_centroid(client, plane, axis);
    assert_positive_axis_bounds(client, plane, axis);
}

fn create_part_and_origin_sketch(client: &Client<&WireCaller>, plane: &str, doc_name: &str) -> i64 {
    let part = client
        .documents()
        .create(&CreateDocumentArgs {
            type_: "part".into(),
            name: doc_name.into(),
            ..Default::default()
        })
        .expect("documents.create(part)");
    assert!(part.id > 0);
    let sketch = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: plane.into(),
            ..Default::default()
        })
        .expect("sketch.create(origin plane)");
    sketch.sketch_index
}

fn draw_closed_square(client: &Client<&WireCaller>, sketch_index: i64) {
    let s = SKETCH_SIDE_MM;
    let segments = [
        ([0.0, 0.0], [s, 0.0]),
        ([s, 0.0], [s, s]),
        ([s, s], [0.0, s]),
        ([0.0, s], [0.0, 0.0]),
    ];
    let points: Vec<[u64; 2]> = segments
        .into_iter()
        .map(|(p0, p1)| add_line(client, sketch_index, p0, p1))
        .collect();
    for idx in 0..points.len() {
        let next = (idx + 1) % points.len();
        add_coincident_corner(client, sketch_index, points[idx][1], points[next][0]);
    }
}

fn add_line(
    client: &Client<&WireCaller>,
    sketch_index: i64,
    p0: [f64; 2],
    p1: [f64; 2],
) -> [u64; 2] {
    let reply = client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index,
            kind: "line".into(),
            points: Some(vec![Some(vec![p0[0], p0[1]]), Some(vec![p1[0], p1[1]])]),
            ..Default::default()
        })
        .expect("sketch.addEntity(line)");
    let ids = reply.point_i_ds.as_deref().unwrap_or(&[]);
    [
        ids.first().copied().unwrap_or(0),
        ids.get(1).copied().unwrap_or(0),
    ]
}

fn add_coincident_corner(
    client: &Client<&WireCaller>,
    sketch_index: i64,
    first_pt: u64,
    second_pt: u64,
) {
    if first_pt == 0 || second_pt == 0 || first_pt == second_pt {
        return;
    }
    client
        .constrain()
        .add(&AddConstraintArgs {
            sketch_index,
            kind: "coincident".into(),
            entities: Some(vec![first_pt, second_pt]),
            ..Default::default()
        })
        .expect("constrain.add(coincident)");
}

fn extrude_with_default_direction(client: &Client<&WireCaller>, sketch_index: i64) {
    let extrude = featureargs::Extrude {
        sketch_index,
        distance: "20 mm".into(),
        operation: "new".into(),
        ..Default::default()
    };
    client
        .features()
        .add_feature(&extrude)
        .expect("features.add(extrude) with default direction");
}

fn assert_positive_axis_centroid(client: &Client<&WireCaller>, plane: &str, axis: usize) {
    let props = client
        .body()
        .physical_properties(&BodyPhysicalPropertiesArgs {
            body_index: 0,
            ..Default::default()
        })
        .expect("body.physicalProps");
    assert!(
        (props.volume_mm3 - EXPECTED_VOLUME_MM3).abs() < VOLUME_TOL_MM3,
        "{plane}: expected volume {EXPECTED_VOLUME_MM3} mm^3, got {}",
        props.volume_mm3
    );
    let centroid = [
        props.centroid_x_mm,
        props.centroid_y_mm,
        props.centroid_z_mm,
    ];
    assert!(
        (centroid[axis] - EXPECTED_CENTROID_MM).abs() < CENTROID_TOL_MM,
        "{plane}: expected positive centroid[{axis}] = +{EXPECTED_CENTROID_MM} mm, got {:?}",
        centroid
    );
}

fn assert_positive_axis_bounds(client: &Client<&WireCaller>, plane: &str, axis: usize) {
    let face_keys = collect_body_face_keys(client);
    assert_eq!(face_keys.len(), 6, "{plane}: expected 6 planar faces");
    let caps = axis_cap_coordinates(client, &face_keys, axis);
    assert_eq!(
        caps.len(),
        2,
        "{plane}: expected 2 cap faces along axis {axis}"
    );
    let min_coord = caps[0].0.min(caps[1].0);
    let max_coord = caps[0].0.max(caps[1].0);
    assert!(
        min_coord.abs() < BOUNDS_TOL_CM,
        "{plane}: expected min bound 0.0 cm on axis {axis}, got {min_coord}"
    );
    assert!(
        (max_coord - EXTRUDE_DIST_CM).abs() < BOUNDS_TOL_CM && max_coord > 0.0,
        "{plane}: expected positive max bound +{EXTRUDE_DIST_CM} cm on axis {axis}, got {max_coord}"
    );
}

fn collect_body_face_keys(client: &Client<&WireCaller>) -> Vec<String> {
    let keys = client
        .model()
        .reference_keys()
        .expect("model.referenceKeys");
    keys.bodies
        .unwrap_or_default()
        .into_iter()
        .next()
        .and_then(|body| body.faces)
        .unwrap_or_default()
        .into_iter()
        .map(|face| face.key)
        .collect()
}

fn axis_cap_coordinates(
    client: &Client<&WireCaller>,
    face_keys: &[String],
    axis: usize,
) -> Vec<(f64, f64)> {
    let mut caps = Vec::new();
    for face_key in face_keys {
        if let Some(cap) = inspect_axis_cap(client, face_key, axis) {
            caps.push(cap);
        }
    }
    caps
}

fn inspect_axis_cap(
    client: &Client<&WireCaller>,
    face_key: &str,
    axis: usize,
) -> Option<(f64, f64)> {
    let geom = client
        .body()
        .face_geometry(&BodyFaceGeometryArgs {
            body_index: 0,
            face_key: face_key.to_owned(),
            ..Default::default()
        })
        .expect("body.faceGeometry");
    let normal = geom.surface.normal.as_deref()?;
    let origin = geom.surface.origin.as_deref()?;
    (normal.get(axis).copied().unwrap_or(0.0).abs() > AXIS_ALIGN_TOL)
        .then(|| (origin[axis], normal[axis]))
}
