// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Tier-3 BDD tests for wrapped cylindrical sketch Boss (#4187), Flipped Pocket (#4189),
//! and multi-sample p95 interactive drag, native OS pointer-ingress to Vulkan swapchain present,
//! and exact commit latency budgets (#4187) against a live native `oblikovati` window over
//! `--automation-listen`.
#![allow(unused_crate_dependencies)]
#![cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]

use oblikovati_api::{
    json::JsonValue,
    wire::{
        AddConstraintArgs, AddFeatureArgs, AddSketchEntityArgs, BodyFaceGeometryArgs,
        BodyPhysicalPropertiesArgs, CaptureWindowArgs, CreateDocumentArgs, CreateSketchArgs,
        OpenDocumentArgs, SaveDocumentAsArgs, SketchArgs, TransformSketchArgs,
    },
};
use oblikovati_bdd::{AppProcess, LaunchMode};
use serde_json::json;
use std::{path::Path, time::Instant};
use tempfile::TempDir;

const DRAG_60HZ_BUDGET_MS: f64 = 16.7;
const DRAG_120HZ_BUDGET_MS: f64 = 8.3;
#[cfg(target_os = "linux")]
const NATIVE_DRAG_PRESENT_RELEASE_BUDGET_MS: f64 = 250.0;
const COMMIT_RELEASE_BUDGET_MS: f64 = 1000.0;

fn percentile_p95(samples: &[f64]) -> f64 {
    assert!(!samples.is_empty(), "p95 requires at least one sample");
    let mut sorted = samples.to_vec();
    sorted.sort_by(f64::total_cmp);
    let idx = ((sorted.len() as f64) * 0.95).ceil() as usize;
    sorted[idx.saturating_sub(1).min(sorted.len() - 1)]
}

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

fn draw_developed_rect_mm(proc: &AppProcess, sk: i64, s0: f64, s1: f64, z0: f64, z1: f64) -> u64 {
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
    pts[0][0]
}

fn measure_wrapped_drag_p95_ms(proc: &AppProcess, sk: i64, drag_point_id: u64) -> f64 {
    let client = proc.client();
    let entities = client
        .sketch()
        .entities(&SketchArgs { sketch_index: sk })
        .expect("sketch.entities")
        .entities
        .unwrap_or_default();
    assert_eq!(
        entities.len(),
        4,
        "wrapped sketch must contain 4 rectangle lines"
    );

    // Warm up one preview call before measuring 20 interactive drag/update steps.
    let _ = client
        .sketch()
        .transform(&TransformSketchArgs {
            sketch_index: sk,
            op: "dragPreview".into(),
            entities: Some(vec![drag_point_id]),
            vector: Some(vec![0.5, 0.5]),
            ..Default::default()
        })
        .expect("warmup wrapped dragPreview");

    let mut samples_ms = Vec::with_capacity(20);
    for step in 1..=20 {
        let delta = (step as f64) * 0.25;
        let started = Instant::now();
        client
            .sketch()
            .transform(&TransformSketchArgs {
                sketch_index: sk,
                op: "dragPreview".into(),
                entities: Some(vec![drag_point_id]),
                vector: Some(vec![delta, delta * 0.5]),
                ..Default::default()
            })
            .expect("wrapped dragPreview sample");
        samples_ms.push(started.elapsed().as_secs_f64() * 1000.0);
    }
    let p95 = percentile_p95(&samples_ms);
    let budget_ms = if cfg!(debug_assertions) {
        DRAG_60HZ_BUDGET_MS * 15.0
    } else {
        DRAG_60HZ_BUDGET_MS
    };
    eprintln!(
        "wrapped_cylinder_bdd: drag/update p95 = {p95:.2} ms (n=20, 60Hz={DRAG_60HZ_BUDGET_MS} ms, 120Hz={DRAG_120HZ_BUDGET_MS} ms, active_budget={budget_ms:.1} ms)"
    );
    assert!(
        p95 < budget_ms,
        "wrapped drag/update p95 {p95:.2} ms exceeds {budget_ms:.1} ms budget (samples={samples_ms:?})"
    );
    p95
}

