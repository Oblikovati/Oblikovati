// SPDX-License-Identifier: GPL-2.0-only
//! Headless `WorkspaceHost` integration tests for `#4259` (F12: Deformation Rigs,
//! FFD Lattices & Global Space Deformers).

use oblikovati_api::{client::Caller, wire::*};
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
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

fn flat_patch_json() -> Value {
    let mut cv_grid = Vec::new();
    for iu in 0..4 {
        let mut row = Vec::new();
        for iv in 0..4 {
            row.push([iu as f64 * 2.0, iv as f64 * 2.0, 0.0]);
        }
        cv_grid.push(row);
    }
    json!({
        "uDegree": 3,
        "vDegree": 3,
        "uKnots": [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        "vKnots": [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        "cvGrid": cv_grid,
        "weights": vec![[1.0_f64; 4]; 4]
    })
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
    let base = flat_patch_json();

    let ffd = call(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "latticeFfd",
            "args": {
                "name": "CrownFfd",
                "baseSurface": base,
                "magnitude": "0.6",
                "axis": [1.0, 0.0, 0.0],
                "latticeCounts": [3, 3, 2]
            }
        }),
    );
    assert_eq!(ffd["name"], "CrownFfd");
    assert!(ffd["health"].as_str().unwrap_or_default().is_empty());

    let bend = call(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "bendDeform",
            "args": { "name": "RoofBend", "baseSurface": base, "magnitude": "25.0", "axis": [1.0, 0.0, 0.0] }
        }),
    );
    assert!(bend["health"].as_str().unwrap_or_default().is_empty());

    let twist = call(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "twistDeform",
            "args": {
                "name": "BladeTwist",
                "baseSurface": base,
                "magnitude": "20.0",
                "axis": [1.0, 0.0, 0.0],
                "rangeMin": "0.1",
                "rangeMax": "0.9"
            }
        }),
    );
    assert!(twist["health"].as_str().unwrap_or_default().is_empty());

    let taper = call(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "taperDeform",
            "args": { "name": "NoseTaper", "baseSurface": base, "magnitude": "0.2", "axis": [1.0, 0.0, 0.0] }
        }),
    );
    assert!(taper["health"].as_str().unwrap_or_default().is_empty());

    let stretch = call(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "deformSurface",
            "args": {
                "name": "LongStretch",
                "mode": "stretch",
                "baseSurface": base,
                "magnitude": "1.3",
                "axis": [1.0, 0.0, 0.0]
            }
        }),
    );
    assert_eq!(stretch["name"], "LongStretch");
    assert!(stretch["health"].as_str().unwrap_or_default().is_empty());
    assert_eq!(
        call(&host, METHOD_BODY_LIST, json!({}))["bodies"]
            .as_array()
            .unwrap()
            .len(),
        5
    );

    // Undo/redo & .opd persistence round-trip.
    call(&host, METHOD_TRANSACTION_UNDO, json!({}));
    assert_eq!(
        call(&host, METHOD_BODY_LIST, json!({}))["bodies"]
            .as_array()
            .unwrap()
            .len(),
        4
    );
    call(&host, METHOD_TRANSACTION_REDO, json!({}));
    assert_eq!(
        call(&host, METHOD_BODY_LIST, json!({}))["bodies"]
            .as_array()
            .unwrap()
            .len(),
        5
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
fn surfacing_f12_declines_invalid_axis_range_stretch_and_lattice_counts() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = DeformGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "F12Errors" }),
    );
    let base = flat_patch_json();

    let bad_axis = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "bendDeform",
            "args": { "baseSurface": base, "magnitude": "10.0", "axis": [1.0, 1.0, 0.0] }
        }),
    );
    assert!(bad_axis.contains("principal axis"), "{bad_axis}");

    let bad_range = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "twistDeform",
            "args": {
                "baseSurface": base,
                "magnitude": "15.0",
                "rangeMin": "0.8",
                "rangeMax": "0.2"
            }
        }),
    );
    assert!(bad_range.contains("rangeMin < rangeMax"), "{bad_range}");

    let bad_stretch = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "stretchDeform",
            "args": { "baseSurface": base, "magnitude": "0.0" }
        }),
    );
    assert!(bad_stretch.contains("positive stretch"), "{bad_stretch}");

    let bad_lattice = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "latticeFfd",
            "args": { "baseSurface": base, "magnitude": "0.5", "latticeCounts": [1, 3, 2] }
        }),
    );
    assert!(bad_lattice.contains("2..=8"), "{bad_lattice}");
}
