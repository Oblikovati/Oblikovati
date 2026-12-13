// SPDX-License-Identifier: GPL-2.0-only
//! Headless `WorkspaceHost` integration tests for canonical F04 primary surface generation:
//! `boundaryPatch`, `ruledSurface`, `networkSurface`, `fillSurface`, `fitSurface`,
//! `bridgeSurface`, and `surfaceOffset` (#4251).

use oblikovati_api::{
    client::Caller,
    wire::{
        featureargs::{
            self, BoundaryPatch, BridgeSurface, FillSurface, FitSurface, NetworkSurface,
            RuledSurface, SurfaceOffset,
        },
        *,
    },
};
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde::Serialize;
use serde_json::{Value, json};

#[derive(Default)]
struct PrimaryGuids(u64);

impl GuidSource for PrimaryGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("cccc0000-0000-4000-8000-{:012x}", self.0)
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

fn add_dto<T: featureargs::Arg + Serialize>(host: &dyn Caller, dto: &T) -> Value {
    call(
        host,
        METHOD_FEATURES_ADD,
        json!({ "kind": dto.kind(), "args": dto }),
    )
}

fn network_patch(x0: f64, z0: f64) -> NetworkSurface {
    let row = |y: f64| {
        Some(vec![
            Some(vec![x0, y, z0]),
            Some(vec![x0 + 2.0, y, z0]),
            Some(vec![x0 + 4.0, y, z0]),
            Some(vec![x0 + 6.0, y, z0]),
        ])
    };
    NetworkSurface {
        u_curves: Some(vec![row(0.0), row(1.5), row(3.0), row(4.0)]),
        v_curves: None,
    }
}

fn create_rect_sketch(host: &dyn Caller) -> i64 {
    let sk = call(host, METHOD_SKETCH_CREATE, json!({ "plane": "xy" }))["sketchIndex"]
        .as_i64()
        .unwrap();
    for [a, b] in [
        [[0.0, 0.0], [40.0, 0.0]],
        [[40.0, 0.0], [40.0, 30.0]],
        [[40.0, 30.0], [0.0, 30.0]],
        [[0.0, 30.0], [0.0, 0.0]],
    ] {
        call(
            host,
            METHOD_SKETCH_ADD_ENTITY,
            json!({ "sketchIndex": sk, "kind": "line", "points": [a, b] }),
        );
    }
    sk
}

#[test]
fn surfacing_f04_primary_surfaces_all_canonical_kinds_undo_and_opd_roundtrip() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = PrimaryGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "SurfacingF04Primary" }),
    );
    let sk = create_rect_sketch(&host);

    let bp = add_dto(
        &host,
        &BoundaryPatch {
            sketch_index: sk,
            profile_index: 0,
            condition: "free".into(),
            tangent_weight: 1.0,
            ..Default::default()
        },
    );
    assert!(bp["health"].as_str().unwrap_or_default().is_empty());

    let ruled = add_dto(
        &host,
        &RuledSurface {
            sketch_index: sk,
            profile_index: 0,
            distance: "2.0 cm".into(),
            direction: Some(vec![0.0, 0.0, 1.0]),
            ..Default::default()
        },
    );
    assert!(ruled["health"].as_str().unwrap_or_default().is_empty());

    let net_a = add_dto(&host, &network_patch(0.0, 0.0));
    assert!(net_a["health"].as_str().unwrap_or_default().is_empty());
    let net_b = add_dto(&host, &network_patch(9.0, 1.0));
    assert!(net_b["health"].as_str().unwrap_or_default().is_empty());

    let bridge = add_dto(
        &host,
        &BridgeSurface {
            continuity_a: "g2".into(),
            continuity_b: "g2".into(),
        },
    );
    assert!(bridge["health"].as_str().unwrap_or_default().is_empty());

    let fill = add_dto(
        &host,
        &FillSurface {
            continuity: "g1".into(),
            sides: 4,
        },
    );
    assert!(fill["health"].as_str().unwrap_or_default().is_empty());

    let fit = add_dto(
        &host,
        &FitSurface {
            cloud: "hood_scan".into(),
            degree: 3,
            nu: 4,
            nv: 4,
        },
    );
    assert!(fit["health"].as_str().unwrap_or_default().is_empty());

    let offset = add_dto(
        &host,
        &SurfaceOffset {
            distance: "1.25 cm".into(),
        },
    );
    let offset_id = offset["id"].as_u64().expect("offset id");
    assert_eq!(
        call(&host, METHOD_FEATURES_GET, json!({ "id": offset_id }))["feature"]["id"],
        offset_id
    );

    call(&host, METHOD_TRANSACTION_UNDO, json!({}));
    assert!(!call_err(&host, METHOD_FEATURES_GET, json!({ "id": offset_id })).is_empty());
    call(&host, METHOD_TRANSACTION_REDO, json!({}));

    call(
        &host,
        METHOD_DOCUMENTS_SAVE_AS,
        json!({ "newFullDocumentName": "f04-primary.opd" }),
    );
    call(
        &host,
        METHOD_DOCUMENTS_OPEN,
        json!({ "fullDocumentName": "f04-primary.opd" }),
    );
    assert_eq!(
        call(&host, METHOD_FEATURES_GET, json!({ "id": offset_id }))["feature"]["id"],
        offset_id
    );
}

#[test]
fn surfacing_f04_declines_invalid_fill_sides_and_uncontracted_kind() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = PrimaryGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "BadF04" }),
    );
    let err_sides = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": featureargs::KIND_FILL_SURFACE,
            "args": FillSurface { continuity: "g1".into(), sides: 2 }
        }),
    );
    assert!(err_sides.contains("3..=8"), "unexpected: {err_sides}");

    let err_legacy = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({ "kind": "surfacePrimitive", "args": {} }),
    );
    assert!(
        err_legacy.contains("surfacePrimitive"),
        "unexpected: {err_legacy}"
    );
}
