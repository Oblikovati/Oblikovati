// SPDX-License-Identifier: GPL-2.0-only
//! Headless `WorkspaceHost` integration tests for canonical F04 primary surface generation:
//! `boundaryPatch`, `ruledSurface`, `networkSurface`, `fillSurface`, `fitSurface`,
//! `bridgeSurface`, and `surfaceOffset` (#4251).

use oblikovati_api::{
    client::Caller,
    wire::{
        featureargs::{
            self, BoundaryPatch, BridgeSurface, CvCurve, FillSurface, FitSurface, NetworkSurface,
            RuledSurface, SurfaceOffset,
        },
        *,
    },
};

#[path = "surfacing_f04_multiside_host.rs"]
mod multiside;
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

fn with_part_host(name: &str, run: impl FnOnce(&dyn Caller)) {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = PrimaryGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": name }),
    );
    run(&host);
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

fn add_ok<T: featureargs::Arg + Serialize>(host: &dyn Caller, dto: &T) -> Value {
    let res = call(
        host,
        METHOD_FEATURES_ADD,
        json!({ "kind": dto.kind(), "args": dto }),
    );
    assert!(
        res["health"].as_str().unwrap_or_default().is_empty(),
        "{res}"
    );
    res
}

fn err_add(host: &dyn Caller, kind: &str, args: Value) -> String {
    call_err(
        host,
        METHOD_FEATURES_ADD,
        json!({ "kind": kind, "args": args }),
    )
}

fn last_body_key(host: &dyn Caller) -> String {
    call(host, METHOD_BODY_LIST, json!({}))["bodies"]
        .as_array()
        .unwrap()
        .last()
        .unwrap()["key"]
        .as_str()
        .unwrap()
        .to_owned()
}

fn eval_face(host: &dyn Caller, body_key: &str, mode: &str, inputs: Value) -> Value {
    call(
        host,
        METHOD_BODY_FACE_EVALUATE,
        json!({ "bodyKey": body_key, "mode": mode, "inputs": inputs }),
    )
}

fn eval_last_surface_center_z(host: &dyn Caller) -> f64 {
    let key = last_body_key(host);
    eval_face(host, &key, FACE_EVAL_POINT_AT_PARAM, json!([0.5, 0.5]))["points"]
        .as_array()
        .unwrap()[2]
        .as_f64()
        .unwrap()
}

fn closest_pt_dist(host: &dyn Caller, body_key: &str, pt: [f64; 3]) -> f64 {
    let cp = eval_face(host, body_key, FACE_EVAL_CLOSEST_POINT, json!(pt))["points"]
        .as_array()
        .unwrap()
        .clone();
    let (dx, dy, dz) = (
        cp[0].as_f64().unwrap() - pt[0],
        cp[1].as_f64().unwrap() - pt[1],
        cp[2].as_f64().unwrap() - pt[2],
    );
    (dx * dx + dy * dy + dz * dz).sqrt()
}

fn normal_angle_at_point_deg(host: &dyn Caller, key_a: &str, key_b: &str, pt: [f64; 3]) -> f64 {
    let sample = |key: &str| {
        let uvs = eval_face(host, key, FACE_EVAL_CLOSEST_POINT, json!(pt))["uvs"]
            .as_array()
            .unwrap()
            .clone();
        let p = json!([uvs[0].as_f64().unwrap(), uvs[1].as_f64().unwrap()]);
        let n = eval_face(host, key, FACE_EVAL_NORMAL_AT_PARAM, p)["normals"]
            .as_array()
            .unwrap()
            .clone();
        [
            n[0].as_f64().unwrap(),
            n[1].as_f64().unwrap(),
            n[2].as_f64().unwrap(),
        ]
    };
    let (na, nb) = (sample(key_a), sample(key_b));
    let dot = (na[0] * nb[0] + na[1] * nb[1] + na[2] * nb[2])
        .abs()
        .clamp(0.0, 1.0);
    dot.acos().to_degrees()
}

fn pt_row(pts: &[[f64; 3]]) -> Option<Vec<Option<Vec<f64>>>> {
    Some(pts.iter().map(|p| Some(p.to_vec())).collect())
}

fn net_u(rows: Vec<Option<Vec<Option<Vec<f64>>>>>) -> NetworkSurface {
    NetworkSurface {
        u_curves: Some(rows),
        ..Default::default()
    }
}

