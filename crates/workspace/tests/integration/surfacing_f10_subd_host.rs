// SPDX-License-Identifier: GPL-2.0-only
//! Headless `WorkspaceHost` integration tests for `#4257` (F10: Canonical Freeform Primitives
//! `freeformBox`, `freeformPlane`, `freeformQuadBall`, and `convertToBaseFeature`).

use oblikovati_api::{
    client::Caller,
    wire::{
        featureargs::{self, ConvertToBaseFeature, FreeformBox, FreeformPlane, FreeformQuadBall},
        *,
    },
};
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde::Serialize;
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

fn add_dto<T: featureargs::Arg + Serialize>(host: &dyn Caller, dto: &T) -> Value {
    call(
        host,
        METHOD_FEATURES_ADD,
        json!({ "kind": dto.kind(), "args": dto }),
    )
}

#[test]
fn surfacing_f10_freeform_primitives_and_convert_to_base_feature_roundtrip() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SubdGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "F10Freeform" }),
    );

    let ff_box = add_dto(
        &host,
        &FreeformBox {
            size_x: "4 cm".into(),
            size_y: "4 cm".into(),
            size_z: "3 cm".into(),
            level: 2,
            ..Default::default()
        },
    );
    assert!(ff_box["health"].as_str().unwrap_or_default().is_empty());

    let ff_plane = add_dto(
        &host,
        &FreeformPlane {
            size_x: "6 cm".into(),
            size_y: "5 cm".into(),
            level: 2,
            ..Default::default()
        },
    );
    assert!(ff_plane["health"].as_str().unwrap_or_default().is_empty());

    let ff_ball = add_dto(
        &host,
        &FreeformQuadBall {
            radius: "3 cm".into(),
            level: 2,
            ..Default::default()
        },
    );
    assert!(ff_ball["health"].as_str().unwrap_or_default().is_empty());

    let bodies = call(&host, METHOD_BODY_LIST, json!({}))["bodies"]
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(bodies.len(), 3);
    let box_key = bodies[0]["key"].as_str().unwrap().to_owned();

    // Bake the FreeformBox into a persistent NonParametricBaseFeature.
    let converted = add_dto(
        &host,
        &ConvertToBaseFeature {
            body_key: box_key,
            body_index: None,
            name: "BakedFreeformBox".into(),
        },
    );
    assert_eq!(converted["name"], "BakedFreeformBox");
    assert!(converted["health"].as_str().unwrap_or_default().is_empty());
    assert_eq!(
        call(&host, METHOD_BODY_LIST, json!({}))["bodies"]
            .as_array()
            .unwrap()
            .len(),
        4
    );

    // Undo / redo stability.
    call(&host, METHOD_TRANSACTION_UNDO, json!({}));
    assert_eq!(
        call(&host, METHOD_BODY_LIST, json!({}))["bodies"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    call(&host, METHOD_TRANSACTION_REDO, json!({}));
    assert_eq!(
        call(&host, METHOD_BODY_LIST, json!({}))["bodies"]
            .as_array()
            .unwrap()
            .len(),
        4
    );

    // .opd save & reopen round-trip.
    let path = "f10-freeform.opd";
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
        4
    );
}

#[test]
fn surfacing_f10_declines_excessive_freeform_level_and_missing_body_key() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SubdGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "F10Errors" }),
    );

    let bad_level = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": featureargs::KIND_FREEFORM_BOX,
            "args": FreeformBox {
                size_x: "4 cm".into(),
                size_y: "4 cm".into(),
                size_z: "4 cm".into(),
                level: 9, ..Default::default() }
        }),
    );
    assert!(bad_level.contains("0..=4"), "{bad_level}");

    let missing_body = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": featureargs::KIND_CONVERT_TO_BASE_FEATURE,
            "args": ConvertToBaseFeature {
                body_key: "deadbeef".into(),
                body_index: None,
                name: "Missing".into(),
            }
        }),
    );
    assert!(missing_body.contains("deadbeef"), "{missing_body}");

    let ff = add_dto(
        &host,
        &FreeformBox {
            size_x: "4 cm".into(),
            size_y: "4 cm".into(),
            size_z: "3 cm".into(),
            level: 2,
            ..Default::default()
        },
    );
    assert!(ff["health"].as_str().unwrap_or_default().is_empty());
    let key = call(&host, METHOD_BODY_LIST, json!({}))["bodies"][0]["key"]
        .as_str()
        .unwrap()
        .to_owned();
    let baked = add_dto(
        &host,
        &ConvertToBaseFeature {
            body_key: key,
            body_index: None,
            name: "BakedCheck".into(),
        },
    );
    let baked_id = baked["id"].as_u64().unwrap();
    let bad_edit = call_err(
        &host,
        METHOD_FEATURES_EDIT,
        json!({ "id": baked_id, "scalars": [{ "index": 0, "value": "9" }] }),
    );
    assert!(bad_edit.contains("0..=2"), "{bad_edit}");
}
