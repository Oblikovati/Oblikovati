// SPDX-License-Identifier: GPL-2.0-only
//! Headless `WorkspaceHost` integration tests for `#4259` (F12: Canonical `deform` covering
//! Lattice FFD, Bend, Twist, Taper, Stretch, plus `#4259` `axisOrigin` regression proof).

use oblikovati_api::{
    client::Caller,
    wire::{
        featureargs::{self, Deform, NetworkSurface},
        *,
    },
};
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde::Serialize;
use serde_json::{Value, json};

#[derive(Default)]
struct DeformGuids(u64);

impl GuidSource for DeformGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("55550000-0000-4000-8000-{:012x}", self.0)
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

fn add_flat_panel(host: &dyn Caller) -> (u64, String) {
    let row = |y: f64| {
        Some(vec![
            Some(vec![0.0, y, 0.0]),
            Some(vec![2.0, y, 0.0]),
            Some(vec![4.0, y, 0.0]),
            Some(vec![6.0, y, 0.0]),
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
fn surfacing_f12_lattice_bend_twist_taper_stretch_undo_redo_and_opd_roundtrip() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = DeformGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "F12Deform" }),
    );

    let cases = [
        ("lattice", "0.6", "0.0", "1.0", [3, 3, 2]),
        ("bend", "25.0", "0.0", "1.0", [0, 0, 0]),
        ("twist", "20.0", "0.1", "0.9", [0, 0, 0]),
        ("taper", "0.2", "0.0", "1.0", [0, 0, 0]),
        ("stretch", "1.3", "0.0", "1.0", [0, 0, 0]),
    ];
    let mut last_id = 0;
    for (mode, mag, rmin, rmax, counts) in cases {
        let (fid, key) = add_flat_panel(&host);
        let res = add_dto(
            &host,
            &Deform {
                mode: mode.into(),
                target_feature_id: fid,
                target_body_key: key,
                axis: Some(vec![1.0, 0.0, 0.0]),
                axis_origin: Some(vec![0.0, 0.0, 0.0]),
                magnitude: mag.into(),
                range_min: rmin.into(),
                range_max: rmax.into(),
                lattice_counts: counts,
                ..Default::default()
            },
        );
        assert!(res["health"].as_str().unwrap_or_default().is_empty());
        last_id = res["id"].as_u64().unwrap();
    }
    assert_eq!(
        call(&host, METHOD_BODY_LIST, json!({}))["bodies"]
            .as_array()
            .unwrap()
            .len(),
        5
    );

    // Undo/redo & .opd persistence round-trip.
    call(&host, METHOD_TRANSACTION_UNDO, json!({}));
    assert!(!call_err(&host, METHOD_FEATURES_GET, json!({ "id": last_id })).is_empty());
    call(&host, METHOD_TRANSACTION_REDO, json!({}));
    assert_eq!(
        call(&host, METHOD_FEATURES_GET, json!({ "id": last_id }))["feature"]["id"],
        last_id
    );

    let path = "f12-deform.opd";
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
fn surfacing_f12_axis_origin_changes_deformed_surface_measurably() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = DeformGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "F12AxisOrigin" }),
    );

    let (fid_a, key_a) = add_flat_panel(&host);
    add_dto(
        &host,
        &Deform {
            mode: "bend".into(),
            target_feature_id: fid_a,
            target_body_key: key_a,
            axis: Some(vec![1.0, 0.0, 0.0]),
            axis_origin: Some(vec![0.0, 0.0, 0.0]),
            magnitude: "25.0".into(),
            range_min: "0.0".into(),
            range_max: "1.0".into(),
            lattice_counts: [0, 0, 0],
            ..Default::default()
        },
    );

    let (fid_b, key_b) = add_flat_panel(&host);
    add_dto(
        &host,
        &Deform {
            mode: "bend".into(),
            target_feature_id: fid_b,
            target_body_key: key_b,
            axis: Some(vec![1.0, 0.0, 0.0]),
            axis_origin: Some(vec![4.0, 2.0, 0.0]),
            magnitude: "25.0".into(),
            range_min: "0.0".into(),
            range_max: "1.0".into(),
            lattice_counts: [0, 0, 0],
            ..Default::default()
        },
    );

    let pt_a = call(
        &host,
        METHOD_BODY_FACE_EVALUATE,
        json!({ "bodyIndex": 0, "faceIndex": 0, "mode": "pointAtParam" }),
    )["points"]
        .as_array()
        .unwrap()
        .clone();
    let pt_b = call(
        &host,
        METHOD_BODY_FACE_EVALUATE,
        json!({ "bodyIndex": 1, "faceIndex": 0, "mode": "pointAtParam" }),
    )["points"]
        .as_array()
        .unwrap()
        .clone();
    let dist: f64 = pt_a
        .iter()
        .zip(pt_b.iter())
        .map(|(a, b)| (a.as_f64().unwrap() - b.as_f64().unwrap()).powi(2))
        .sum::<f64>()
        .sqrt();
    assert!(
        dist > 0.1,
        "changing axisOrigin must measurably change deformed surface (dist={dist}, a={pt_a:?}, b={pt_b:?})"
    );
}

#[test]
fn surfacing_f12_declines_invalid_axis_range_stretch_and_lattice_counts() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = DeformGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "F12Errors" }),
    );
    let (fid, key) = add_flat_panel(&host);

    let bad_axis = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": featureargs::KIND_DEFORM,
            "args": Deform {
                mode: "bend".into(),
                target_feature_id: fid,
                target_body_key: key.clone(),
                axis: Some(vec![1.0, 1.0, 0.0]),
                magnitude: "10.0".into(),
                ..Default::default()
            }
        }),
    );
    assert!(bad_axis.contains("principal axis"), "{bad_axis}");

    let bad_range = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": featureargs::KIND_DEFORM,
            "args": Deform {
                mode: "twist".into(),
                target_feature_id: fid,
                target_body_key: key.clone(),
                magnitude: "15.0".into(),
                range_min: "0.8".into(),
                range_max: "0.2".into(),
                ..Default::default()
            }
        }),
    );
    assert!(bad_range.contains("rangeMin < rangeMax"), "{bad_range}");

    let bad_stretch = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": featureargs::KIND_DEFORM,
            "args": Deform {
                mode: "stretch".into(),
                target_feature_id: fid,
                target_body_key: key.clone(),
                magnitude: "0.0".into(),
                ..Default::default()
            }
        }),
    );
    assert!(bad_stretch.contains("positive stretch"), "{bad_stretch}");

    let bad_lattice = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": featureargs::KIND_DEFORM,
            "args": Deform {
                mode: "lattice".into(),
                target_feature_id: fid,
                target_body_key: key,
                magnitude: "0.5".into(),
                lattice_counts: [1, 3, 2],
                ..Default::default()
            }
        }),
    );
    assert!(bad_lattice.contains("2..=8"), "{bad_lattice}");
}