fn network_patch(x0: f64, z0: f64) -> NetworkSurface {
    let r = |y| {
        pt_row(&[
            [x0, y, z0],
            [x0 + 2.0, y, z0],
            [x0 + 4.0, y, z0],
            [x0 + 6.0, y, z0],
        ])
    };
    net_u(vec![r(0.0), r(1.5), r(3.0), r(4.0)])
}

fn create_rect_sketch(host: &dyn Caller) -> i64 {
    let sk = call(host, METHOD_SKETCH_CREATE, json!({ "plane": "xy" }))["sketchIndex"]
        .as_i64()
        .unwrap();
    let corners = [[0.0, 0.0], [4.0, 0.0], [4.0, 3.0], [0.0, 3.0], [0.0, 0.0]];
    for pts in corners.windows(2) {
        let line = json!({ "sketchIndex": sk, "kind": "line", "points": pts });
        call(host, METHOD_SKETCH_ADD_ENTITY, line);
    }
    sk
}

fn fill_dto(cont: &str, sides: i64) -> FillSurface {
    FillSurface {
        continuity: cont.into(),
        sides,
        ..Default::default()
    }
}

fn add_cv_curve_key(host: &dyn Caller, pts: &[[f64; 3]]) -> String {
    let dto = CvCurve {
        degree: 3,
        points: pt_row(pts),
        ..Default::default()
    };
    add_ok(host, &dto);
    last_body_key(host)
}

#[test]
fn surfacing_f04_primary_surfaces_all_canonical_kinds_undo_and_opd_roundtrip() {
    with_part_host("SurfacingF04Primary", |host| {
        let sk = create_rect_sketch(host);
        let bp = BoundaryPatch {
            sketch_index: sk,
            condition: "free".into(),
            tangent_weight: 1.0,
            ..Default::default()
        };
        let ruled = RuledSurface {
            sketch_index: sk,
            distance: "2.0 cm".into(),
            direction: Some(vec![0.0, 0.0, 1.0]),
            ..Default::default()
        };
        add_ok(host, &bp);
        add_ok(host, &ruled);
        let net_a = add_ok(host, &network_patch(0.0, 0.0));
        add_ok(host, &network_patch(9.0, 1.0));
        add_ok(
            host,
            &BridgeSurface {
                continuity_a: "g2".into(),
                continuity_b: "g2".into(),
                ..Default::default()
            },
        );
        add_ok(host, &fill_dto("g1", 4));
        let cloud = net_a["name"].as_str().unwrap().to_owned();
        add_ok(
            host,
            &FitSurface {
                cloud,
                degree: 3,
                nu: 4,
                nv: 4,
                ..Default::default()
            },
        );
        let offset = add_ok(
            host,
            &SurfaceOffset {
                distance: "1.25 cm".into(),
                ..Default::default()
            },
        );
        let id = offset["id"].as_u64().unwrap();
        assert_eq!(
            call(host, METHOD_FEATURES_GET, json!({ "id": id }))["feature"]["id"],
            id
        );
        call(host, METHOD_TRANSACTION_UNDO, json!({}));
        assert!(!call_err(host, METHOD_FEATURES_GET, json!({ "id": id })).is_empty());
        call(host, METHOD_TRANSACTION_REDO, json!({}));
        call(
            host,
            METHOD_DOCUMENTS_SAVE_AS,
            json!({ "newFullDocumentName": "f04-primary.opd" }),
        );
        call(
            host,
            METHOD_DOCUMENTS_OPEN,
            json!({ "fullDocumentName": "f04-primary.opd" }),
        );
        assert_eq!(
            call(host, METHOD_FEATURES_GET, json!({ "id": id }))["feature"]["id"],
            id
        );
    });
}

#[test]
fn surfacing_f04_declines_invalid_fill_sides_and_uncontracted_kind() {
    with_part_host("BadF04", |host| {
        let err_sides = err_add(
            host,
            featureargs::KIND_FILL_SURFACE,
            json!(fill_dto("g1", 2)),
        );
        assert!(err_sides.contains("3..=8"), "unexpected: {err_sides}");
        let err_legacy = err_add(host, "surfacePrimitive", json!({}));
        assert!(
            err_legacy.contains("surfacePrimitive"),
            "unexpected: {err_legacy}"
        );
    });
}

