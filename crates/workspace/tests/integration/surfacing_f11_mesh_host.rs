// SPDX-License-Identifier: GPL-2.0-only
//! Headless `WorkspaceHost` integration tests for `#4258` (F11: Hybrid Mesh Processing,
//! Scan Repair & Mesh-to-NURBS).

use oblikovati_api::{client::Caller, wire::*};
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};

#[derive(Default)]
struct MeshGuids(u64);

impl GuidSource for MeshGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("44440000-0000-4000-8000-{:012x}", self.0)
            .parse()
            .unwrap())
    }
}

fn call(host: &dyn Caller, method: &str, payload: Value) -> Value {
    let raw = serde_json::to_vec(&payload).expect("encode");
    let reply = host
        .call(method, &raw)
        .unwrap_or_else(|e| panic!("{method} failed: {e}"));
    serde_json::from_slice(&reply).expect("decode")
}

fn call_err(host: &dyn Caller, method: &str, payload: Value) -> String {
    let raw = serde_json::to_vec(&payload).expect("encode");
    host.call(method, &raw)
        .expect_err("expected error")
        .to_string()
}

fn grid_mesh_json() -> Value {
    let mut vertices = Vec::new();
    for iy in 0..4 {
        for ix in 0..4 {
            let x = ix as f64;
            let y = iy as f64;
            let z = if (ix == 1 || ix == 2) && (iy == 1 || iy == 2) {
                0.35
            } else {
                0.0
            };
            vertices.push([x, y, z]);
        }
    }
    let mut triangles = Vec::new();
    for iy in 0..3 {
        for ix in 0..3 {
            let a = iy * 4 + ix;
            triangles.push([a, a + 1, a + 5]);
            triangles.push([a, a + 5, a + 4]);
        }
    }
    json!({ "vertices": vertices, "triangles": triangles })
}

#[test]
fn surfacing_f11_mesh_smooth_reduce_hole_fill_offset_fit_nurbs_and_roundtrip() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = MeshGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "F11Mesh" }),
    );
    let mesh = grid_mesh_json();

    let smooth = call(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "meshSmooth",
            "args": { "name": "SmoothScan", "mesh": mesh, "iterations": 3, "factor": 0.45 }
        }),
    );
    assert_eq!(smooth["name"], "SmoothScan");
    assert!(smooth["health"].as_str().unwrap_or_default().is_empty());

    let reduce = call(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "meshReduce",
            "args": { "name": "ReducedScan", "mesh": mesh, "iterations": 12 }
        }),
    );
    assert!(reduce["health"].as_str().unwrap_or_default().is_empty());

    let hole_fill = call(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "meshHoleFill",
            "args": { "name": "FilledScan", "mesh": mesh, "iterations": 16, "factor": 1.0 }
        }),
    );
    assert!(hole_fill["health"].as_str().unwrap_or_default().is_empty());

    let offset = call(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "meshOffset",
            "args": { "name": "OffsetScan", "mesh": mesh, "factor": 0.25 }
        }),
    );
    assert!(offset["health"].as_str().unwrap_or_default().is_empty());

    let fit = call(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "meshSurface",
            "args": {
                "name": "FittedPatch",
                "mode": "fitNurbsFromMesh",
                "mesh": mesh,
                "iterations": 3,
                "factor": 3.0
            }
        }),
    );
    assert_eq!(fit["name"], "FittedPatch");
    assert!(fit["health"].as_str().unwrap_or_default().is_empty());
    assert_eq!(
        call(&host, METHOD_BODY_LIST, json!({}))["bodies"]
            .as_array()
            .unwrap()
            .len(),
        5
    );

    // Undo/redo & .opd persistence round-trip.
    call(&host, METHOD_TRANSACTION_UNDO, json!({}));
    assert_eq!(
        call(&host, METHOD_BODY_LIST, json!({}))["bodies"]
            .as_array()
            .unwrap()
            .len(),
        4
    );
    call(&host, METHOD_TRANSACTION_REDO, json!({}));
    assert_eq!(
        call(&host, METHOD_BODY_LIST, json!({}))["bodies"]
            .as_array()
            .unwrap()
            .len(),
        5
    );
    let path = "f11-mesh.opd";
    call(
        &host,
        METHOD_DOCUMENTS_SAVE_AS,
        json!({ "newFullDocumentName": path }),
    );
    call(
        &host,
        METHOD_DOCUMENTS_OPEN,
        json!({ "fullDocumentName": path }),
    );
    assert_eq!(
        call(&host, METHOD_BODY_LIST, json!({}))["bodies"]
            .as_array()
            .unwrap()
            .len(),
        5
    );
}

#[test]
fn surfacing_f11_declines_bad_smooth_factor_and_excessive_iterations() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = MeshGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "F11Errors" }),
    );
    let mesh = grid_mesh_json();

    let bad_factor = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "meshSmooth",
            "args": { "mesh": mesh, "iterations": 2, "factor": 1.5 }
        }),
    );
    assert!(bad_factor.contains("smoothing weight"), "{bad_factor}");

    let bad_iters = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "meshSmooth",
            "args": { "mesh": mesh, "iterations": 999, "factor": 0.4 }
        }),
    );
    assert!(bad_iters.contains("0..=200"), "{bad_iters}");
}
