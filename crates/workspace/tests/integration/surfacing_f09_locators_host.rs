// SPDX-License-Identifier: GPL-2.0-only
//! Headless `WorkspaceHost` integration tests for `#4256` (F09: Precision Locators,
//! Deviation Maps, Edge Evaluation, Point Containment & Minimum Distance).

use oblikovati_api::{
    client::Caller,
    wire::{
        featureargs::{self, NetworkSurface},
        *,
    },
};
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde::Serialize;
use serde_json::{Value, json};

#[derive(Default)]
struct LocatorGuids(u64);

impl GuidSource for LocatorGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("22220000-0000-4000-8000-{:012x}", self.0)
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

fn planar_network(z: f64, size: f64) -> NetworkSurface {
    NetworkSurface {
        u_curves: Some(vec![
            Some(vec![
                Some(vec![-size, -size, z]),
                Some(vec![size, -size, z]),
            ]),
            Some(vec![Some(vec![-size, size, z]), Some(vec![size, size, z])]),
        ]),
        v_curves: None,
        ..Default::default()
    }
}

#[test]
fn surfacing_f09_deviation_map_edge_eval_point_locate_and_min_distance() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = LocatorGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "F09Locators" }),
    );

    // Two parallel 4x4 planes separated by exactly 0.5 cm along +Z.
    add_dto(&host, &planar_network(0.0, 2.0));
    add_dto(&host, &planar_network(0.5, 2.0));

    let bodies = call(&host, METHOD_BODY_LIST, json!({}));
    let list = bodies["bodies"].as_array().expect("bodies array");
    assert_eq!(list.len(), 2);
    let src_key = list[0]["key"].as_str().expect("src key");
    let tgt_key = list[1]["key"].as_str().expect("tgt key");

    let dev = call(
        &host,
        METHOD_INSPECT_DEVIATION_MAP,
        json!({
            "sourceBodyKey": src_key,
            "targetBodyKey": tgt_key,
            "sampleDensity": 4,
            "showOverlay": true
        }),
    );
    assert_eq!(dev["unit"], "cm");
    assert_eq!(dev["sampleCount"], 16);
    assert!(
        (dev["maxDeviation"].as_f64().unwrap() - 0.5).abs() < 1e-4,
        "{dev}"
    );
    assert!(
        (dev["meanDeviation"].as_f64().unwrap() - 0.5).abs() < 1e-4,
        "{dev}"
    );
    assert!(
        (dev["rmsDeviation"].as_f64().unwrap() - 0.5).abs() < 1e-4,
        "{dev}"
    );

    // Edge evaluation: straight boundary edge has zero curvature.
    let edge_eval = call(
        &host,
        METHOD_BODY_EDGE_EVALUATE,
        json!({ "bodyIndex": 0, "edgeIndex": 0, "mode": "curvature" }),
    );
    let curvatures = edge_eval["curvatures"].as_array().expect("curvatures");
    assert!(!curvatures.is_empty());
    assert!(curvatures[0].as_f64().unwrap().abs() < 1e-4, "{edge_eval}");

    // Point locator on BasePlane (z = 0) finds a face within 0.05 cm tolerance.
    let loc = call(
        &host,
        METHOD_BODY_LOCATE_USING_POINT,
        json!({
            "bodyIndex": 0,
            "point": [0.0, 0.0, 0.01],
            "entityKind": "face",
            "proximityTolerance": 0.05
        }),
    );
    assert_eq!(loc["found"], true, "{loc}");
    assert_eq!(loc["entity"]["kind"], "face", "{loc}");

    // Minimum distance from probe point [0, 0, 2.0] to BasePlane (z = 0) is exactly 2.0 cm.
    let min_dist = call(
        &host,
        METHOD_BODY_MINIMUM_DISTANCE,
        json!({
            "bodyIndex": 0,
            "points": [0.0, 0.0, 2.0],
            "radius": 0.0
        }),
    );
    let dist = min_dist["distance"].as_f64().expect("distance");
    assert!((dist - 2.0).abs() < 1e-4, "expected 2.0 cm, got {min_dist}");
}

#[test]
fn surfacing_f09_declines_invalid_density_and_malformed_probe_points() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = LocatorGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "F09Errors" }),
    );
    add_dto(&host, &planar_network(0.0, 1.0));

    let err_density = call_err(
        &host,
        METHOD_INSPECT_DEVIATION_MAP,
        json!({ "sampleDensity": 200 }),
    );
    assert!(err_density.contains("0..=64"), "{err_density}");

    let err_point = call_err(
        &host,
        METHOD_BODY_LOCATE_USING_POINT,
        json!({
            "bodyIndex": 0,
            "point": [1.0, 2.0],
            "entityKind": "face",
            "proximityTolerance": 0.1
        }),
    );
    assert!(err_point.contains("3 finite"), "{err_point}");

    let err_probe = call_err(
        &host,
        METHOD_BODY_MINIMUM_DISTANCE,
        json!({
            "bodyIndex": 0,
            "points": [1.0, 2.0],
            "radius": 0.0
        }),
    );
    assert!(err_probe.contains("points"), "{err_probe}");
}
