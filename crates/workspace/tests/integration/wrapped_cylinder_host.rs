// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end `WorkspaceHost` wire integration tests and native latency benchmark for
//! wrapped cylindrical sketch Boss (#4187) and Flipped Pocket (#4189).

use oblikovati_api::{client::Caller, wire::*};
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};
use std::time::Instant;

#[derive(Default)]
struct TestGuids(u64);

impl GuidSource for TestGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("cccc0000-0000-4000-8000-{:012x}", self.0)
            .parse()
            .unwrap())
    }
}

fn call_ok(host: &dyn Caller, method: &str, args: Value) -> Value {
    let raw = host
        .call(method, serde_json::to_string(&args).unwrap().as_bytes())
        .unwrap_or_else(|e| panic!("{method} failed: {e}"));
    serde_json::from_slice(&raw).unwrap()
}

fn call_err(host: &dyn Caller, method: &str, args: Value) -> String {
    host.call(method, serde_json::to_string(&args).unwrap().as_bytes())
        .expect_err(&format!("{method} expected error"))
        .to_string()
}

fn body_volume_cm3(host: &dyn Caller) -> f64 {
    call_ok(host, METHOD_BODY_PHYSICAL_PROPS, json!({"bodyIndex": 0}))["volumeMm3"]
        .as_f64()
        .expect("volumeMm3")
        / 1000.0
}

/// Build a cylinder of radius 100 mm (10 cm) and height 200 mm (20 cm), returning
/// `(lateral_cylindrical_face_hex, planar_cap_face_hex, base_volume_cm3)`.
pub(crate) fn create_cylinder_part(host: &dyn Caller) -> (String, String, f64) {
    call_ok(
        host,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "part", "name": "CylinderPart"}),
    );
    let sk = call_ok(host, METHOD_SKETCH_CREATE, json!({"plane": "xy"}))["sketchIndex"]
        .as_i64()
        .unwrap();
    call_ok(
        host,
        METHOD_SKETCH_ADD_ENTITY,
        json!({"sketchIndex": sk, "kind": "circle", "points": [[0.0, 0.0]], "radius": "100 mm"}),
    );
    call_ok(
        host,
        METHOD_FEATURES_ADD,
        json!({"kind": "extrude", "args": {"name": "Cylinder1", "sketchIndex": sk, "distance": "200 mm"}}),
    );
    let base_vol = body_volume_cm3(host);
    let expected_vol = std::f64::consts::PI * 10.0 * 10.0 * 20.0;
    assert!(
        (base_vol - expected_vol).abs() < 1e-2,
        "base cylinder volume {base_vol} vs {expected_vol}"
    );
    let refs = call_ok(host, METHOD_MODEL_REFERENCE_KEYS, json!({}));
    let faces = refs["bodies"][0]["faces"].as_array().expect("faces");
    let mut cylinder_face = None;
    let mut planar_face = None;
    for face in faces {
        let key = face["key"].as_str().unwrap().to_owned();
        let geom = call_ok(
            host,
            METHOD_BODY_FACE_GEOMETRY,
            json!({"bodyIndex": 0, "faceKey": key}),
        );
        match geom["surface"]["kind"].as_str() {
            Some("cylinder") => cylinder_face = Some(key),
            Some("plane") => planar_face = Some(key),
            _ => {}
        }
    }
    (
        cylinder_face.expect("cylindrical lateral face"),
        planar_face.expect("planar cap face"),
        base_vol,
    )
}

fn draw_rect_mm(host: &dyn Caller, sk: i64, s0: f64, s1: f64, z0: f64, z1: f64) {
    let [s0, s1, z0, z1] = [s0, s1, z0, z1].map(|value| value / 10.0);
    for [a, b] in [
        [[s0, z0], [s1, z0]],
        [[s1, z0], [s1, z1]],
        [[s1, z1], [s0, z1]],
        [[s0, z1], [s0, z0]],
    ] {
        call_ok(
            host,
            METHOD_SKETCH_ADD_ENTITY,
            json!({"sketchIndex": sk, "kind": "line", "points": [a, b]}),
        );
    }
}