#[cfg(target_os = "linux")]
fn measure_native_os_drag_to_present_p95_ms(proc: &AppProcess, out_dir: &Path) -> f64 {
    use oblikovati_bdd::{InputProvenanceLedger, NativeOsInput};
    let win = proc.wait_for_os_window(150).expect("mapped X11 window");
    let center = win.center();
    let mut ledger = InputProvenanceLedger::new(true);
    let client = proc.client();
    let mut samples_ms = Vec::with_capacity(5);
    for idx in 0..5 {
        let dx = ((idx as i16) + 1) * 12;
        let dy = ((idx as i16) % 2) * 8 - 4;
        let from = [center[0] - dx, center[1] - dy];
        let to = [center[0] + dx, center[1] + dy];
        let shot_path = out_dir.join(format!("wrapped-drag-present-{idx}.png"));
        let started = Instant::now();
        NativeOsInput::x11_drag(&mut ledger, from, to, 2).expect("native X11 viewport drag");
        let shot = client
            .view()
            .capture_window(&CaptureWindowArgs {
                path: shot_path.to_string_lossy().into_owned(),
            })
            .expect("live Vulkan swapchain capture_window after native drag");
        samples_ms.push(started.elapsed().as_secs_f64() * 1000.0);
        assert!(shot.width >= 640 && shot.height >= 400);
        let bytes = std::fs::read(&shot_path).expect("read presented PNG");
        assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
    }
    ledger
        .verify_acceptance()
        .expect("native OS drag acceptance provenance");
    let p95 = percentile_p95(&samples_ms);
    let budget_ms = if cfg!(debug_assertions) {
        NATIVE_DRAG_PRESENT_RELEASE_BUDGET_MS * 10.0
    } else {
        NATIVE_DRAG_PRESENT_RELEASE_BUDGET_MS
    };
    eprintln!(
        "wrapped_cylinder_bdd: native OS x11_drag -> Vulkan swapchain present p95 = {p95:.2} ms (n=5, release_budget={NATIVE_DRAG_PRESENT_RELEASE_BUDGET_MS:.0} ms, active_budget={budget_ms:.0} ms)"
    );
    assert!(
        p95 < budget_ms,
        "native OS drag-to-present p95 {p95:.2} ms exceeds {budget_ms:.0} ms budget (samples={samples_ms:?})"
    );
    p95
}

#[cfg(not(target_os = "linux"))]
fn measure_native_os_drag_to_present_p95_ms(_proc: &AppProcess, _out_dir: &Path) -> f64 {
    0.0
}

fn commit_wrapped_extrude_timed(
    proc: &AppProcess,
    sk: i64,
    distance: &str,
    direction: &str,
) -> f64 {
    let started = Instant::now();
    proc.client()
        .features()
        .add(&AddFeatureArgs {
            kind: "extrude".into(),
            args: JsonValue(Some(json!({
                "sketchIndex": sk,
                "distance": distance,
                "direction": direction
            }))),
        })
        .expect("features.add(wrapped extrude)");
    started.elapsed().as_secs_f64() * 1000.0
}

#[test]
fn wrapped_cylinder_boss_and_flipped_pocket_end_to_end_live_window() {
    let tmp = TempDir::new().expect("tempdir");
    let proc = AppProcess::spawn_with_env(
        LaunchMode::from_env(),
        &[],
        &[
            ("OBLIKOVATI_DISABLE_AUTO_UPDATE", "1"),
            ("WAYLAND_DISPLAY", ""),
            ("WINIT_UNIX_BACKEND", "x11"),
        ],
    )
    .expect("spawn live oblikovati");
    let client = proc.client();

    // #4187: Wrapped cylindrical Boss with p95 drag, real OS drag-to-present, and commit budgets.
    let (doc_id, cyl_face, base_vol) = create_base_cylinder(&proc, "WrappedBossPart");
    let sk_boss = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: format!("wrapped:{cyl_face}@0.25"),
            ..Default::default()
        })
        .expect("sketch.create(wrapped)");
    assert_eq!(sk_boss.plane, "wrapped-cylinder");
    let drag_pt = draw_developed_rect_mm(&proc, sk_boss.sketch_index, -15.0, 15.0, 50.0, 90.0);

    let _drag_p95 = measure_wrapped_drag_p95_ms(&proc, sk_boss.sketch_index, drag_pt);
    let _native_present_p95 = measure_native_os_drag_to_present_p95_ms(&proc, tmp.path());

    let mut commit_samples_ms = Vec::with_capacity(4);
    for sample in 0..3 {
        commit_samples_ms.push(commit_wrapped_extrude_timed(
            &proc,
            sk_boss.sketch_index,
            "20 mm",
            "positive",
        ));
        if sample < 2 {
            client.transactions().undo().expect("undo commit sample");
            assert!((volume_cm3(&proc) - base_vol).abs() < 1e-2);
        }
    }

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
    let _ = draw_developed_rect_mm(&proc, sk_pkt.sketch_index, -15.0, 15.0, 60.0, 100.0);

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

    commit_samples_ms.push(commit_wrapped_extrude_timed(
        &proc,
        sk_pkt.sketch_index,
        "15 mm",
        "negative",
    ));

    let commit_p95_ms = percentile_p95(&commit_samples_ms);
    let commit_budget_ms = if cfg!(debug_assertions) {
        COMMIT_RELEASE_BUDGET_MS * 10.0
    } else {
        COMMIT_RELEASE_BUDGET_MS
    };
    eprintln!(
        "wrapped_cylinder_bdd: exact commit p95 = {commit_p95_ms:.1} ms (n={}, release_budget={COMMIT_RELEASE_BUDGET_MS:.0} ms, active_budget={commit_budget_ms:.0} ms)",
        commit_samples_ms.len()
    );
    assert!(
        commit_p95_ms < commit_budget_ms,
        "wrapped commit p95 {commit_p95_ms:.1} ms exceeds {commit_budget_ms:.0} ms budget (samples={commit_samples_ms:?})"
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
