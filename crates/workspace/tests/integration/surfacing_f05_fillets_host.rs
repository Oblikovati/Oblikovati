// SPDX-License-Identifier: GPL-2.0-only
//! Headless `WorkspaceHost` integration tests for canonical F05 Class-A surface fillets
//! (`surfaceFillet`), bridges (`bridgeSurface`), and unified flanges (`ruledSurface`) (#4252).

use oblikovati_api::{
    client::Caller,
    wire::{
        featureargs::{
            self, BridgeSurface, NetworkSurface, RuledSurface, SurfaceFillet, SurfacingEntityRef,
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

fn add_dto<T: featureargs::Arg + Serialize>(host: &dyn Caller, dto: &T) -> Value {
    call(
        host,
        METHOD_FEATURES_ADD,
        json!({ "kind": dto.kind(), "args": dto }),
    )
}

fn add_xy_patch(host: &dyn Caller, x0: f64, z0: f64) -> (u64, String) {
    let row = |y: f64| Some(vec![Some(vec![x0, y, z0]), Some(vec![x0 + 6.0, y, z0])]);
    let added = add_dto(
        host,
        &NetworkSurface {
            u_curves: Some(vec![row(0.0), row(8.0)]),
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

fn add_xz_patch(host: &dyn Caller) -> (u64, String) {
    let row = |y: f64| Some(vec![Some(vec![0.0, y, 0.0]), Some(vec![0.0, y, 6.0])]);
    let added = add_dto(
        host,
        &NetworkSurface {
            u_curves: Some(vec![row(0.0), row(8.0)]),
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
fn surfacing_f05_fillet_bridge_flange_undo_and_opd_roundtrip() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = FilletGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "SurfacingF05Fillets" }),
    );
    let (id_a, key_a) = add_xy_patch(&host, 0.0, 0.0);
    let (id_b, key_b) = add_xz_patch(&host);

    let fillet = add_dto(
        &host,
        &SurfaceFillet {
            set_a: Some(vec![SurfacingEntityRef {
                feature_id: id_a,
                body_key: key_a.clone(),
                ..Default::default()
            }]),
            set_b: Some(vec![SurfacingEntityRef {
                feature_id: id_b,
                body_key: key_b,
                ..Default::default()
            }]),
            radius: "1.2 cm".into(),
            section_mode: "g2Curvature".into(),
            continuity: "g2".into(),
            form_factor: "1.0".into(),
            flip_normal_b: true,
            ..Default::default()
        },
    );
    assert!(fillet["health"].as_str().unwrap_or_default().is_empty());

    let _ = add_xy_patch(&host, 9.0, 1.0);
    let bridge = add_dto(
        &host,
        &BridgeSurface {
            continuity_a: "g2".into(),
            continuity_b: "g2".into(),
            ..Default::default()
        },
    );
    assert!(bridge["health"].as_str().unwrap_or_default().is_empty());

    let flange = add_dto(
        &host,
        &RuledSurface {
            edge_refs: Some(vec![key_a]),
            distance: "1.5 cm".into(),
            draft_angle: "8.0".into(),
            flange_mode: "draft".into(),
            ..Default::default()
        },
    );
    let flange_id = flange["id"].as_u64().expect("flange id");
    assert_eq!(
        call(&host, METHOD_FEATURES_GET, json!({ "id": flange_id }))["feature"]["id"],
        flange_id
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
        call(&host, METHOD_FEATURES_GET, json!({ "id": flange_id }))["feature"]["id"],
        flange_id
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
    let (id_a, key_a) = add_xy_patch(&host, 0.0, 0.0);
    let (id_b, key_b) = add_xz_patch(&host);
    let err = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": featureargs::KIND_SURFACE_FILLET,
            "args": SurfaceFillet {
                set_a: Some(vec![SurfacingEntityRef {
                    feature_id: id_a,
                    body_key: key_a,
                    ..Default::default()
                }]),
                set_b: Some(vec![SurfacingEntityRef {
                    feature_id: id_b,
                    body_key: key_b,
                    ..Default::default()
                }]),
                radius: "0 cm".into(),
                ..Default::default()
            }
        }),
    );
    assert!(err.contains("radius"), "unexpected: {err}");
}