#[test]
fn workspace_host_wrapped_cylinder_boss_and_flipped_pocket_replay_undo_save_reopen() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = TestGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.1.0");
    let (cyl_face, planar_face, base_vol) = create_cylinder_part(&host);

    // Refuses wrapped: prefix on a planar face.
    let err = call_err(
        &host,
        METHOD_SKETCH_CREATE,
        json!({"plane": format!("wrapped:{planar_face}@0.0")}),
    );
    assert!(
        err.contains("cylindrical"),
        "expected cylindrical face refusal, got: {err}"
    );
    // Allows face: prefix on a planar face.
    let planar_sk = call_ok(
        &host,
        METHOD_SKETCH_CREATE,
        json!({"plane": format!("face:{planar_face}")}),
    );
    assert_eq!(planar_sk["plane"].as_str(), Some("face"));

    // #4187: Create wrapped cylindrical sketch with explicit seam angle 0.25 rad.
    let wrapped_sk = call_ok(
        &host,
        METHOD_SKETCH_CREATE,
        json!({"plane": format!("wrapped:{cyl_face}@0.25")}),
    );
    assert_eq!(wrapped_sk["plane"].as_str(), Some("wrapped-cylinder"));
    let sk_boss = wrapped_sk["sketchIndex"].as_i64().unwrap();
    // Seam-crossing developed rectangle: [-15, 15] mm x [50, 90] mm ([-1.5, 1.5] x [5, 9] cm).
    draw_rect_mm(&host, sk_boss, -15.0, 15.0, 50.0, 90.0);

    // Conflicting direction/operation refused cleanly.
    let conflict = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({"kind": "extrude", "args": {"sketchIndex": sk_boss, "distance": "20 mm", "direction": "positive", "operation": "cut"}}),
    );
    assert!(conflict.contains("wrapped cylinder"));

    // Commit outward Boss (20 mm = 2.0 cm).
    call_ok(
        &host,
        METHOD_FEATURES_ADD,
        json!({"kind": "extrude", "args": {"name": "WrappedBoss1", "sketchIndex": sk_boss, "distance": "20 mm", "direction": "positive", "operation": "join"}}),
    );
    let boss_vol = body_volume_cm3(&host);
    let expected_boss_delta = 12.0 * (12.0_f64.powi(2) - 10.0_f64.powi(2)) / 20.0;
    assert!(
        ((boss_vol - base_vol) - expected_boss_delta).abs() < 0.05,
        "boss delta {} vs {}",
        boss_vol - base_vol,
        expected_boss_delta
    );

    // Undo / Redo Boss.
    call_ok(&host, METHOD_TRANSACTION_UNDO, json!({}));
    assert!((body_volume_cm3(&host) - base_vol).abs() < 1e-2);
    call_ok(&host, METHOD_TRANSACTION_REDO, json!({}));
    assert!((body_volume_cm3(&host) - boss_vol).abs() < 1e-2);

    // Save and reopen Boss `.opd`.
    let save_path = "/mem/wrapped-boss.opd";
    call_ok(
        &host,
        METHOD_DOCUMENTS_SAVE_AS,
        json!({"newFullDocumentName": save_path}),
    );
    let reopened = call_ok(
        &host,
        METHOD_DOCUMENTS_OPEN,
        json!({"fullDocumentName": save_path}),
    );
    assert!(reopened["id"].as_u64().unwrap() > 0);
    assert!((body_volume_cm3(&host) - boss_vol).abs() < 1e-2);

    // #4189: Fresh cylinder for Flipped Pocket + invalid cut refusal before publishing.
    let (cyl_face2, _, base_vol2) = create_cylinder_part(&host);
    let sk_pkt = call_ok(
        &host,
        METHOD_SKETCH_CREATE,
        json!({"plane": format!("face:{cyl_face2}@0.0")}),
    );
    assert_eq!(sk_pkt["plane"].as_str(), Some("wrapped-cylinder"));
    let sk_pkt_idx = sk_pkt["sketchIndex"].as_i64().unwrap();
    draw_rect_mm(&host, sk_pkt_idx, -15.0, 15.0, 60.0, 100.0);

    // Invalid inward cut (120 mm > 100 mm radius) must be refused BEFORE publishing.
    let bad_cut = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({"kind": "extrude", "args": {"name": "BadPocket", "sketchIndex": sk_pkt_idx, "distance": "120 mm", "direction": "flipped", "operation": "cut"}}),
    );
    assert!(!bad_cut.is_empty());
    assert!(
        (body_volume_cm3(&host) - base_vol2).abs() < 1e-2,
        "refused pocket must leave base cylinder unchanged"
    );

    // Valid Flipped Pocket (15 mm = 1.5 cm inward).
    call_ok(
        &host,
        METHOD_FEATURES_ADD,
        json!({"kind": "extrude", "args": {"name": "WrappedPocket1", "sketchIndex": sk_pkt_idx, "distance": "15 mm", "direction": "flipped", "operation": "cut"}}),
    );
    let pocket_vol = body_volume_cm3(&host);
    let expected_pocket_delta = -12.0 * (10.0_f64.powi(2) - 8.5_f64.powi(2)) / 20.0;
    assert!(
        ((pocket_vol - base_vol2) - expected_pocket_delta).abs() < 0.05,
        "pocket delta {} vs {}",
        pocket_vol - base_vol2,
        expected_pocket_delta
    );

    // Undo, Redo, Save & Reopen Pocket.
    call_ok(&host, METHOD_TRANSACTION_UNDO, json!({}));
    assert!((body_volume_cm3(&host) - base_vol2).abs() < 1e-2);
    call_ok(&host, METHOD_TRANSACTION_REDO, json!({}));
    assert!((body_volume_cm3(&host) - pocket_vol).abs() < 1e-2);
    let pocket_path = "/mem/wrapped-pocket.opd";
    call_ok(
        &host,
        METHOD_DOCUMENTS_SAVE_AS,
        json!({"newFullDocumentName": pocket_path}),
    );
    call_ok(
        &host,
        METHOD_DOCUMENTS_OPEN,
        json!({"fullDocumentName": pocket_path}),
    );
    assert!((body_volume_cm3(&host) - pocket_vol).abs() < 1e-2);
}

