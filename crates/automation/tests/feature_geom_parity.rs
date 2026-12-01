// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end Martensite integration tests for `features.add` geometric selectors
//! (`fillet`/`chamfer` `edgesGeom`, `shell` `facesGeom`), `mirror` `mode: "body"`,
//! and `workPlanes.create` `"offsetFromPlane"` alias (#4217).
use oblikovati_api::{
    client::Client,
    json::JsonValue,
    wire::{AddFeatureArgs, CreateWorkPlaneArgs},
};
use oblikovati_automation::{CertifiedFilletAccess, FileHost, PartReplayService, PartUpdateAccess};
use oblikovati_persistence::file_access::MemoryDocumentFiles;
use serde_json::json;

#[path = "draft/harness.rs"]
mod harness;
use harness::{
    SilentObserver, add_extruded_block_40x20x30_mm, current_volume_and_normals, part_workspace_mm,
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

#[test]
fn fillet_edges_geom_rounds_exact_edge_and_refuses_unmatched() {
    let (mut files, doc, mut guids, mut replay, extrude) = part_workspace_mm();
    add_extruded_block_40x20x30_mm(&mut files, &mut guids, &mut replay, &extrude);
    let fillet = fillet_backend(&replay);

    let (vol_before, _) = current_volume_and_normals(&mut files, doc, &mut replay);
    assert!((vol_before - 24.0).abs() < 1e-5);

    let reply = Client::new(
        FileHost::new(&mut files, &mut guids, "test")
            .with_extrusion(&extrude)
            .with_fillet(&fillet)
            .with_part_update(&mut replay),
    )
    .features()
    .add(&AddFeatureArgs {
        kind: "fillet".into(),
        args: JsonValue(Some(json!({
            "radius": "3 mm",
            "edgesGeom": [{
                "midpoint": [20.0, 0.0, 30.0],
                "direction": [1.0, 0.0, 0.0]
            }]
        }))),
    })
    .expect("fillet by edgesGeom should succeed");
    let reply_json = reply.0.expect("fillet reply");
    assert_eq!(reply_json["kind"], "fillet");
    assert_eq!(reply_json["healthy"], true);
    assert_eq!(reply_json["bodies"], 1);

    let expected_removed = (1.0 - std::f64::consts::FRAC_PI_4) * 0.3_f64.powi(2) * 4.0;
    let (vol_after, _) = current_volume_and_normals(&mut files, doc, &mut replay);
    assert!(
        ((vol_before - vol_after) - expected_removed).abs() < 1e-4,
        "expected removed volume {expected_removed}, got {}",
        vol_before - vol_after
    );

    let gen_before = files.workspace().session(doc).unwrap().generation();
    let err = Client::new(
        FileHost::new(&mut files, &mut guids, "test")
            .with_extrusion(&extrude)
            .with_fillet(&fillet)
            .with_part_update(&mut replay),
    )
    .features()
    .add(&AddFeatureArgs {
        kind: "fillet".into(),
        args: JsonValue(Some(json!({
            "radius": "2 mm",
            "edgesGeom": [{
                "midpoint": [999.0, 888.0, 777.0],
                "direction": [0.0, 1.0, 0.0]
            }]
        }))),
    })
    .expect_err("unmatched fillet edgesGeom must fail");
    let msg = err.to_string();
    assert!(msg.contains("999.0") && msg.contains("direction"), "{msg}");
    assert_eq!(
        files.workspace().session(doc).unwrap().generation(),
        gen_before
    );
}

#[test]
fn chamfer_edges_geom_bevels_exact_edge_and_refuses_unmatched() {
    let (mut files, doc, mut guids, mut replay, extrude) = part_workspace_mm();
    add_extruded_block_40x20x30_mm(&mut files, &mut guids, &mut replay, &extrude);
    let fillet = fillet_backend(&replay);

    let (vol_before, _) = current_volume_and_normals(&mut files, doc, &mut replay);
    let reply = Client::new(
        FileHost::new(&mut files, &mut guids, "test")
            .with_extrusion(&extrude)
            .with_fillet(&fillet)
            .with_part_update(&mut replay),
    )
    .features()
    .add(&AddFeatureArgs {
        kind: "chamfer".into(),
        args: JsonValue(Some(json!({
            "distance": "3 mm",
            "edgesGeom": [{
                "midpoint": [20.0, 0.0, 30.0],
                "direction": [1.0, 0.0, 0.0]
            }]
        }))),
    })
    .expect("chamfer by edgesGeom should succeed");
    let reply_json = reply.0.expect("chamfer reply");
    assert_eq!(reply_json["kind"], "chamfer");
    assert_eq!(reply_json["healthy"], true);
    assert_eq!(reply_json["bodies"], 1);

    let expected_removed = 0.5 * 0.3_f64.powi(2) * 4.0;
    let (vol_after, _) = current_volume_and_normals(&mut files, doc, &mut replay);
    assert!(
        ((vol_before - vol_after) - expected_removed).abs() < 1e-4,
        "expected removed volume {expected_removed}, got {}",
        vol_before - vol_after
    );

    let err = Client::new(
        FileHost::new(&mut files, &mut guids, "test")
            .with_extrusion(&extrude)
            .with_fillet(&fillet)
            .with_part_update(&mut replay),
    )
    .features()
    .add(&AddFeatureArgs {
        kind: "chamfer".into(),
        args: JsonValue(Some(json!({
            "distance": "2 mm",
            "edgesGeom": [{
                "midpoint": [123.0, 456.0, 789.0],
                "direction": [1.0, 0.0, 0.0]
            }]
        }))),
    })
    .expect_err("unmatched chamfer edgesGeom must fail");
    let msg = err.to_string();
    assert!(msg.contains("123.0") && msg.contains("direction"), "{msg}");
}

#[test]
fn shell_faces_geom_accepts_centroid_and_point_and_refuses_unmatched() {
    for key in ["centroid", "point"] {
        let (mut files, doc, mut guids, mut replay, extrude) = part_workspace_mm();
        add_extruded_block_40x20x30_mm(&mut files, &mut guids, &mut replay, &extrude);

        let selector = json!({
            key: [20.0, 10.0, 30.0],
            "normal": [0.0, 0.0, 1.0]
        });
        let reply = Client::new(
            FileHost::new(&mut files, &mut guids, "test")
                .with_extrusion(&extrude)
                .with_part_update(&mut replay),
        )
        .features()
        .add(&AddFeatureArgs {
            kind: "shell".into(),
            args: JsonValue(Some(json!({
                "thickness": "2 mm",
                "facesGeom": [selector]
            }))),
        })
        .unwrap_or_else(|e| panic!("shell by facesGeom ({key}) failed: {e}"));
        let reply_json = reply.0.expect("shell reply");
        assert_eq!(reply_json["kind"], "shell");
        assert_eq!(reply_json["healthy"], true);
        assert_eq!(reply_json["bodies"], 1);

        // 40x20x30 mm hollow with 2 mm wall and open top: 24.0 - 3.6 * 1.6 * 2.8 = 7.872 cm^3.
        let (vol_after, _) = current_volume_and_normals(&mut files, doc, &mut replay);
        let expected = 24.0 - 3.6 * 1.6 * 2.8;
        assert!(
            (vol_after - expected).abs() < 1e-4,
            "shell ({key}): expected {expected}, got {vol_after}"
        );
    }

    let (mut files, _doc, mut guids, mut replay, extrude) = part_workspace_mm();
    add_extruded_block_40x20x30_mm(&mut files, &mut guids, &mut replay, &extrude);
    let err = Client::new(
        FileHost::new(&mut files, &mut guids, "test")
            .with_extrusion(&extrude)
            .with_part_update(&mut replay),
    )
    .features()
    .add(&AddFeatureArgs {
        kind: "shell".into(),
        args: JsonValue(Some(json!({
            "thickness": "2 mm",
            "facesGeom": [{
                "centroid": [999.0, 888.0, 777.0],
                "normal": [0.0, 0.0, 1.0]
            }]
        }))),
    })
    .expect_err("unmatched shell facesGeom must fail");
    assert!(err.to_string().contains("999.0"), "{err}");
}

#[test]
fn mirror_body_mode_supports_join_new_body_and_remove_original() {
    // 1. Join across X=0 merges the reflected half into one 48 cm^3 solid.
    {
        let (mut files, doc, mut guids, mut replay, extrude) = part_workspace_mm();
        add_extruded_block_40x20x30_mm(&mut files, &mut guids, &mut replay, &extrude);
        let reply = Client::new(
            FileHost::new(&mut files, &mut guids, "test")
                .with_extrusion(&extrude)
                .with_part_update(&mut replay),
        )
        .features()
        .add(&AddFeatureArgs {
            kind: "mirror".into(),
            args: JsonValue(Some(json!({
                "mode": "body",
                "operation": "join",
                "origin": [0.0, 0.0, 0.0],
                "normal": [1.0, 0.0, 0.0]
            }))),
        })
        .expect("mirror body join should succeed");
        let reply_json = reply.0.expect("mirror reply");
        assert_eq!(reply_json["kind"], "mirror");
        assert_eq!(reply_json["bodies"], 1);
        let (vol, _) = current_volume_and_normals(&mut files, doc, &mut replay);
        assert!((vol - 48.0).abs() < 1e-4, "expected 48.0 cm^3, got {vol}");
    }

    // 2. NewBody across X=-1 cm produces 2 disjoint 24 cm^3 solids.
    {
        let (mut files, doc, mut guids, mut replay, extrude) = part_workspace_mm();
        add_extruded_block_40x20x30_mm(&mut files, &mut guids, &mut replay, &extrude);
        let reply = Client::new(
            FileHost::new(&mut files, &mut guids, "test")
                .with_extrusion(&extrude)
                .with_part_update(&mut replay),
        )
        .features()
        .add(&AddFeatureArgs {
            kind: "mirror".into(),
            args: JsonValue(Some(json!({
                "mode": "body",
                "operation": "newBody",
                "origin": [-1.0, 0.0, 0.0],
                "normal": [1.0, 0.0, 0.0]
            }))),
        })
        .expect("mirror body newBody should succeed");
        let reply_json = reply.0.expect("mirror reply");
        assert_eq!(reply_json["bodies"], 2);
        let guid = files.workspace().identity(doc).unwrap().internal_name;
        let history = files.workspace().session(doc).unwrap().history();
        let current = replay.current_part(&files, doc).unwrap();
        let total_vol: f64 = current
            .ordered_bodies()
            .map(|b| b.volume(history, guid).unwrap())
            .sum();
        assert!((total_vol - 48.0).abs() < 1e-4, "got {total_vol}");
    }

    // 3. RemoveOriginal replaces the solid with its 24 cm^3 reflection.
    {
        let (mut files, doc, mut guids, mut replay, extrude) = part_workspace_mm();
        add_extruded_block_40x20x30_mm(&mut files, &mut guids, &mut replay, &extrude);
        let reply = Client::new(
            FileHost::new(&mut files, &mut guids, "test")
                .with_extrusion(&extrude)
                .with_part_update(&mut replay),
        )
        .features()
        .add(&AddFeatureArgs {
            kind: "mirror".into(),
            args: JsonValue(Some(json!({
                "mode": "body",
                "removeOriginal": true,
                "origin": [0.0, 0.0, 0.0],
                "normal": [1.0, 0.0, 0.0]
            }))),
        })
        .expect("mirror body removeOriginal should succeed");
        let reply_json = reply.0.expect("mirror reply");
        assert_eq!(reply_json["bodies"], 1);
        let (vol, _) = current_volume_and_normals(&mut files, doc, &mut replay);
        assert!((vol - 24.0).abs() < 1e-4, "expected 24.0 cm^3, got {vol}");
    }
}

#[test]
fn work_planes_create_accepts_offset_from_plane_alias() {
    let (mut files, _doc, mut guids, mut replay, extrude) = part_workspace_mm();
    let created = Client::new(
        FileHost::new(&mut files, &mut guids, "test")
            .with_extrusion(&extrude)
            .with_part_update(&mut replay),
    )
    .work_planes()
    .create(&CreateWorkPlaneArgs {
        kind: "offsetFromPlane".into(),
        refs: Some(vec!["origin/plane/xy".into()]),
        offset: "15 mm".into(),
        ..Default::default()
    })
    .expect("workPlanes.create with offsetFromPlane alias should succeed");
    assert!(created.healthy);

    let listed = Client::new(
        FileHost::new(&mut files, &mut guids, "test")
            .with_extrusion(&extrude)
            .with_part_update(&mut replay),
    )
    .work_planes()
    .list()
    .expect("workPlanes.list")
    .planes
    .expect("planes");
    let plane = listed
        .iter()
        .find(|p| p.ref_ == created.ref_)
        .expect("created plane in list");
    assert!(plane.healthy);
    assert_eq!(plane.origin.as_deref(), Some([0.0, 0.0, 15.0].as_slice()));
    assert_eq!(plane.normal.as_deref(), Some([0.0, 0.0, 1.0].as_slice()));
}
