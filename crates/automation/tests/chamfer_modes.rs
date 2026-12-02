// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end automation tests for two-distance and distance-angle chamfers (#4237).
use oblikovati_api::{
    client::Client,
    json::JsonValue,
    wire::{AddFeatureArgs, AddSketchEntityArgs, CreateSketchArgs},
};
use oblikovati_automation::{
    CertifiedFilletAccess, FileHost, PartReplayService, PartUpdateAccess,
    feature_args_schema::accepted_keys,
};
use oblikovati_persistence::file_access::MemoryDocumentFiles;
use serde_json::json;
use std::f64::consts::PI;

#[allow(dead_code)]
#[path = "draft/harness.rs"]
mod harness;
use harness::{
    SilentObserver, TestExtrudeAccess, TestFiles, TestGuids, current_volume_and_normals,
    part_workspace_mm,
};

fn fillet_backend(replay: &PartReplayService) -> CertifiedFilletAccess {
    let policy = <PartReplayService as PartUpdateAccess<
        SilentObserver,
        SilentObserver,
        MemoryDocumentFiles,
    >>::resolution_policy(replay)
    .expect("policy");
    CertifiedFilletAccess::new(policy).expect("fillet access")
}

fn build_hollow_cylinder_mm(
    files: &mut TestFiles,
    guids: &mut TestGuids,
    replay: &mut PartReplayService,
    extrude: &TestExtrudeAccess,
    outer_radius_mm: f64,
    inner_radius_mm: f64,
    length_mm: f64,
) {
    let client = Client::new(
        FileHost::new(files, guids, "test")
            .with_extrusion(extrude)
            .with_part_update(replay),
    );
    let sk = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("create sketch");
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sk.sketch_index,
            kind: "circle".into(),
            points: Some(vec![Some(vec![0.0, 0.0])]),
            radius: format!("{outer_radius_mm} mm"),
            ..Default::default()
        })
        .expect("outer circle");
    if inner_radius_mm > 0.0 {
        client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: sk.sketch_index,
                kind: "circle".into(),
                points: Some(vec![Some(vec![0.0, 0.0])]),
                radius: format!("{inner_radius_mm} mm"),
                ..Default::default()
            })
            .expect("inner circle");
    }
    client
        .features()
        .add(&AddFeatureArgs {
            kind: "extrude".into(),
            args: JsonValue(Some(json!({
                "sketchIndex": sk.sketch_index,
                "profileIndex": 0,
                "distance": format!("{length_mm} mm"),
                "operation": "new"
            }))),
        })
        .expect("extrude cylinder");
}

fn body_edge_and_face_keys(
    files: &TestFiles,
    doc: u64,
    replay: &PartReplayService,
) -> (Vec<Vec<u8>>, Vec<Vec<u8>>) {
    let ws = files.workspace();
    let session = ws.session(doc).expect("session");
    let guid = ws.identity(doc).expect("id").internal_name;
    let current = replay.current_part(files, doc).expect("part");
    let body = current.ordered_bodies().next().expect("solid body");
    let edges = body
        .edge_reference_keys(session.history(), guid)
        .expect("edge keys");
    let faces = body
        .face_reference_keys(session.history(), guid)
        .expect("face keys");
    (edges, faces)
}

