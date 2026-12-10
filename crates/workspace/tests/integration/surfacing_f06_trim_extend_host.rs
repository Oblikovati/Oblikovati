// SPDX-License-Identifier: GPL-2.0-only
//! Headless `WorkspaceHost` integration tests for F06 surface trimming, untrimming,
//! extending, and shell stitch round-trips (#4253).

use oblikovati_api::{client::Caller, wire::*};
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};

#[derive(Default)]
struct TrimGuids(u64);

impl GuidSource for TrimGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("eeee0000-0000-4000-8000-{:012x}", self.0)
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

fn planar_patch() -> Value {
    json!({
        "uDegree": 1,
        "vDegree": 1,
        "uKnots": [0.0, 0.0, 1.0, 1.0],
        "vKnots": [0.0, 0.0, 1.0, 1.0],
        "cvGrid": [
            [[0.0, 0.0, 0.0], [0.0, 6.0, 0.0]],
            [[8.0, 0.0, 0.0], [8.0, 6.0, 0.0]]
        ]
    })
}

#[test]
fn surfacing_f06_trim_extend_undo_and_opd_roundtrip() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = TrimGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "SurfacingF06TrimExtend" }),
    );

    let trim_in = call(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "trimSurface",
            "args": {
                "name": "UvTrimKeepInside",
                "baseSurface": planar_patch(),
                "tool": {
                    "kind": "uvLoop",
                    "params": {
                        "uvLoop": [
                            [0.2, 0.2],
                            [0.8, 0.2],
                            [0.8, 0.8],
                            [0.2, 0.8],
                            [0.2, 0.2]
                        ]
                    }
                },
                "keep": "keepInside"
            }
        }),
    );
    assert_eq!(trim_in["name"], "UvTrimKeepInside");

    let trim_plane = call(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "trimSurface",
            "args": {
                "name": "PlaneTrim1",
                "baseSurface": planar_patch(),
                "tool": {
                    "kind": "plane",
                    "params": {
                        "origin": [4.0, 0.0, 0.0],
                        "normal": [1.0, 0.0, 0.0]
                    }
                },
                "keep": "keepInside"
            }
        }),
    );
    assert_eq!(trim_plane["name"], "PlaneTrim1");

    let ext_lin = call(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "extendSurface",
            "args": {
                "name": "ExtendLinear",
                "baseSurface": planar_patch(),
                "edge": "uMax",
                "distance": 2.0,
                "mode": "linear"
            }
        }),
    );
    assert_eq!(ext_lin["name"], "ExtendLinear");

    let ext_extrap = call(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "extendSurface",
            "args": {
                "name": "ExtendExtrapolate",
                "baseSurface": planar_patch(),
                "edge": "vMax",
                "distance": 1.5,
                "mode": "extrapolate",
                "merge": true
            }
        }),
    );
    let ext_id = ext_extrap["id"].as_u64().expect("extend id");
    assert_eq!(
        call(&host, METHOD_FEATURES_GET, json!({ "id": ext_id }))["feature"]["name"],
        "ExtendExtrapolate"
    );

    call(&host, METHOD_TRANSACTION_UNDO, json!({}));
    assert!(!call_err(&host, METHOD_FEATURES_GET, json!({ "id": ext_id })).is_empty());
    call(&host, METHOD_TRANSACTION_REDO, json!({}));

    call(
        &host,
        METHOD_DOCUMENTS_SAVE_AS,
        json!({ "newFullDocumentName": "f06-trim-extend.opd" }),
    );
    call(
        &host,
        METHOD_DOCUMENTS_OPEN,
        json!({ "fullDocumentName": "f06-trim-extend.opd" }),
    );
    assert_eq!(
        call(&host, METHOD_FEATURES_GET, json!({ "id": ext_id }))["feature"]["name"],
        "ExtendExtrapolate"
    );
}

#[test]
fn surfacing_f06_declines_invalid_extend_distance() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = TrimGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "BadF06" }),
    );
    let err = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "extendSurface",
            "args": { "baseSurface": planar_patch(), "edge": "uMax", "distance": -1.0 }
        }),
    );
    assert!(err.contains("distance"), "unexpected: {err}");
}
