// SPDX-License-Identifier: GPL-2.0-only
//! Headless `WorkspaceHost` integration tests for F05 Class-A fillets, freeform blends,
//! and automotive flanges (#4252).

use oblikovati_api::{client::Caller, wire::*};
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};

#[derive(Default)]
struct FilletGuids(u64);

impl GuidSource for FilletGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("dddd0000-0000-4000-8000-{:012x}", self.0)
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

fn patch_xy() -> Value {
    json!({
        "uDegree": 1,
        "vDegree": 1,
        "uKnots": [0.0, 0.0, 1.0, 1.0],
        "vKnots": [0.0, 0.0, 1.0, 1.0],
        "cvGrid": [
            [[0.0, 0.0, 0.0], [0.0, 8.0, 0.0]],
            [[6.0, 0.0, 0.0], [6.0, 8.0, 0.0]]
        ]
    })
}

fn patch_xz() -> Value {
    json!({
        "uDegree": 1,
        "vDegree": 1,
        "uKnots": [0.0, 0.0, 1.0, 1.0],
        "vKnots": [0.0, 0.0, 1.0, 1.0],
        "cvGrid": [
            [[0.0, 0.0, 0.0], [0.0, 8.0, 0.0]],
            [[0.0, 0.0, 6.0], [0.0, 8.0, 6.0]]
        ]
    })
}

fn patch_offset_x() -> Value {
    json!({
        "uDegree": 1,
        "vDegree": 1,
        "uKnots": [0.0, 0.0, 1.0, 1.0],
        "vKnots": [0.0, 0.0, 1.0, 1.0],
        "cvGrid": [
            [[9.0, 0.0, 1.0], [9.0, 8.0, 1.0]],
            [[14.0, 0.0, 1.0], [14.0, 8.0, 1.0]]
        ]
    })
}

#[test]
fn surfacing_f05_fillet_blend_flange_undo_and_opd_roundtrip() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = FilletGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "SurfacingF05Fillets" }),
    );

    let fillet = call(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "surfaceFillet",
            "args": {
                "name": "G2CornerFillet",
                "surfaceA": patch_xy(),
                "surfaceB": patch_xz(),
                "mode": "g2Curvature",
                "radius": 1.2,
                "continuity": "g2Curvature",
                "formFactor": 1.0,
                "flipNormalB": true
            }
        }),
    );
    assert_eq!(fillet["name"], "G2CornerFillet");

    let blend = call(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "freeformBlend",
            "args": {
                "name": "HoodFenderBlend",
                "surfaceA": patch_xy(),
                "edgeA": "uMax",
                "surfaceB": patch_offset_x(),
                "edgeB": "uMin",
                "continuity": "g2Curvature"
            }
        }),
    );
    assert_eq!(blend["name"], "HoodFenderBlend");

    let flange = call(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "flange",
            "args": {
                "name": "WheelArchFlange",
                "baseSurface": patch_xy(),
                "edge": "uMax",
                "draftAngleDeg": 8.0,
                "length": 1.5
            }
        }),
    );
    let flange_id = flange["id"].as_u64().expect("flange id");
    assert_eq!(
        call(&host, METHOD_FEATURES_GET, json!({ "id": flange_id }))["feature"]["name"],
        "WheelArchFlange"
    );

    call(&host, METHOD_TRANSACTION_UNDO, json!({}));
    assert!(!call_err(&host, METHOD_FEATURES_GET, json!({ "id": flange_id })).is_empty());
    call(&host, METHOD_TRANSACTION_REDO, json!({}));

    call(
        &host,
        METHOD_DOCUMENTS_SAVE_AS,
        json!({ "newFullDocumentName": "f05-fillets.opd" }),
    );
    call(
        &host,
        METHOD_DOCUMENTS_OPEN,
        json!({ "fullDocumentName": "f05-fillets.opd" }),
    );
    assert_eq!(
        call(&host, METHOD_FEATURES_GET, json!({ "id": flange_id }))["feature"]["name"],
        "WheelArchFlange"
    );
}

#[test]
fn surfacing_f05_declines_non_positive_fillet_radius() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = FilletGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "BadF05" }),
    );
    let err = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "surfaceFillet",
            "args": { "surfaceA": patch_xy(), "surfaceB": patch_xz(), "radius": 0.0 }
        }),
    );
    assert!(err.contains("radius"), "unexpected: {err}");
}
