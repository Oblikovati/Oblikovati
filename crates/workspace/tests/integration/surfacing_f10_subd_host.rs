// SPDX-License-Identifier: GPL-2.0-only
//! Headless `WorkspaceHost` integration tests for `#4257` (F10: Subdivision (SubD) Modeling
//! & SubD-to-NURBS Conversion).

use oblikovati_api::{client::Caller, wire::*};
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};

#[derive(Default)]
struct SubdGuids(u64);

impl GuidSource for SubdGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("33330000-0000-4000-8000-{:012x}", self.0)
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

fn unit_cube_cage() -> (Value, Value) {
    let vertices = json!([
        [-1.0, -1.0, -1.0],
        [1.0, -1.0, -1.0],
        [1.0, 1.0, -1.0],
        [-1.0, 1.0, -1.0],
        [-1.0, -1.0, 1.0],
        [1.0, -1.0, 1.0],
        [1.0, 1.0, 1.0],
        [-1.0, 1.0, 1.0]
    ]);
    let faces = json!([
        [0, 3, 2, 1],
        [4, 5, 6, 7],
        [0, 1, 5, 4],
        [2, 3, 7, 6],
        [1, 2, 6, 5],
        [3, 0, 4, 7]
    ]);
    (vertices, faces)
}

#[test]
fn surfacing_f10_subd_surface_with_creases_undo_redo_and_opd_roundtrip() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SubdGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "F10SubD" }),
    );

    let (vertices, faces) = unit_cube_cage();
    let subd = call(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "subdSurface",
            "args": {
                "name": "CreasedSubD",
                "vertices": vertices,
                "faces": faces,
                "subdivLevels": 2,
                "edgeCreases": [{ "v0": 4, "v1": 5, "sharpness": 0.75 }]
            }
        }),
    );
    assert_eq!(subd["name"], "CreasedSubD");
    assert!(subd["health"].as_str().unwrap_or_default().is_empty());

    let bodies = call(&host, METHOD_BODY_LIST, json!({}));
    let list = bodies["bodies"].as_array().expect("bodies");
    assert_eq!(list.len(), 1);
    assert!(list[0]["faces"].as_i64().unwrap() >= 6, "{list:?}");

    // `surfaceFromSubdiv` inline conversion produces a second multi-patch NURBS body.
    let converted = call(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "surfaceFromSubdiv",
            "args": {
                "name": "SubdNurbs",
                "vertices": vertices,
                "faces": faces,
                "subdivLevels": 2
            }
        }),
    );
    assert_eq!(converted["name"], "SubdNurbs");
    assert!(converted["health"].as_str().unwrap_or_default().is_empty());
    assert_eq!(
        call(&host, METHOD_BODY_LIST, json!({}))["bodies"]
            .as_array()
            .unwrap()
            .len(),
        2
    );

    // Undo / redo stability.
    call(&host, METHOD_TRANSACTION_UNDO, json!({}));
    assert_eq!(
        call(&host, METHOD_BODY_LIST, json!({}))["bodies"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    call(&host, METHOD_TRANSACTION_REDO, json!({}));
    assert_eq!(
        call(&host, METHOD_BODY_LIST, json!({}))["bodies"]
            .as_array()
            .unwrap()
            .len(),
        2
    );

    // .opd save & reopen round-trip.
    let path = "f10-subd.opd";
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
        2
    );
}

#[test]
fn surfacing_f10_declines_excessive_subdiv_levels_and_missing_freeform() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SubdGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "F10Errors" }),
    );
    let (vertices, faces) = unit_cube_cage();

    let bad_levels = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "subdSurface",
            "args": { "vertices": vertices, "faces": faces, "subdivLevels": 9 }
        }),
    );
    assert!(bad_levels.contains("0..=4"), "{bad_levels}");

    let missing_ff = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "convertFreeformToNurbs",
            "args": { "freeformFeature": "NoSuchFreeform" }
        }),
    );
    assert!(missing_ff.contains("NoSuchFreeform"), "{missing_ff}");
}