#[test]
fn surfacing_f04_network_surface_honors_v_curves_measurably() {
    with_part_host("GordonVCurves", |host| {
        let gordon = |z: f64| {
            let u = |y| pt_row(&[[0.0, y, 0.0], [2.0, y, 0.0], [4.0, y, 0.0], [6.0, y, 0.0]]);
            let v = |x, zm| pt_row(&[[x, 0.0, 0.0], [x, 2.0, zm], [x, 4.0, zm], [x, 6.0, 0.0]]);
            NetworkSurface {
                u_curves: Some(vec![u(0.0), u(6.0)]),
                v_curves: Some(vec![v(0.0, 0.0), v(3.0, z), v(6.0, 0.0)]),
                ..Default::default()
            }
        };
        add_ok(host, &gordon(0.0));
        let z_flat = eval_last_surface_center_z(host);
        add_ok(host, &gordon(2.5));
        let z_bumped = eval_last_surface_center_z(host);
        assert!(
            (z_bumped - z_flat).abs() > 1.0,
            "flat={z_flat}, bumped={z_bumped}"
        );

        let va = |x, z| pt_row(&[[x, 0.0, 0.0], [x, 3.0, z], [x, 6.0, 0.0]]);
        let ue = |y| pt_row(&[[0.0, y, 0.0], [6.0, y, 0.0]]);
        let sq = NetworkSurface {
            u_curves: Some(vec![ue(0.0), ue(6.0)]),
            v_curves: Some(vec![va(0.0, 2.0), va(6.0, 2.0)]),
            ..Default::default()
        };
        add_ok(host, &sq);
        assert!(eval_last_surface_center_z(host) > 0.8);
    });
}

#[test]
fn surfacing_f04_fill_surface_honors_sides_and_declines_shortage() {
    with_part_host("FillSides", |host| {
        let wall = |x0, y0| {
            net_u(vec![
                pt_row(&[[x0, y0, 0.0], [x0 + 2.0, y0, 0.0]]),
                pt_row(&[[x0, y0 + 2.0, 0.0], [x0 + 2.0, y0 + 2.0, 0.0]]),
            ])
        };
        add_ok(host, &wall(0.0, 0.0));
        add_ok(host, &wall(6.0, 0.0));
        add_ok(host, &wall(3.0, 6.0));
        let err = err_add(
            host,
            featureargs::KIND_FILL_SURFACE,
            json!(fill_dto("g1", 4)),
        );
        assert!(err.contains("at least 4"), "unexpected: {err}");
        add_ok(host, &fill_dto("g1", 3));
        add_ok(host, &wall(0.0, 6.0));
        add_ok(host, &fill_dto("g1", 4));
        add_ok(host, &wall(-4.0, 3.0));
        add_ok(host, &fill_dto("g1", 5));
    });
}

#[test]
fn surfacing_f04_fit_surface_declines_unknown_cloud_and_invalid_dims() {
    with_part_host("FitErrors", |host| {
        let name = add_ok(host, &network_patch(0.0, 0.0))["name"]
            .as_str()
            .unwrap()
            .to_owned();
        let k = featureargs::KIND_FIT_SURFACE;
        let bad_c = json!({ "cloud": "nonexistent_cloud", "degree": 3, "nu": 4, "nv": 4 });
        assert!(err_add(host, k, bad_c).contains("nonexistent_cloud"));
        let bad_nu = json!({ "cloud": name, "degree": 3, "nu": 2, "nv": 4 });
        assert!(err_add(host, k, bad_nu).contains("degree + 1"));
        let bad_deg = json!({ "cloud": name, "degree": 0, "nu": 4, "nv": 4 });
        assert!(err_add(host, k, bad_deg).contains("1..=5"));
    });
}

fn dome_z(x: f64, y: f64) -> f64 {
    10.0 * (1.0 - ((x - 3.0) / 8.0).powi(2)) * (1.0 - ((y - 3.0) / 8.0).powi(2))
}

fn dome_wall_network(x0: f64, x1: f64, y0: f64, y1: f64) -> NetworkSurface {
    let row = |y: f64| {
        let xm = 0.5 * (x0 + x1);
        let (z0, zm, z1) = (dome_z(x0, y), dome_z(xm, y), dome_z(x1, y));
        pt_row(&[
            [x0, y, z0],
            [xm, y, 2.0 * zm - 0.5 * (z0 + z1)],
            [x1, y, z1],
        ])
    };
    net_u(vec![row(y0), row(0.5 * (y0 + y1)), row(y1)])
}

