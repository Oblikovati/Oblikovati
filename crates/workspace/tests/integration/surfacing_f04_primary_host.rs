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
            cloud: net_a["name"].as_str().unwrap().to_owned(),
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

fn eval_last_surface_center_z(host: &dyn Caller) -> f64 {
    let bodies = call(host, METHOD_BODY_LIST, json!({}))["bodies"]
        .as_array()
        .unwrap()
        .clone();
    let body_key = bodies.last().unwrap()["key"].as_str().unwrap().to_owned();
    let res = call(
        host,
        METHOD_BODY_FACE_EVALUATE,
        json!({
            "bodyKey": body_key,
            "mode": FACE_EVAL_POINT_AT_PARAM,
            "inputs": [0.5, 0.5]
        }),
    );
    res["points"].as_array().unwrap()[2].as_f64().unwrap()
}

fn network_with_v_bump(v_mid_z: f64) -> NetworkSurface {
    let u_row = |y: f64| {
        Some(vec![
            Some(vec![0.0, y, 0.0]),
            Some(vec![2.0, y, 0.0]),
            Some(vec![4.0, y, 0.0]),
            Some(vec![6.0, y, 0.0]),
        ])
    };
    let v_col = |x: f64, z_mid: f64| {
        Some(vec![
            Some(vec![x, 0.0, 0.0]),
            Some(vec![x, 2.0, z_mid]),
            Some(vec![x, 4.0, z_mid]),
            Some(vec![x, 6.0, 0.0]),
        ])
    };
    NetworkSurface {
        u_curves: Some(vec![u_row(0.0), u_row(6.0)]),
        v_curves: Some(vec![v_col(0.0, 0.0), v_col(3.0, v_mid_z), v_col(6.0, 0.0)]),
    }
}

#[test]
fn surfacing_f04_network_surface_honors_v_curves_measurably() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = PrimaryGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "GordonVCurves" }),
    );
    let flat = add_dto(&host, &network_with_v_bump(0.0));
    assert!(flat["health"].as_str().unwrap_or_default().is_empty());
    let z_flat = eval_last_surface_center_z(&host);

    let bumped = add_dto(&host, &network_with_v_bump(2.5));
    assert!(bumped["health"].as_str().unwrap_or_default().is_empty());
    let z_bumped = eval_last_surface_center_z(&host);
    assert!(
        (z_bumped - z_flat).abs() > 1.0,
        "changing vCurves midpoint must measurably lift Gordon surface center: flat={z_flat}, bumped={z_bumped}"
    );

    // 2x2 Gordon network uses exact Coons Square and honors curved V boundaries.
    let v_arc = |x: f64, z_mid: f64| {
        Some(vec![
            Some(vec![x, 0.0, 0.0]),
            Some(vec![x, 3.0, z_mid]),
            Some(vec![x, 6.0, 0.0]),
        ])
    };
    let u_edge = |y: f64| Some(vec![Some(vec![0.0, y, 0.0]), Some(vec![6.0, y, 0.0])]);
    let sq = add_dto(
        &host,
        &NetworkSurface {
            u_curves: Some(vec![u_edge(0.0), u_edge(6.0)]),
            v_curves: Some(vec![v_arc(0.0, 2.0), v_arc(6.0, 2.0)]),
        },
    );
    assert!(sq["health"].as_str().unwrap_or_default().is_empty());
    let z_sq = eval_last_surface_center_z(&host);
    assert!(
        z_sq > 0.8,
        "2x2 Coons networkSurface must honor vCurves: z_sq={z_sq}"
    );
}

#[test]
fn surfacing_f04_fill_surface_honors_sides_and_declines_shortage() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = PrimaryGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "FillSides" }),
    );
    let wall = |x0: f64, y0: f64| {
        let row = |dy: f64| {
            Some(vec![
                Some(vec![x0, y0 + dy, 0.0]),
                Some(vec![x0 + 2.0, y0 + dy, 0.0]),
            ])
        };
        NetworkSurface {
            u_curves: Some(vec![row(0.0), row(2.0)]),
            v_curves: None,
        }
    };
    add_dto(&host, &wall(0.0, 0.0));
    add_dto(&host, &wall(6.0, 0.0));
    add_dto(&host, &wall(3.0, 6.0));

    let err_short = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": featureargs::KIND_FILL_SURFACE,
            "args": FillSurface { continuity: "g1".into(), sides: 4 }
        }),
    );
    assert!(err_short.contains("at least 4"), "unexpected: {err_short}");

    let fill3 = add_dto(
        &host,
        &FillSurface {
            continuity: "g1".into(),
            sides: 3,
        },
    );
    assert!(fill3["health"].as_str().unwrap_or_default().is_empty());

    add_dto(&host, &wall(0.0, 6.0));
    let fill4 = add_dto(
        &host,
        &FillSurface {
            continuity: "g1".into(),
            sides: 4,
        },
    );
    assert!(fill4["health"].as_str().unwrap_or_default().is_empty());

    add_dto(&host, &wall(-4.0, 3.0));
    let fill5 = add_dto(
        &host,
        &FillSurface {
            continuity: "g1".into(),
            sides: 5,
        },
    );
    assert!(fill5["health"].as_str().unwrap_or_default().is_empty());
}

