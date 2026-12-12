// SPDX-License-Identifier: GPL-2.0-only
//! Headless `WorkspaceHost` integration tests for F04 primary surface generation:
//! rail, square, surfaceRevolve, all 6 primitives, setPlanar, and surfaceOffset (#4251).

use oblikovati_api::{client::Caller, wire::*};
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};
use std::f64::consts::PI;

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

fn line_curve(a: [f64; 3], b: [f64; 3]) -> Value {
    json!({
        "degree": 1,
        "knots": [0.0, 0.0, 1.0, 1.0],
        "controlPoints": [a, b],
        "weights": [1.0, 1.0]
    })
}

fn closed_square_curve() -> Value {
    json!({
        "degree": 1,
        "knots": [0.0, 0.0, 0.25, 0.5, 0.75, 1.0, 1.0],
        "controlPoints": [
            [0.0, 0.0, 0.0],
            [4.0, 0.0, 0.0],
            [4.0, 4.0, 0.0],
            [0.0, 4.0, 0.0],
            [0.0, 0.0, 0.0]
        ],
        "weights": [1.0, 1.0, 1.0, 1.0, 1.0]
    })
}

fn planar_patch() -> Value {
    json!({
        "uDegree": 1,
        "vDegree": 1,
        "uKnots": [0.0, 0.0, 1.0, 1.0],
        "vKnots": [0.0, 0.0, 1.0, 1.0],
        "cvGrid": [
            [[0.0, 0.0, 0.0], [0.0, 4.0, 0.0]],
            [[6.0, 0.0, 0.0], [6.0, 4.0, 0.0]]
        ]
    })
}

#[test]
fn surfacing_f04_primary_surfaces_all_kinds_undo_and_opd_roundtrip() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = PrimaryGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "SurfacingF04Primary" }),
    );

    let rail = call(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "rail",
            "args": {
                "name": "BiRail1",
                "profile": line_curve([0.0, 0.0, 0.0], [0.0, 4.0, 0.0]),
                "rail1": line_curve([0.0, 0.0, 0.0], [6.0, 0.0, 0.5]),
                "rail2": line_curve([0.0, 4.0, 0.0], [6.0, 4.0, 0.5])
            }
        }),
    );
    assert_eq!(rail["name"], "BiRail1");

    let sq = call(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "square",
            "args": {
                "name": "SquarePatch1",
                "c0": line_curve([0.0, 0.0, 0.0], [4.0, 0.0, 0.0]),
                "c1": line_curve([0.0, 4.0, 0.0], [4.0, 4.0, 0.0]),
                "d0": line_curve([0.0, 0.0, 0.0], [0.0, 4.0, 0.0]),
                "d1": line_curve([4.0, 0.0, 0.0], [4.0, 4.0, 0.0])
            }
        }),
    );
    assert_eq!(sq["name"], "SquarePatch1");

    let rev = call(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "surfaceRevolve",
            "args": {
                "name": "Revolve1",
                "profile": line_curve([2.0, 0.0, 0.0], [3.0, 0.0, 4.0]),
                "axisOrigin": [0.0, 0.0, 0.0],
                "axisDir": [0.0, 0.0, 1.0],
                "angleRad": PI
            }
        }),
    );
    assert_eq!(rev["name"], "Revolve1");

    for (name, args) in [
        (
            "PrimPlane",
            json!({ "name": "PrimPlane", "primitive": "plane", "width": 8.0, "height": 6.0 }),
        ),
        (
            "PrimCyl",
            json!({ "name": "PrimCyl", "primitive": "cylinder", "radius": 3.0, "height": 8.0 }),
        ),
        (
            "PrimSphere",
            json!({ "name": "PrimSphere", "primitive": "sphere", "radius": 4.0 }),
        ),
        (
            "PrimCone",
            json!({ "name": "PrimCone", "primitive": "cone", "bottomRadius": 4.0, "topRadius": 1.0, "height": 6.0 }),
        ),
        (
            "PrimTorus",
            json!({ "name": "PrimTorus", "primitive": "torus", "majorRadius": 6.0, "minorRadius": 1.5 }),
        ),
        (
            "PrimCube",
            json!({ "name": "PrimCube", "primitive": "cube", "sizeX": 4.0, "sizeY": 4.0, "sizeZ": 4.0 }),
        ),
    ] {
        let added = call(
            &host,
            METHOD_FEATURES_ADD,
            json!({ "kind": "surfacePrimitive", "args": args }),
        );
        assert_eq!(added["name"], name);
    }

    let planar = call(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "setPlanar",
            "args": { "name": "PlanarCap1", "boundary": closed_square_curve() }
        }),
    );
    assert_eq!(planar["name"], "PlanarCap1");

    let offset = call(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "surfaceOffset",
            "args": { "name": "OffsetPatch1", "baseSurface": planar_patch(), "distance": 1.25 }
        }),
    );
    let offset_id = offset["id"].as_u64().expect("offset id");
    assert_eq!(
        call(&host, METHOD_FEATURES_GET, json!({ "id": offset_id }))["feature"]["name"],
        "OffsetPatch1"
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
        call(&host, METHOD_FEATURES_GET, json!({ "id": offset_id }))["feature"]["name"],
        "OffsetPatch1"
    );
}

#[test]
fn surfacing_f04_declines_invalid_primitive_shape() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = PrimaryGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "BadF04" }),
    );
    let err = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({ "kind": "surfacePrimitive", "args": { "primitive": "kleinBottle" } }),
    );
    assert!(err.contains("kleinbottle"), "unexpected: {err}");
}
