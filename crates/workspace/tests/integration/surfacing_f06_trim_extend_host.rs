// SPDX-License-Identifier: GPL-2.0-only
//! Headless `WorkspaceHost` integration tests for canonical F06 surface trimming (`trim`) and
//! extending (`extend`) (#4253).

use oblikovati_api::{
    client::Caller,
    wire::{
        featureargs::{self, Extend, NetworkSurface, Trim},
        *,
    },
};
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde::Serialize;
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

fn add_dto<T: featureargs::Arg + Serialize>(host: &dyn Caller, dto: &T) -> Value {
    call(
        host,
        METHOD_FEATURES_ADD,
        json!({ "kind": dto.kind(), "args": dto }),
    )
}

fn add_planar_panel(host: &dyn Caller) -> String {
    let row = |y: f64| Some(vec![Some(vec![0.0, y, 0.0]), Some(vec![8.0, y, 0.0])]);
    let _ = add_dto(
        host,
        &NetworkSurface {
            u_curves: Some(vec![row(0.0), row(6.0)]),
            v_curves: None,
            ..Default::default()
        },
    );
    call(host, METHOD_BODY_LIST, json!({}))["bodies"]
        .as_array()
        .unwrap()
        .last()
        .unwrap()["key"]
        .as_str()
        .unwrap()
        .to_owned()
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

    let key1 = add_planar_panel(&host);
    let trim_plane = add_dto(
        &host,
        &Trim {
            target_body_key: key1,
            origin: Some(vec![4.0, 0.0, 0.0]),
            normal: Some(vec![1.0, 0.0, 0.0]),
            trim_mode: "keepInside".into(),
            ..Default::default()
        },
    );
    assert!(trim_plane["health"].as_str().unwrap_or_default().is_empty());

    let _ = add_planar_panel(&host);
    let ext_lin = add_dto(
        &host,
        &Extend {
            edge_ref: "uMax".into(),
            distance: "2.0 cm".into(),
            extend_mode: "linear".into(),
            ..Default::default()
        },
    );
    assert!(ext_lin["health"].as_str().unwrap_or_default().is_empty());

    let ext_extrap = add_dto(
        &host,
        &Extend {
            edge_ref: "vMax".into(),
            distance: "1.5 cm".into(),
            extend_mode: "extrapolate".into(),
            merge: true,
            ..Default::default()
        },
    );
    let ext_id = ext_extrap["id"].as_u64().expect("extend id");
    assert_eq!(
        call(&host, METHOD_FEATURES_GET, json!({ "id": ext_id }))["feature"]["id"],
        ext_id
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
        call(&host, METHOD_FEATURES_GET, json!({ "id": ext_id }))["feature"]["id"],
        ext_id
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
    let _ = add_planar_panel(&host);
    let err = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": featureargs::KIND_EXTEND,
            "args": Extend {
                edge_ref: "uMax".into(),
                distance: "-1.0 cm".into(),
                ..Default::default()
            }
        }),
    );
    assert!(err.contains("distance"), "unexpected: {err}");

    let key = add_planar_panel(&host);
    let trim = add_dto(
        &host,
        &Trim {
            target_body_key: key,
            origin: Some(vec![4.0, 0.0, 0.0]),
            normal: Some(vec![1.0, 0.0, 0.0]),
            trim_mode: "keepInside".into(),
            ..Default::default()
        },
    );
    let trim_id = trim["id"].as_u64().unwrap();
    let bad_mode = call_err(
        &host,
        METHOD_FEATURES_EDIT,
        json!({ "id": trim_id, "scalars": [{ "index": 0, "value": "99" }] }),
    );
    assert!(bad_mode.contains("trimMode"), "unexpected: {bad_mode}");
    let ok_args = call(
        &host,
        METHOD_FEATURES_EDIT,
        json!({ "id": trim_id, "args": { "trimMode": "divide" } }),
    );
    assert!(
        ok_args["feature"]["health"]
            .as_str()
            .unwrap_or_default()
            .is_empty()
    );
}
