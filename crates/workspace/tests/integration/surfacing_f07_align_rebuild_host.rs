// SPDX-License-Identifier: GPL-2.0-only
//! Headless `WorkspaceHost` integration tests for canonical F07 surface continuity alignment
//! (`alignSurface`), rebuild (`rebuildSurface`), fairing (`fairSurface`), and `#4254` explicit
//! zero validation (#4254, #4261).

use oblikovati_api::{
    client::Caller,
    wire::{
        featureargs::{self, AlignSurface, FairSurface, NetworkSurface, RebuildSurface},
        *,
    },
};
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde::Serialize;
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

fn add_dto<T: featureargs::Arg + Serialize>(host: &dyn Caller, dto: &T) -> Value {
    call(
        host,
        METHOD_FEATURES_ADD,
        json!({ "kind": dto.kind(), "args": dto }),
    )
}

fn add_cubic_patch(host: &dyn Caller, x0: f64, z_bump: f64) -> (u64, String) {
    let row = |y: f64| {
        Some(vec![
            Some(vec![x0, y, 0.0]),
            Some(vec![x0 + 2.0, y, z_bump]),
            Some(vec![x0 + 4.0, y, z_bump]),
            Some(vec![x0 + 6.0, y, 0.0]),
        ])
    };
    let added = add_dto(
        host,
        &NetworkSurface {
            u_curves: Some(vec![row(0.0), row(2.0), row(4.0), row(6.0)]),
            v_curves: None,
            ..Default::default()
        },
    );
    let key = call(host, METHOD_BODY_LIST, json!({}))["bodies"]
        .as_array()
        .unwrap()
        .last()
        .unwrap()["key"]
        .as_str()
        .unwrap()
        .to_owned();
    (added["id"].as_u64().unwrap(), key)
}

#[test]
fn surfacing_f07_align_rebuild_fair_roundtrip() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = AlignGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "SurfacingF07AlignRebuild" }),
    );
    let (id_m, key_m) = add_cubic_patch(&host, 0.0, 0.2);
    let (id_s, key_s) = add_cubic_patch(&host, 6.0, 0.6);

    let align = add_dto(
        &host,
        &AlignSurface {
            master_feature_id: id_m,
            master_face_key: key_m,
            master_edge_key: "uMax".into(),
            slave_feature_id: id_s,
            slave_face_key: key_s,
            slave_edge_key: "uMin".into(),
            continuity: "g2".into(),
            modify_mode: "project".into(),
            tangent_scale: "1.0".into(),
            curvature_scale: "1.0".into(),
            ..Default::default()
        },
    );
    let align_id = align["id"].as_u64().unwrap();
    let align_key = call(&host, METHOD_BODY_LIST, json!({}))["bodies"]
        .as_array()
        .unwrap()
        .last()
        .unwrap()["key"]
        .as_str()
        .unwrap()
        .to_owned();

    let rebuild = add_dto(
        &host,
        &RebuildSurface {
            target_feature_id: align_id,
            target_face_key: align_key,
            degree_u: 3,
            degree_v: 3,
            spans_u: 2,
            spans_v: 2,
            ..Default::default()
        },
    );
    let rebuild_id = rebuild["id"].as_u64().unwrap();
    let rebuild_key = call(&host, METHOD_BODY_LIST, json!({}))["bodies"]
        .as_array()
        .unwrap()
        .last()
        .unwrap()["key"]
        .as_str()
        .unwrap()
        .to_owned();

    let fair = add_dto(
        &host,
        &FairSurface {
            target_feature_id: rebuild_id,
            target_face_key: rebuild_key,
            smoothing_factor: "0.4".into(),
            iterations: 8,
            lock_boundary: true,
            ..Default::default()
        },
    );
    let fair_id = fair["id"].as_u64().expect("fair id");
    assert!(fair["health"].as_str().unwrap_or_default().is_empty());

    call(&host, METHOD_TRANSACTION_UNDO, json!({}));
    assert!(!call_err(&host, METHOD_FEATURES_GET, json!({ "id": fair_id })).is_empty());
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
        call(&host, METHOD_FEATURES_GET, json!({ "id": fair_id }))["feature"]["id"],
        fair_id
    );
}

#[test]
fn surfacing_f07_declines_invalid_and_explicit_zero_rebuild_and_fair_params() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = AlignGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "BadF07" }),
    );
    let (fid, key) = add_cubic_patch(&host, 0.0, 0.2);

    let err_spans = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": featureargs::KIND_REBUILD_SURFACE,
            "args": {
                "targetFeatureId": fid,
                "targetFaceKey": key,
                "degreeU": 3,
                "degreeV": 3,
                "spansU": 0,
                "spansV": 2
            }
        }),
    );
    assert!(err_spans.contains("spansU"), "unexpected: {err_spans}");

    let err_deg_u = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": featureargs::KIND_REBUILD_SURFACE,
            "args": {
                "targetFeatureId": fid,
                "targetFaceKey": key,
                "degreeU": 0,
                "degreeV": 3,
                "spansU": 2,
                "spansV": 2
            }
        }),
    );
    assert!(err_deg_u.contains("got 0"), "unexpected: {err_deg_u}");

    let err_fair = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": featureargs::KIND_FAIR_SURFACE,
            "args": FairSurface {
                target_feature_id: fid,
                target_face_key: key.clone(),
                smoothing_factor: "1.5".into(),
                ..Default::default()
            }
        }),
    );
    assert!(
        err_fair.contains("smoothingFactor"),
        "unexpected: {err_fair}"
    );

    let err_iters = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": featureargs::KIND_FAIR_SURFACE,
            "args": {
                "targetFeatureId": fid,
                "targetFaceKey": key,
                "smoothingFactor": "0.4",
                "iterations": 0
            }
        }),
    );
    assert!(err_iters.contains("got 0"), "unexpected: {err_iters}");
}