#[test]
fn wrapped_cylinder_preview_and_commit_meet_native_latency_budgets() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = TestGuids::default();
    let sk = {
        let host = WorkspaceHost::new(&mut ws, &mut guids, "0.1.0");
        let (cyl_face, _, _) = create_cylinder_part(&host);
        let sk = call_ok(
            &host,
            METHOD_SKETCH_CREATE,
            json!({"plane": format!("wrapped:{cyl_face}@0.0")}),
        )["sketchIndex"]
            .as_i64()
            .unwrap();
        draw_rect_mm(&host, sk, -15.0, 15.0, 50.0, 90.0);
        sk
    };
    let doc_id = ws.active_document_id().unwrap();
    let pre = ws.evaluate_part(doc_id).unwrap();
    let t_prev = Instant::now();
    let preview_faces = {
        let doc = ws.document(doc_id).unwrap().as_part().unwrap().document();
        pre.preview_wrapped_cylinder_extrusion(
            doc,
            doc.sketches().at_wire_index(sk).unwrap().id(),
            0,
            1.5,
            false,
        )
        .unwrap()
    };
    let preview_ms = t_prev.elapsed().as_secs_f64() * 1000.0;
    assert!(preview_faces > 0, "expected non-empty wrapped preview mesh");
    assert!(
        preview_ms < 100.0,
        "wrapped cylinder preview {preview_ms:.2} ms exceeds 100 ms budget"
    );

    // Measure 5 exact Boss commit cycles and enforce the strict 1000 ms p95 budget (#4187, #4189).
    let mut commit_ms = Vec::new();
    for step in 0..5 {
        let t0 = Instant::now();
        {
            let host = WorkspaceHost::new(&mut ws, &mut guids, "0.1.0");
            call_ok(
                &host,
                METHOD_FEATURES_ADD,
                json!({"kind": "extrude", "args": {"name": format!("BossBench{step}"), "sketchIndex": sk, "distance": format!("{} mm", 15 + step), "direction": "positive"}}),
            );
        }
        commit_ms.push(t0.elapsed().as_secs_f64() * 1000.0);
        {
            let host = WorkspaceHost::new(&mut ws, &mut guids, "0.1.0");
            call_ok(&host, METHOD_TRANSACTION_UNDO, json!({}));
        }
        // Re-sync cached prefix generation after undo so each iteration evaluates a fresh Boss commit.
        let _ = ws.evaluate_part(doc_id).unwrap();
    }
    commit_ms.sort_by(f64::total_cmp);
    let p95_commit_ms = commit_ms[commit_ms.len() - 1];
    assert!(
        p95_commit_ms < 1000.0,
        "wrapped cylinder exact commit p95 {p95_commit_ms:.2} ms exceeds 1000 ms budget (samples: {commit_ms:?})"
    );
}