#[test]
fn surfacing_f04_fit_surface_declines_unknown_cloud_and_invalid_dims() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = PrimaryGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "FitErrors" }),
    );
    let src = add_dto(&host, &network_patch(0.0, 0.0));
    let src_name = src["name"].as_str().unwrap().to_owned();

    let err_cloud = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": featureargs::KIND_FIT_SURFACE,
            "args": FitSurface { cloud: "nonexistent_cloud".into(), degree: 3, nu: 4, nv: 4 }
        }),
    );
    assert!(err_cloud.contains("nonexistent_cloud"), "{err_cloud}");

    let err_nu = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": featureargs::KIND_FIT_SURFACE,
            "args": { "cloud": src_name, "degree": 3, "nu": 2, "nv": 4 }
        }),
    );
    assert!(err_nu.contains("degree + 1"), "{err_nu}");

    let err_zero = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": featureargs::KIND_FIT_SURFACE,
            "args": { "cloud": src_name, "degree": 0, "nu": 4, "nv": 4 }
        }),
    );
    assert!(err_zero.contains("1..=5"), "{err_zero}");
}

#[test]
fn surfacing_f04_fill_surface_continuity_changes_interior_measurably() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = PrimaryGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "FillCont" }),
    );
    let curved_wall = |p: [[f64; 3]; 4], shift: [f64; 3]| {
        let row = |s: [f64; 3]| {
            Some(
                p.iter()
                    .map(|q| Some(vec![q[0] + s[0], q[1] + s[1], q[2] + s[2]]))
                    .collect(),
            )
        };
        NetworkSurface {
            u_curves: Some(vec![row([0.0; 3]), row(shift)]),
            v_curves: None,
        }
    };
    let c0 = [
        [0.0, 0.0, 0.0],
        [2.0, 0.0, 1.2],
        [4.0, 0.0, 1.2],
        [6.0, 0.0, 0.0],
    ];
    let c1 = [
        [0.0, 6.0, 0.0],
        [2.0, 6.0, 0.2],
        [4.0, 6.0, 0.2],
        [6.0, 6.0, 0.0],
    ];
    let d0 = [
        [0.0, 0.0, 0.0],
        [0.0, 2.0, 0.9],
        [0.0, 4.0, 0.3],
        [0.0, 6.0, 0.0],
    ];
    let d1 = [
        [6.0, 0.0, 0.0],
        [6.0, 2.0, 0.4],
        [6.0, 4.0, 0.8],
        [6.0, 6.0, 0.0],
    ];
    let fill_z = |cont: &str| {
        add_dto(&host, &curved_wall(c0, [0.0, -2.0, 0.0]));
        add_dto(&host, &curved_wall(d1, [2.0, 0.0, 0.0]));
        add_dto(&host, &curved_wall(c1, [0.0, 2.0, 0.0]));
        add_dto(&host, &curved_wall(d0, [-2.0, 0.0, 0.0]));
        let res = add_dto(
            &host,
            &FillSurface {
                continuity: cont.into(),
                sides: 4,
            },
        );
        assert!(res["health"].as_str().unwrap_or_default().is_empty());
        eval_last_surface_center_z(&host)
    };
    let (z_g0, z_g1, z_g2) = (fill_z("g0"), fill_z("g1"), fill_z("g2"));
    assert!(
        (z_g0 - z_g1).abs() > 1e-4 && (z_g1 - z_g2).abs() > 1e-4,
        "G0/G1/G2 continuity must change fillSurface interior: g0={z_g0}, g1={z_g1}, g2={z_g2}"
    );
}
