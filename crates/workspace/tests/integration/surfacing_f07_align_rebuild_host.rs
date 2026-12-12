// SPDX-License-Identifier: GPL-2.0-only
//! Headless `WorkspaceHost` integration tests for F07 surface continuity alignment,
//! rebuild, fairing, and 3D curve editing (#4254, #4261).

use oblikovati_api::{client::Caller, wire::*};
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};

#[derive(Default)]
struct AlignGuids(u64);

impl GuidSource for AlignGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("ffff0000-0000-4000-8000-{:012x}", self.0)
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

fn cubic_patch(x0: f64, z_bump: f64) -> Value {
    let mut rows = Vec::new();
    for ui in 0..4 {
        let mut row = Vec::new();
        for vi in 0..4 {
            let x = x0 + (ui as f64) * 2.0;
            let y = (vi as f64) * 2.0;
            let z = if ui == 1 || ui == 2 { z_bump } else { 0.0 };
            row.push(json!([x, y, z]));
        }
        rows.push(Value::Array(row));
    }
    json!({
        "uDegree": 3,
        "vDegree": 3,
        "uKnots": [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        "vKnots": [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        "cvGrid": rows
    })
}

fn sample_cubic_curve() -> Value {
    json!({
        "degree": 3,
        "knots": [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        "controlPoints": [
            [0.0, 0.0, 0.0],
            [2.0, 1.2, 0.4],
            [4.0, 0.8, 0.9],
            [6.0, 0.0, 0.1]
        ],
        "weights": [1.0, 1.0, 1.0, 1.0]
    })
}

#[test]
fn surfacing_f07_align_rebuild_fair_and_curve_edits_roundtrip() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = AlignGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "SurfacingF07AlignRebuild" }),
    );

    let align = call(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "alignSurface",
            "args": {
                "name": "G2MasterSlaveAlign",
                "masterSurface": cubic_patch(0.0, 0.2),
                "masterEdge": "uMax",
                "slaveSurface": cubic_patch(6.0, 0.6),
                "slaveEdge": "uMin",
                "continuity": "g2Curvature"
            }
        }),
    );
    assert_eq!(align["name"], "G2MasterSlaveAlign");

    let rebuild = call(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "rebuildSurface",
            "args": {
                "name": "RebuildCubic4x4",
                "baseSurface": cubic_patch(0.0, 0.3),
                "degreeU": 3,
                "degreeV": 3,
                "spansU": 2,
                "spansV": 2
            }
        }),
    );
    assert_eq!(rebuild["name"], "RebuildCubic4x4");

    let fair = call(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "fairSurface",
            "args": {
                "name": "FairClassAPatch",
                "baseSurface": cubic_patch(0.0, 0.5),
                "smoothingFactor": "0.4",
                "iterations": 8,
                "lockBoundary": true
            }
        }),
    );
    assert_eq!(fair["name"], "FairClassAPatch");

    for (kind, name, args) in [
        (
            "reverseCurve",
            "ReversedCrv",
            json!({ "name": "ReversedCrv", "curve": sample_cubic_curve() }),
        ),
        (
            "rebuildCurve",
            "RebuiltCrv",
            json!({ "name": "RebuiltCrv", "curve": sample_cubic_curve(), "degree": 3, "spans": 3 }),
        ),
        (
            "fairCurve",
            "FairedCrv",
            json!({ "name": "FairedCrv", "curve": sample_cubic_curve(), "smoothingFactor": 0.4, "iterations": 6, "lockEndTangents": true }),
        ),
        (
            "planarizeCurve",
            "PlanarizedCrv",
            json!({ "name": "PlanarizedCrv", "curve": sample_cubic_curve(), "planeOrigin": [0.0, 0.0, 0.0], "planeNormal": [0.0, 0.0, 1.0] }),
        ),
    ] {
        let added = call(
            &host,
            METHOD_FEATURES_ADD,
            json!({ "kind": kind, "args": args }),
        );
        assert_eq!(added["name"], name);
    }

    let fair_id = fair["id"].as_u64().expect("fair id");
    call(&host, METHOD_TRANSACTION_UNDO, json!({}));
    call(&host, METHOD_TRANSACTION_REDO, json!({}));

    call(
        &host,
        METHOD_DOCUMENTS_SAVE_AS,
        json!({ "newFullDocumentName": "f07-align-rebuild.opd" }),
    );
    call(
        &host,
        METHOD_DOCUMENTS_OPEN,
        json!({ "fullDocumentName": "f07-align-rebuild.opd" }),
    );
    assert_eq!(
        call(&host, METHOD_FEATURES_GET, json!({ "id": fair_id }))["feature"]["name"],
        "FairClassAPatch"
    );
}

#[test]
fn surfacing_f07_declines_invalid_rebuild_and_fair_params() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = AlignGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "BadF07" }),
    );
    let err_spans = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "rebuildSurface",
            "args": { "baseSurface": cubic_patch(0.0, 0.2), "degreeU": 3, "degreeV": 3, "spansU": 0, "spansV": 2 }
        }),
    );
    assert!(err_spans.contains("spansU"), "unexpected: {err_spans}");

    let err_fair = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "fairSurface",
            "args": { "baseSurface": cubic_patch(0.0, 0.2), "smoothingFactor": "1.5" }
        }),
    );
    assert!(
        err_fair.contains("smoothingFactor"),
        "unexpected: {err_fair}"
    );
}