fn hex_key(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn find_circle_edges_by_radius_and_z(
    files: &TestFiles,
    doc: u64,
    replay: &PartReplayService,
    target_radius_cm: f64,
    target_z_cm: f64,
) -> Vec<Vec<u8>> {
    let ws = files.workspace();
    let session = ws.session(doc).expect("session");
    let guid = ws.identity(doc).expect("id").internal_name;
    let current = replay.current_part(files, doc).expect("part");
    let body = current.ordered_bodies().next().expect("solid body");
    let mut matched = Vec::new();
    for key in body
        .edge_reference_keys(session.history(), guid)
        .expect("edges")
    {
        let Ok(segs) = body.edge_display_segments(session.history(), guid, &key, 0.02) else {
            continue;
        };
        let Some([p0, _]) = segs.first() else {
            continue;
        };
        let Some([_, p1]) = segs.last() else {
            continue;
        };
        let r = (p0[0] * p0[0] + p0[1] * p0[1]).sqrt();
        if (r - target_radius_cm).abs() < 1e-2
            && (p0[2] - target_z_cm).abs() < 1e-2
            && (p1[2] - target_z_cm).abs() < 1e-2
        {
            matched.push(key);
        }
    }
    matched
}

#[test]
fn two_distance_chamfer_on_spinotto_hollow_cylinder_matches_volume_and_swaps_reference_face() {
    // 1) Spinotto hollow cylinder: OD 21 mm (R=10.5 mm), ID 11.6 mm (r=5.8 mm), length 57 mm.
    //    Two-distance chamfer 7.0 mm axial x 2.5 mm radial on both inner bore end circles.
    //    Analytical volume removed = 2 * pi * 0.7 * (0.58 * 0.25 + 0.25^2 / 3) = 0.72937 cm^3.
    let (mut files, doc, mut guids, mut replay, extrude) = part_workspace_mm();
    build_hollow_cylinder_mm(
        &mut files,
        &mut guids,
        &mut replay,
        &extrude,
        10.5,
        5.8,
        57.0,
    );
    let (vol_before, _) = current_volume_and_normals(&mut files, doc, &mut replay);
    let bottom_bore = find_circle_edges_by_radius_and_z(&files, doc, &replay, 0.58, 0.0);
    let top_bore = find_circle_edges_by_radius_and_z(&files, doc, &replay, 0.58, 5.7);
    assert_eq!(bottom_bore.len(), 1, "expected 1 bottom bore edge");
    assert_eq!(top_bore.len(), 1, "expected 1 top bore edge");

    let backend = fillet_backend(&replay);
    let client = Client::new(
        FileHost::new(&mut files, &mut guids, "test")
            .with_fillet(&backend)
            .with_part_update(&mut replay),
    );
    client
        .features()
        .add(&AddFeatureArgs {
            kind: "chamfer".into(),
            args: JsonValue(Some(json!({
                "edgeRefs": [hex_key(&bottom_bore[0]), hex_key(&top_bore[0])],
                "chamferType": "two-distance",
                "distance": "7 mm",
                "distance2": "2.5 mm",
                "referenceFaceGeom": {
                    "point": [5.8, 0.0, 28.5],
                    "normal": [-1.0, 0.0, 0.0]
                }
            }))),
        })
        .expect("spinotto two-distance chamfer should succeed");

    let (vol_after, _) = current_volume_and_normals(&mut files, doc, &mut replay);
    let removed = vol_before - vol_after;
    let expected_removed = 2.0 * PI * 0.7 * (0.58 * 0.25 + 0.25 * 0.25 / 3.0);
    assert!(
        (removed - expected_removed).abs() < 2e-3,
        "spinotto chamfer removed {removed:.5} cm^3, expected {expected_removed:.5} cm^3 (~0.729 cm^3)"
    );

    // 2) Verify swapping referenceFaceGeom swaps which face receives distance vs distance2.
    //    Solid cylinder: OD 20 mm (R=10 mm = 1.0 cm), length 30 mm (3.0 cm).
    //    distance = 6 mm (0.6 cm), distance2 = 2 mm (0.2 cm) on top circle (z = 30 mm).
    //    - Wall as referenceFaceGeom: 6 mm axial, 2 mm radial -> pi * 0.6 * (1.0 * 0.2 - 0.04/3) = 0.35186 cm^3.
    //    - Top cap as referenceFaceGeom: 6 mm radial, 2 mm axial -> pi * 0.2 * (1.0 * 0.6 - 0.36/3) = 0.30159 cm^3.
    let run_two_dist = |ref_geom: serde_json::Value, chamfer_type: &str| -> f64 {
        let (mut f, d, mut g, mut r, e) = part_workspace_mm();
        build_hollow_cylinder_mm(&mut f, &mut g, &mut r, &e, 10.0, 0.0, 30.0);
        let (vb, _) = current_volume_and_normals(&mut f, d, &mut r);
        let top_edge = find_circle_edges_by_radius_and_z(&f, d, &r, 1.0, 3.0);
        assert_eq!(top_edge.len(), 1);
        let b = fillet_backend(&r);
        Client::new(
            FileHost::new(&mut f, &mut g, "test")
                .with_fillet(&b)
                .with_part_update(&mut r),
        )
        .features()
        .add(&AddFeatureArgs {
            kind: "chamfer".into(),
            args: JsonValue(Some(json!({
                "edgeRefs": [hex_key(&top_edge[0])],
                "chamferType": chamfer_type,
                "distance": "6 mm",
                "distance2": "2 mm",
                "referenceFaceGeom": ref_geom
            }))),
        })
        .expect("two-distance chamfer on cylinder");
        let (va, _) = current_volume_and_normals(&mut f, d, &mut r);
        vb - va
    };

    let removed_wall_ref = run_two_dist(
        json!({ "point": [10.0, 0.0, 15.0], "normal": [1.0, 0.0, 0.0] }),
        "distance-distance",
    );
    let removed_cap_ref = run_two_dist(
        json!({ "point": [0.0, 0.0, 30.0], "normal": [0.0, 0.0, 1.0] }),
        "twoDistance",
    );
    let expected_wall = PI * 0.6 * (1.0 * 0.2 - 0.2 * 0.2 / 3.0);
    let expected_cap = PI * 0.2 * (1.0 * 0.6 - 0.6 * 0.6 / 3.0);
    assert!(
        (removed_wall_ref - expected_wall).abs() < 2e-3,
        "wall referenceFaceGeom removed {removed_wall_ref:.5}, expected {expected_wall:.5}"
    );
    assert!(
        (removed_cap_ref - expected_cap).abs() < 2e-3,
        "cap referenceFaceGeom removed {removed_cap_ref:.5}, expected {expected_cap:.5}"
    );
    assert!(
        (removed_wall_ref - removed_cap_ref).abs() > 0.04,
        "swapping referenceFaceGeom must swap distance vs distance2 faces"
    );

    // 3) Verify referenceFace (hex key) also works and matches referenceFaceGeom.
    let (mut f, d, mut g, mut r, e) = part_workspace_mm();
    build_hollow_cylinder_mm(&mut f, &mut g, &mut r, &e, 10.0, 0.0, 30.0);
    let (vb, _) = current_volume_and_normals(&mut f, d, &mut r);
    let top_edge = find_circle_edges_by_radius_and_z(&f, d, &r, 1.0, 3.0);
    let (_, faces) = body_edge_and_face_keys(&f, d, &r);
    let top_cap_key = {
        let ws = f.workspace();
        let session = ws.session(d).expect("session");
        let guid = ws.identity(d).expect("id").internal_name;
        let current = r.current_part(&f, d).expect("part");
        let body = current.ordered_bodies().next().expect("body");
        faces
            .into_iter()
            .find(|fk| {
                body.face_plane(session.history(), guid, fk)
                    .is_ok_and(|p| p.normal()[2] > 0.99)
            })
            .expect("top cap face")
    };
    let b = fillet_backend(&r);
    Client::new(
        FileHost::new(&mut f, &mut g, "test")
            .with_fillet(&b)
            .with_part_update(&mut r),
    )
    .features()
    .add(&AddFeatureArgs {
        kind: "chamfer".into(),
        args: JsonValue(Some(json!({
            "edgeRefs": [hex_key(&top_edge[0])],
            "chamferType": "two-distances",
            "distance": "6 mm",
            "distance2": "2 mm",
            "referenceFace": hex_key(&top_cap_key)
        }))),
    })
    .expect("two-distance chamfer with hex referenceFace");
    let (va, _) = current_volume_and_normals(&mut f, d, &mut r);
    assert!(
        ((vb - va) - expected_cap).abs() < 2e-3,
        "hex referenceFace removed {:.5}, expected {expected_cap:.5}",
        vb - va
    );
}

#[test]
fn distance_angle_chamfer_matches_exact_volume_for_30_and_45_deg() {
    let run_dist_angle = |chamfer_type: &str, angle: &str, ref_geom: serde_json::Value| -> f64 {
        let (mut f, d, mut g, mut r, e) = part_workspace_mm();
        build_hollow_cylinder_mm(&mut f, &mut g, &mut r, &e, 10.0, 0.0, 30.0);
        let (vb, _) = current_volume_and_normals(&mut f, d, &mut r);
        let top_edge = find_circle_edges_by_radius_and_z(&f, d, &r, 1.0, 3.0);
        let b = fillet_backend(&r);
        Client::new(
            FileHost::new(&mut f, &mut g, "test")
                .with_fillet(&b)
                .with_part_update(&mut r),
        )
        .features()
        .add(&AddFeatureArgs {
            kind: "chamfer".into(),
            args: JsonValue(Some(json!({
                "edgeRefs": [hex_key(&top_edge[0])],
                "chamferType": chamfer_type,
                "distance": "2 mm",
                "angle": angle,
                "referenceFaceGeom": ref_geom
            }))),
        })
        .expect("distance-angle chamfer should succeed");
        let (va, _) = current_volume_and_normals(&mut f, d, &mut r);
        vb - va
    };

    // 2 mm along wall, 30 deg -> radial leg = 0.2 * tan(30 deg).
    let d1 = 0.2_f64;
    let d2_30 = d1 * 30.0_f64.to_radians().tan();
    let expected_wall_30 = PI * d1 * (1.0 * d2_30 - d2_30 * d2_30 / 3.0);
    let removed_wall_30 = run_dist_angle(
        "distance-angle",
        "30 deg",
        json!({ "point": [10.0, 0.0, 15.0], "normal": [1.0, 0.0, 0.0] }),
    );
    assert!(
        (removed_wall_30 - expected_wall_30).abs() < 2e-3,
        "30 deg wall ref removed {removed_wall_30:.5}, expected {expected_wall_30:.5}"
    );

    // 2 mm along top cap, 30 deg -> axial leg = 0.2 * tan(30 deg).
    let expected_cap_30 = PI * d2_30 * (1.0 * d1 - d1 * d1 / 3.0);
    let removed_cap_30 = run_dist_angle(
        "distanceAngle",
        "30 deg",
        json!({ "point": [0.0, 0.0, 30.0], "normal": [0.0, 0.0, 1.0] }),
    );
    assert!(
        (removed_cap_30 - expected_cap_30).abs() < 2e-3,
        "30 deg cap ref removed {removed_cap_30:.5}, expected {expected_cap_30:.5}"
    );

    // 2 mm at 45 deg equals equal-distance 2 mm chamfer.
    let expected_45 = PI * d1 * (1.0 * d1 - d1 * d1 / 3.0);
    let removed_45 = run_dist_angle(
        "distance-and-angle",
        "45 deg",
        json!({ "point": [0.0, 0.0, 30.0], "normal": [0.0, 0.0, 1.0] }),
    );
    assert!(
        (removed_45 - expected_45).abs() < 2e-3,
        "45 deg removed {removed_45:.5}, expected {expected_45:.5}"
    );
}

#[test]
fn list_feature_kinds_documents_chamfer_types_and_reference_face_geom() {
    let (mut files, _, mut guids, _, _) = part_workspace_mm();
    let listed = Client::new(FileHost::new(&mut files, &mut guids, "test"))
        .features()
        .list()
        .expect("features.list")
        .kinds
        .expect("kinds");
    let chamfer = listed
        .iter()
        .find(|info| info.kind == "chamfer")
        .expect("chamfer kind in schema");
    assert!(
        chamfer.summary.contains("referenceFaceGeom"),
        "chamfer summary should explain referenceFaceGeom rule: {}",
        chamfer.summary
    );

    let keys = accepted_keys("chamfer").expect("chamfer accepted keys");
    assert!(
        keys.contains(&"referenceFaceGeom"),
        "expected referenceFaceGeom in accepted_keys(\"chamfer\"): {keys:?}"
    );

    let schema = chamfer.schema.0.as_ref().expect("chamfer schema object");
    let props = schema["properties"].as_object().expect("properties");
    assert!(
        props.contains_key("referenceFaceGeom"),
        "expected referenceFaceGeom property in chamfer schema"
    );
    let types = props["chamferType"]["enum"]
        .as_array()
        .expect("chamferType enum");
    for expected in [
        "equal",
        "equal-distance",
        "equalDistance",
        "two-distance",
        "two-distances",
        "distance-distance",
        "twoDistance",
        "distanceDistance",
        "distance-angle",
        "distance-and-angle",
        "distanceAngle",
    ] {
        assert!(
            types.iter().any(|v| v == expected),
            "expected {expected:?} in chamferType enum: {types:?}"
        );
    }
}
