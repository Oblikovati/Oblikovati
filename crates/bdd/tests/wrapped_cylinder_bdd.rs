// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Tier-3 BDD tests for wrapped cylindrical sketch Boss (#4187) and Flipped Pocket (#4189)
//! against a live native `oblikovati` window over `--automation-listen`.
#![allow(unused_crate_dependencies)]
#![cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]

use oblikovati_api::{
    json::JsonValue,
    wire::{
        AddConstraintArgs, AddFeatureArgs, AddSketchEntityArgs, BodyFaceGeometryArgs,
        BodyPhysicalPropertiesArgs, CaptureWindowArgs, CreateDocumentArgs, CreateSketchArgs,
        OpenDocumentArgs, SaveDocumentAsArgs,
    },
};
use oblikovati_bdd::{AppProcess, LaunchMode};
use serde_json::json;
use std::time::Instant;
use tempfile::TempDir;

fn volume_cm3(proc: &AppProcess) -> f64 {
    proc.client()
        .body()
        .physical_properties(&BodyPhysicalPropertiesArgs {
            body_index: 0,
            ..Default::default()
        })
        .expect("body.physicalProperties")
        .volume_mm3
        / 1000.0
}

fn create_base_cylinder(proc: &AppProcess, name: &str) -> (u64, String, f64) {
    let client = proc.client();
    let doc = client
        .documents()
        .create(&CreateDocumentArgs {
            type_: "part".into(),
            name: name.into(),
            ..Default::default()
        })
        .expect("documents.create(part)");
    let sk = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("sketch.create(xy)")
        .sketch_index;
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sk,
            kind: "circle".into(),
            points: Some(vec![Some(vec![0.0, 0.0])]),
            radius: "100 mm".into(),
            ..Default::default()
        })
        .expect("sketch.addEntity(circle)");
    client
        .features()
        .add(&AddFeatureArgs {
            kind: "extrude".into(),
            args: JsonValue(Some(json!({
                "sketchIndex": sk,
                "distance": "200 mm"
            }))),
        })
        .expect("features.add(extrude cylinder)");
    let base_vol = volume_cm3(proc);
    let cyl_face = find_cylindrical_face_key(proc);
    (doc.id, cyl_face, base_vol)
}

fn find_cylindrical_face_key(proc: &AppProcess) -> String {
    let client = proc.client();
    let refs = client
        .model()
        .reference_keys()
        .expect("model.referenceKeys");
    let bodies = refs.bodies.unwrap_or_default();
    let faces = bodies[0].faces.as_deref().unwrap_or_default();
    for face in faces {
        let geom = client
            .body()
            .face_geometry(&BodyFaceGeometryArgs {
                body_index: 0,
                face_key: face.key.clone(),
                ..Default::default()
            })
            .expect("body.faceGeometry");
        if geom.surface.kind == "cylinder" {
            return face.key.clone();
        }
    }
    panic!("expected one named cylindrical lateral face on extruded circle");
}

fn draw_developed_rect_mm(proc: &AppProcess, sk: i64, s0: f64, s1: f64, z0: f64, z1: f64) {
    let mut pts = Vec::with_capacity(4);
    for [a, b] in [
        [[s0, z0], [s1, z0]],
        [[s1, z0], [s1, z1]],
        [[s1, z1], [s0, z1]],
        [[s0, z1], [s0, z0]],
    ] {
        let reply = proc
            .client()
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: sk,
                kind: "line".into(),
                points: Some(vec![Some(a.to_vec()), Some(b.to_vec())]),
                ..Default::default()
            })
            .expect("sketch.addEntity(line)");
        let ids = reply.point_i_ds.as_deref().unwrap_or(&[]);
        pts.push([
            ids.first().copied().unwrap_or(0),
            ids.get(1).copied().unwrap_or(0),
        ]);
    }
    for i in 0..4 {
        let next = (i + 1) % 4;
        proc.client()
            .constrain()
            .add(&AddConstraintArgs {
                sketch_index: sk,
                kind: "coincident".into(),
                entities: Some(vec![pts[i][1], pts[next][0]]),
                ..Default::default()
            })
            .expect("coincident wrapped corner");
    }
}