#[test]
fn surfacing_f04_fill_surface_achieves_real_adjacent_normal_continuity() {
    with_part_host("FillRealContinuity", |host| {
        let run = |cont: &str| {
            let specs = [
                (0.0, 6.0, -6.0, 0.0, [3.0, 0.0, dome_z(3.0, 0.0)]),
                (6.0, 12.0, 0.0, 6.0, [6.0, 3.0, dome_z(6.0, 3.0)]),
                (0.0, 6.0, 6.0, 12.0, [3.0, 6.0, dome_z(3.0, 6.0)]),
                (-6.0, 0.0, 0.0, 6.0, [0.0, 3.0, dome_z(0.0, 3.0)]),
            ];
            let keys: Vec<_> = specs
                .into_iter()
                .map(|(x0, x1, y0, y1, pt)| {
                    add_ok(host, &dome_wall_network(x0, x1, y0, y1));
                    (last_body_key(host), pt)
                })
                .collect();
            add_ok(host, &fill_dto(cont, 4));
            let fill_key = last_body_key(host);
            let max_ang = keys
                .iter()
                .map(|(wk, pt)| normal_angle_at_point_deg(host, wk, &fill_key, *pt))
                .fold(0.0_f64, f64::max);
            (eval_last_surface_center_z(host), max_ang)
        };
        let ((z_g0, a0), (z_g1, a1), (z_g2, a2)) = (run("g0"), run("g1"), run("g2"));
        assert!(a0 > 2.0, "G0 must break tangency on curved dome: a0={a0}");
        assert!(
            a1 < 0.5,
            "fillSurface G1 must align adjacent normals: a1={a1}"
        );
        assert!(
            a2 < 0.5,
            "fillSurface G2 must align adjacent normals: a2={a2}"
        );
        assert!(
            (z_g1 - z_g0).abs() > 0.01
                && (z_g2 - z_g1).abs() > 0.05
                && (10.0 - z_g2).abs() < (10.0 - z_g1).abs(),
            "G0/G1/G2 must converge toward dome peak 10.0: g0={z_g0}, g1={z_g1}, g2={z_g2}"
        );
    });
}

#[test]
fn surfacing_f04_boundary_patch_multi_edge_crown_guides_and_errors() {
    with_part_host("BoundaryPatchMultiEdge", |host| {
        let edges = [
            [
                [0.0, 0.0, 0.0],
                [2.0, 0.0, 1.0],
                [4.0, 0.0, 1.0],
                [6.0, 0.0, 0.0],
            ],
            [
                [6.0, 0.0, 0.0],
                [6.0, 2.0, 0.4],
                [6.0, 4.0, 0.8],
                [6.0, 6.0, 0.0],
            ],
            [
                [0.0, 6.0, 0.0],
                [2.0, 6.0, 0.2],
                [4.0, 6.0, 0.2],
                [6.0, 6.0, 0.0],
            ],
            [
                [0.0, 0.0, 0.0],
                [0.0, 2.0, 0.8],
                [0.0, 4.0, 0.4],
                [0.0, 6.0, 0.0],
            ],
        ];
        let refs: Vec<String> = edges
            .iter()
            .map(|pts| add_cv_curve_key(host, pts))
            .collect();
        let rail = add_cv_curve_key(
            host,
            &[
                [3.0, 0.0, 0.75],
                [3.0, 2.0, 3.2],
                [3.0, 4.0, 3.2],
                [3.0, 6.0, 0.15],
            ],
        );
        let mk = |cond: &str| BoundaryPatch {
            condition: cond.into(),
            edge_loop_refs: Some(refs.clone()),
            tangent_weight: 1.0,
            ..Default::default()
        };
        add_ok(host, &mk("tangent"));
        let z_base = eval_last_surface_center_z(host);
        let mut crowned = mk("");
        crowned.boundary_continuities = Some(["g1", "g0", "g1", "g0"].map(str::to_owned).to_vec());
        crowned.crown = "1.5 cm".into();
        add_ok(host, &crowned);
        assert!((eval_last_surface_center_z(host) - z_base).abs() > 0.5);
        let mut guided = mk("free");
        guided.guide_rail_refs = Some(vec![rail]);
        add_ok(host, &guided);
        assert!((eval_last_surface_center_z(host) - z_base).abs() > 1.0);
        assert!(
            err_add(host, featureargs::KIND_BOUNDARY_PATCH, json!(mk("bogus")))
                .contains("condition")
        );
        let mut bad_len = mk("");
        bad_len.boundary_continuities = Some(vec!["g1".into(), "g2".into()]);
        assert!(
            err_add(host, featureargs::KIND_BOUNDARY_PATCH, json!(bad_len))
                .contains("boundaryContinuities")
        );
    });
}
