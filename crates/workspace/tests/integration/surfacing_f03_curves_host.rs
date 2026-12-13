// SPDX-License-Identifier: GPL-2.0-only
//! Headless `WorkspaceHost` integration tests for canonical F03 3D NURBS curves
//! (`cvCurve`, `editPointCurve`, `blendCurve`) (#4250).

use oblikovati_api::{
    client::Caller,
    wire::{
        featureargs::{
            self, BlendCurve, CurveEndpointSnap, CvCurve, EditPointCurve, SurfacingEntityRef,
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
struct CurveGuids(u64);

impl GuidSource for CurveGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("bbbb0000-0000-4000-8000-{:012x}", self.0)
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

fn add_dto_err<T: featureargs::Arg + Serialize>(host: &dyn Caller, dto: &T) -> String {
    call_err(
        host,
        METHOD_FEATURES_ADD,
        json!({ "kind": dto.kind(), "args": dto }),
    )
}

fn pts_opt(pts: &[[f64; 3]]) -> Option<Vec<Option<Vec<f64>>>> {
    Some(pts.iter().map(|p| Some(p.to_vec())).collect())
}

fn entity_ref(host: &dyn Caller, feat: &Value, body_idx: usize) -> SurfacingEntityRef {
    let key = call(host, METHOD_BODY_LIST, json!({}))["bodies"][body_idx]["key"]
        .as_str()
        .unwrap()
        .to_owned();
    SurfacingEntityRef {
        feature_id: feat["id"].as_u64().unwrap(),
        reference_key: key,
        ..Default::default()
    }
}

fn snap_at(
    target: SurfacingEntityRef,
    continuity: &str,
    at: &str,
) -> Option<Box<CurveEndpointSnap>> {
    Some(Box::new(CurveEndpointSnap {
        target,
        continuity: continuity.into(),
        at: at.into(),
        scale: "1.0".into(),
        ..Default::default()
    }))
}

fn eval_edge_vec(
    host: &dyn Caller,
    idx: usize,
    mode: &str,
    inputs: &[f64],
    field: &str,
) -> [f64; 3] {
    let res = call(
        host,
        METHOD_BODY_EDGE_EVALUATE,
        json!({ "bodyIndex": idx, "edgeKey": "", "mode": mode, "inputs": inputs }),
    );
    let vals = res[field].as_array().expect(field);
    std::array::from_fn(|i| vals[i].as_f64().unwrap())
}

fn eval_edge_point(host: &dyn Caller, idx: usize, param: f64) -> [f64; 3] {
    eval_edge_vec(host, idx, EDGE_EVAL_POINT, &[param], "points")
}

fn eval_edge_tangent(host: &dyn Caller, idx: usize, param: f64) -> [f64; 3] {
    let v = eval_edge_vec(host, idx, EDGE_EVAL_TANGENT, &[param], "tangents");
    let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    [v[0] / n, v[1] / n, v[2] / n]
}

fn closest_edge_point(host: &dyn Caller, idx: usize, pt: [f64; 3]) -> [f64; 3] {
    eval_edge_vec(host, idx, EDGE_EVAL_CLOSEST_POINT, &pt, "points")
}

fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

fn assert_g1_start_matches_end(host: &dyn Caller, child: usize, parent: usize) {
    let p0 = eval_edge_point(host, child, 0.0);
    let pe = eval_edge_point(host, parent, 1.0);
    let t0 = eval_edge_tangent(host, child, 0.0);
    let te = eval_edge_tangent(host, parent, 1.0);
    assert!(dist3(p0, pe) < 1e-6, "body {child} p0={p0:?} vs {pe:?}");
    assert!(dist3(t0, te) < 1e-5, "body {child} t0={t0:?} vs {te:?}");
}

fn with_part_host(name: &str, body: impl FnOnce(&dyn Caller)) {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = CurveGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": name }),
    );
    body(&host);
}

fn add_cv(host: &dyn Caller, degree: i64, pts: &[[f64; 3]]) -> Value {
    add_dto(
        host,
        &CvCurve {
            degree,
            points: pts_opt(pts),
            ..Default::default()
        },
    )
}

fn add_cv_param(host: &dyn Caller, pts: &[[f64; 3]], param: &str) -> Value {
    let mut dto = CvCurve {
        degree: 3,
        points: pts_opt(pts),
        ..Default::default()
    };
    dto.parametrization = param.into();
    add_dto(host, &dto)
}

fn add_ep(host: &dyn Caller, degree: i64, pts: &[[f64; 3]]) -> Value {
    add_dto(
        host,
        &EditPointCurve {
            degree,
            points: pts_opt(pts),
            ..Default::default()
        },
    )
}

fn parent_a_pts() -> [[f64; 3]; 4] {
    [
        [-6.0, 0.0, 0.0],
        [-4.0, 1.5, 0.0],
        [-2.0, 1.5, 0.0],
        [0.0, 0.5, 0.0],
    ]
}

fn parent_b_pts() -> [[f64; 3]; 4] {
    [
        [6.0, 0.0, 0.0],
        [8.0, 1.0, 0.0],
        [10.0, 1.0, 0.0],
        [12.0, 0.0, 0.0],
    ]
}

#[test]
fn surfacing_f03_curves_cv_edit_point_blend_undo_and_opd_roundtrip() {
    with_part_host("SurfacingF03Curves", |host| {
        let cv = add_cv(
            host,
            3,
            &[
                [0.0, 0.0, 0.0],
                [2.0, 1.0, 0.5],
                [4.0, 1.5, 0.8],
                [6.0, 0.0, 1.0],
            ],
        );
        let ep = add_ep(
            host,
            3,
            &[
                [9.0, 3.0, 0.0],
                [11.0, 3.2, 0.4],
                [13.0, 3.4, 0.6],
                [15.0, 3.0, 0.8],
            ],
        );
        let blend = add_dto(
            host,
            &BlendCurve {
                curve_a: entity_ref(host, &cv, 0),
                curve_b: entity_ref(host, &ep, 1),
                continuity_a: "g2".into(),
                continuity_b: "g2".into(),
                scale_a: "1.0".into(),
                scale_b: "1.0".into(),
                ..Default::default()
            },
        );
        let id = blend["id"].as_u64().expect("blend feature id");
        let get = |h: &dyn Caller| {
            call(h, METHOD_FEATURES_GET, json!({ "id": id }))["feature"]["id"].clone()
        };
        assert_eq!(get(host), id);
        call(host, METHOD_TRANSACTION_UNDO, json!({}));
        assert!(!call_err(host, METHOD_FEATURES_GET, json!({ "id": id })).is_empty());
        call(host, METHOD_TRANSACTION_REDO, json!({}));
        assert_eq!(get(host), id);
        call(
            host,
            METHOD_DOCUMENTS_SAVE_AS,
            json!({ "newFullDocumentName": "f03-curves.opd" }),
        );
        call(
            host,
            METHOD_DOCUMENTS_OPEN,
            json!({ "fullDocumentName": "f03-curves.opd" }),
        );
        assert_eq!(get(host), id);
    });
}

#[test]
fn surfacing_f03_curves_decline_invalid_inputs_cleanly() {
    with_part_host("BadF03", |host| {
        let bad_cv = CvCurve {
            degree: 3,
            points: pts_opt(&[[0.0; 3]]),
            ..Default::default()
        };
        assert!(add_dto_err(host, &bad_cv).contains("at least 2"));
        let bad_blend = BlendCurve {
            continuity_a: "g2".into(),
            continuity_b: "g2".into(),
            ..Default::default()
        };
        assert!(add_dto_err(host, &bad_blend).contains("curveA"));
        let bad_param = EditPointCurve {
            degree: 3,
            points: pts_opt(&[[0.0; 3], [1.0, 1.0, 0.0]]),
            parametrization: "invalidMode".into(),
            ..Default::default()
        };
        assert!(add_dto_err(host, &bad_param).contains("uniform, chord, or centripetal"));
    });
}

fn add_param_ep_scalar(host: &dyn Caller, mode: &str) -> f64 {
    let dto = EditPointCurve {
        degree: 3,
        points: pts_opt(&[[0.0; 3], [0.5, 1.5, 0.2], [5.0, 2.0, 0.9], [6.0, 0.0, 0.0]]),
        parametrization: mode.into(),
        ..Default::default()
    };
    let id = add_dto(host, &dto)["id"].as_u64().unwrap();
    call(host, METHOD_FEATURES_GET, json!({ "id": id }))["feature"]["scalars"][0]["value"]
        .as_f64()
        .unwrap()
}

#[test]
fn surfacing_f03_edit_point_parametrizations_produce_distinct_curves() {
    with_part_host("F03Param", |host| {
        let (uni, chd, cen) = (
            add_param_ep_scalar(host, "uniform"),
            add_param_ep_scalar(host, "chord"),
            add_param_ep_scalar(host, "centripetal"),
        );
        assert!((uni - chd).abs() > 1e-4, "uni={uni} chd={chd}");
        assert!((chd - cen).abs() > 1e-4, "chd={chd} cen={cen}");
    });
}

#[test]
fn surfacing_f03_cv_curve_parametrization_progressive_degree_and_snaps() {
    with_part_host("F03CvOpts", |host| {
        let pts5 = [
            [0.0, 0.0, 0.0],
            [0.5, 1.5, 0.0],
            [5.0, 2.0, 0.5],
            [6.0, 0.5, 0.2],
            [12.0, 2.0, 0.0],
        ];
        add_cv_param(host, &pts5, "uniform");
        add_cv_param(host, &pts5, "chord");
        assert!(dist3(eval_edge_point(host, 0, 0.5), eval_edge_point(host, 1, 0.5)) > 1e-2);

        let seg = [[0.0, 0.0, 0.0], [3.0, 0.0, 0.0]];
        add_dto(
            host,
            &CvCurve {
                degree: 3,
                points: pts_opt(&seg),
                progressive_degree: true,
                ..Default::default()
            },
        );
        let err_np = add_dto_err(
            host,
            &CvCurve {
                degree: 3,
                points: pts_opt(&seg),
                ..Default::default()
            },
        );
        assert!(err_np.contains("control points"), "{err_np}");
        let err_bad = add_dto_err(
            host,
            &CvCurve {
                degree: 1,
                points: pts_opt(&seg),
                parametrization: "bogus".into(),
                ..Default::default()
            },
        );
        assert!(err_bad.contains("parametrization"), "{err_bad}");

        let pa = add_cv(host, 3, &parent_a_pts());
        let pb = add_cv(host, 3, &parent_b_pts());
        add_dto(
            host,
            &CvCurve {
                degree: 3,
                points: pts_opt(&[
                    [0.5, 0.0, 0.0],
                    [2.0, 2.0, 0.0],
                    [4.0, 2.0, 0.0],
                    [5.5, 0.5, 0.0],
                ]),
                start_snap: snap_at(entity_ref(host, &pa, 3), "g1", "end"),
                end_snap: snap_at(entity_ref(host, &pb, 4), "g0", "start"),
                ..Default::default()
            },
        );
        assert_g1_start_matches_end(host, 5, 3);
        assert!(dist3(eval_edge_point(host, 5, 1.0), eval_edge_point(host, 4, 0.0)) < 1e-6);
    });
}

#[test]
fn surfacing_f03_edit_point_rational_knots_and_snaps() {
    with_part_host("F03EpRational", |host| {
        let target_pts = [
            [0.0, 0.0, 0.0],
            [1.0, 2.0, 0.5],
            [3.0, 1.0, -0.3],
            [4.5, 0.2, 0.4],
        ];
        add_dto(
            host,
            &EditPointCurve {
                degree: 3,
                points: pts_opt(&target_pts),
                weights: Some(vec![1.0, 3.0, 2.0, 1.0]),
                knots: Some(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0]),
                ..Default::default()
            },
        );
        for pt in target_pts {
            let got = closest_edge_point(host, 0, pt);
            assert!(dist3(got, pt) < 1e-4, "missed {pt:?}, closest {got:?}");
        }

        let parent = add_cv(host, 3, &parent_a_pts());
        let interior = [2.0, 1.2, 0.3];
        add_dto(
            host,
            &EditPointCurve {
                degree: 3,
                points: pts_opt(&[[0.5, 0.0, 0.0], interior, [5.0, 0.0, 0.0]]),
                start_snap: snap_at(entity_ref(host, &parent, 1), "g1", "end"),
                ..Default::default()
            },
        );
        assert_g1_start_matches_end(host, 2, 1);
        assert!(dist3(closest_edge_point(host, 2, interior), interior) < 1e-4);
    });
}

#[test]
fn surfacing_f03_blend_curve_param_mode_and_validation() {
    with_part_host("F03BlendParam", |host| {
        let a = add_cv(host, 3, &parent_a_pts());
        let b = add_cv(host, 3, &parent_b_pts());
        let base = BlendCurve {
            curve_a: entity_ref(host, &a, 0),
            curve_b: entity_ref(host, &b, 1),
            continuity_a: "g2".into(),
            continuity_b: "g2".into(),
            ..Default::default()
        };
        let mid = BlendCurve {
            at_a: "param".into(),
            at_b: "param".into(),
            ta: Some(Box::new(0.5)),
            tb: Some(Box::new(0.5)),
            ..base.clone()
        };
        add_dto(host, &mid);
        assert!(dist3(eval_edge_point(host, 2, 0.0), eval_edge_point(host, 0, 0.5)) < 1e-6);
        assert!(dist3(eval_edge_point(host, 2, 1.0), eval_edge_point(host, 1, 0.5)) < 1e-6);
        assert!(
            add_dto_err(
                host,
                &BlendCurve {
                    at_a: "param".into(),
                    ..base.clone()
                }
            )
            .contains("tA")
        );
        let bad = BlendCurve {
            at_b: "param".into(),
            tb: Some(Box::new(1.5)),
            ..base
        };
        assert!(add_dto_err(host, &bad).contains("tB"));
    });
}

#[test]
fn surfacing_f03_snapped_cv_and_ep_curves_recompute_associatively_on_parent_edit() {
    with_part_host("F03AssocSnap", |host| {
        let parent = add_cv(host, 1, &[[0.0, 0.0, 0.0], [4.0, 0.0, 0.0]]);
        let pref = entity_ref(host, &parent, 0);
        let cv_pts = [
            [4.0, 0.0, 0.0],
            [6.0, 1.0, 0.0],
            [8.0, 1.0, 0.0],
            [10.0, 0.0, 0.0],
        ];
        let ep_pts = [[4.0, 0.0, 0.0], [7.0, 1.5, 0.0], [10.0, 0.0, 0.0]];
        add_dto(
            host,
            &CvCurve {
                degree: 3,
                points: pts_opt(&cv_pts),
                start_snap: snap_at(pref.clone(), "g1", "end"),
                ..Default::default()
            },
        );
        add_dto(
            host,
            &EditPointCurve {
                degree: 3,
                points: pts_opt(&ep_pts),
                start_snap: snap_at(pref, "g1", "end"),
                ..Default::default()
            },
        );
        assert!(dist3(eval_edge_point(host, 1, 0.0), [4.0, 0.0, 0.0]) < 1e-6);
        assert!(dist3(eval_edge_point(host, 2, 0.0), [4.0, 0.0, 0.0]) < 1e-6);

        let edit = json!({ "id": parent["id"], "scalars": [{ "index": 0, "value": "3.0" }] });
        call(host, METHOD_FEATURES_EDIT, edit);
        let moved_end = eval_edge_point(host, 0, 1.0);
        assert!(
            dist3(moved_end, [4.0, 0.0, 3.0]) < 1e-6,
            "parent end={moved_end:?}"
        );
        assert_g1_start_matches_end(host, 1, 0);
        assert_g1_start_matches_end(host, 2, 0);
    });
}