#[test]
fn wrapped_cylinder_boss_and_flipped_pocket_end_to_end_live_window() {
    let tmp = TempDir::new().expect("tempdir");
    let proc = AppProcess::spawn_with_env(
        LaunchMode::from_env(),
        &[],
        &[("OBLIKOVATI_DISABLE_AUTO_UPDATE", "1")],
    )
    .expect("spawn live oblikovati");
    let client = proc.client();

    // #4187: Wrapped cylindrical Boss with explicit seam, undo/redo, save/reopen, and latency budget.
    let (doc_id, cyl_face, base_vol) = create_base_cylinder(&proc, "WrappedBossPart");
    let sk_boss = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: format!("wrapped:{cyl_face}@0.25"),
            ..Default::default()
        })
        .expect("sketch.create(wrapped)");
    assert_eq!(sk_boss.plane, "wrapped-cylinder");
    draw_developed_rect_mm(&proc, sk_boss.sketch_index, -15.0, 15.0, 50.0, 90.0);

    let t_boss = Instant::now();
    client
        .features()
        .add(&AddFeatureArgs {
            kind: "extrude".into(),
            args: JsonValue(Some(json!({
                "sketchIndex": sk_boss.sketch_index,
                "distance": "20 mm",
                "direction": "positive"
            }))),
        })
        .expect("features.add(wrapped boss)");
    let boss_commit_ms = t_boss.elapsed().as_secs_f64() * 1000.0;
    let commit_budget_ms = if cfg!(debug_assertions) {
        10_000.0
    } else {
        1000.0
    };
    eprintln!(
        "wrapped_cylinder_bdd: boss commit = {boss_commit_ms:.1} ms (budget {commit_budget_ms:.0} ms)"
    );
    assert!(
        boss_commit_ms < commit_budget_ms,
        "boss commit latency {boss_commit_ms:.1} ms exceeds {commit_budget_ms:.0} ms budget"
    );

    let boss_vol = volume_cm3(&proc);
    let expected_boss_delta = 12.0 * (12.0_f64.powi(2) - 10.0_f64.powi(2)) / 20.0;
    assert!(((boss_vol - base_vol) - expected_boss_delta).abs() < 0.05);

    client.transactions().undo().expect("undo boss");
    assert!((volume_cm3(&proc) - base_vol).abs() < 1e-2);
    client.transactions().redo().expect("redo boss");
    assert!((volume_cm3(&proc) - boss_vol).abs() < 1e-2);

    let boss_opd = tmp.path().join("wrapped-boss.opd");
    client
        .documents()
        .save_as(&SaveDocumentAsArgs {
            document: doc_id,
            new_full_document_name: boss_opd.to_string_lossy().into_owned(),
        })
        .expect("save wrapped boss");
    client
        .documents()
        .open(&OpenDocumentArgs {
            full_document_name: boss_opd.to_string_lossy().into_owned(),
            ..Default::default()
        })
        .expect("reopen wrapped boss");
    assert!((volume_cm3(&proc) - boss_vol).abs() < 1e-2);

    // #4189: Wrapped cylindrical Flipped Pocket + invalid cut refusal before publishing.
    let (_, cyl_face2, base_vol2) = create_base_cylinder(&proc, "WrappedPocketPart");
    let sk_pkt = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: format!("face:{cyl_face2}@0.0"),
            ..Default::default()
        })
        .expect("sketch.create(face->wrapped)");
    assert_eq!(sk_pkt.plane, "wrapped-cylinder");
    draw_developed_rect_mm(&proc, sk_pkt.sketch_index, -15.0, 15.0, 60.0, 100.0);

    let bad_cut = client.features().add(&AddFeatureArgs {
        kind: "extrude".into(),
        args: JsonValue(Some(json!({
            "sketchIndex": sk_pkt.sketch_index,
            "distance": "120 mm",
            "direction": "negative"
        }))),
    });
    assert!(bad_cut.is_err(), "invalid inward pocket must be refused");
    assert!((volume_cm3(&proc) - base_vol2).abs() < 1e-2);

    let t_pkt = Instant::now();
    client
        .features()
        .add(&AddFeatureArgs {
            kind: "extrude".into(),
            args: JsonValue(Some(json!({
                "sketchIndex": sk_pkt.sketch_index,
                "distance": "15 mm",
                "direction": "negative"
            }))),
        })
        .expect("features.add(wrapped pocket)");
    let pkt_commit_ms = t_pkt.elapsed().as_secs_f64() * 1000.0;
    eprintln!(
        "wrapped_cylinder_bdd: pocket commit = {pkt_commit_ms:.1} ms (budget {commit_budget_ms:.0} ms)"
    );
    assert!(
        pkt_commit_ms < commit_budget_ms,
        "pocket commit latency {pkt_commit_ms:.1} ms exceeds {commit_budget_ms:.0} ms budget"
    );

    let pocket_vol = volume_cm3(&proc);
    let expected_pkt_delta = -12.0 * (10.0_f64.powi(2) - 8.5_f64.powi(2)) / 20.0;
    assert!(((pocket_vol - base_vol2) - expected_pkt_delta).abs() < 0.05);

    client.transactions().undo().expect("undo pocket");
    assert!((volume_cm3(&proc) - base_vol2).abs() < 1e-2);
    client.transactions().redo().expect("redo pocket");
    assert!((volume_cm3(&proc) - pocket_vol).abs() < 1e-2);

    let shot_path = tmp.path().join("wrapped-pocket.png");
    let shot = client
        .view()
        .capture_window(&CaptureWindowArgs {
            path: shot_path.to_string_lossy().into_owned(),
        })
        .expect("viewport.captureWindow");
    assert!(shot.width >= 640 && shot.height >= 400);
    assert!(shot_path.is_file());
}
