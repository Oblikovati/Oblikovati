// SPDX-License-Identifier: GPL-2.0-only
//! Headless `WorkspaceHost` integration tests for canonical F03 3D NURBS curves
//! (`cvCurve`, `editPointCurve`, `blendCurve`) (#4250).

use oblikovati_api::{
    client::Caller,
    wire::{
        featureargs::{self, BlendCurve, CvCurve, EditPointCurve, SurfacingEntityRef},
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

#[test]
fn surfacing_f03_curves_cv_edit_point_blend_undo_and_opd_roundtrip() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = CurveGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "SurfacingF03Curves" }),
    );

    let cv = add_dto(
        &host,
        &CvCurve {
            degree: 3,
            points: Some(vec![
                Some(vec![0.0, 0.0, 0.0]),
                Some(vec![2.0, 1.0, 0.5]),
                Some(vec![4.0, 1.5, 0.8]),
                Some(vec![6.0, 0.0, 1.0]),
            ]),
            ..Default::default()
        },
    );
    let cv_id = cv["id"].as_u64().unwrap();
    let cv_key = call(&host, METHOD_BODY_LIST, json!({}))["bodies"][0]["key"]
        .as_str()
        .unwrap()
        .to_owned();

    let ep = add_dto(
        &host,
        &EditPointCurve {
            degree: 3,
            points: Some(vec![
                Some(vec![9.0, 3.0, 0.0]),
                Some(vec![11.0, 3.2, 0.4]),
                Some(vec![13.0, 3.4, 0.6]),
                Some(vec![15.0, 3.0, 0.8]),
            ]),
            ..Default::default()
        },
    );
    let ep_id = ep["id"].as_u64().unwrap();
    let ep_key = call(&host, METHOD_BODY_LIST, json!({}))["bodies"][1]["key"]
        .as_str()
        .unwrap()
        .to_owned();

    let blend = add_dto(
        &host,
        &BlendCurve {
            curve_a: SurfacingEntityRef {
                feature_id: cv_id,
                reference_key: cv_key,
                ..Default::default()
            },
            curve_b: SurfacingEntityRef {
                feature_id: ep_id,
                reference_key: ep_key,
                ..Default::default()
            },
            continuity_a: "g2".into(),
            continuity_b: "g2".into(),
            scale_a: "1.0".into(),
            scale_b: "1.0".into(),
            ..Default::default()
        },
    );
    let blend_id = blend["id"].as_u64().expect("blend feature id");
    assert_eq!(
        call(&host, METHOD_FEATURES_GET, json!({ "id": blend_id }))["feature"]["id"],
        blend_id
    );

    call(&host, METHOD_TRANSACTION_UNDO, json!({}));
    assert!(!call_err(&host, METHOD_FEATURES_GET, json!({ "id": blend_id })).is_empty());
    call(&host, METHOD_TRANSACTION_REDO, json!({}));
    assert_eq!(
        call(&host, METHOD_FEATURES_GET, json!({ "id": blend_id }))["feature"]["id"],
        blend_id
    );

    call(
        &host,
        METHOD_DOCUMENTS_SAVE_AS,
        json!({ "newFullDocumentName": "f03-curves.opd" }),
    );
    call(
        &host,
        METHOD_DOCUMENTS_OPEN,
        json!({ "fullDocumentName": "f03-curves.opd" }),
    );
    assert_eq!(
        call(&host, METHOD_FEATURES_GET, json!({ "id": blend_id }))["feature"]["id"],
        blend_id
    );
}

#[test]
fn surfacing_f03_curves_decline_invalid_inputs_cleanly() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = CurveGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "BadF03" }),
    );

    let err_cv = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": featureargs::KIND_CV_CURVE,
            "args": CvCurve {
                degree: 3,
                points: Some(vec![Some(vec![0.0, 0.0, 0.0])]),
                ..Default::default()
            }
        }),
    );
    assert!(err_cv.contains("at least 2"), "unexpected: {err_cv}");

    let err_blend = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": featureargs::KIND_BLEND_CURVE,
            "args": BlendCurve {
                continuity_a: "g2".into(),
                continuity_b: "g2".into(),
                ..Default::default()
            }
        }),
    );
    assert!(err_blend.contains("curveA"), "unexpected: {err_blend}");

    let err_param = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": featureargs::KIND_EDIT_POINT_CURVE,
            "args": EditPointCurve {
                degree: 3,
                points: Some(vec![Some(vec![0.0, 0.0, 0.0]), Some(vec![1.0, 1.0, 0.0])]),
                parametrization: "invalidMode".into(),
                ..Default::default()
            }
        }),
    );
    assert!(
        err_param.contains("uniform, chord, or centripetal"),
        "unexpected: {err_param}"
    );
}

fn add_param_ep_scalar(host: &dyn Caller, mode: &str) -> f64 {
    let pts = Some(vec![
        Some(vec![0.0, 0.0, 0.0]),
        Some(vec![0.5, 1.5, 0.2]),
        Some(vec![5.0, 2.0, 0.9]),
        Some(vec![6.0, 0.0, 0.0]),
    ]);
    let dto = EditPointCurve {
        degree: 3,
        points: pts,
        parametrization: mode.into(),
        ..Default::default()
    };
    let id = add_dto(host, &dto)["id"].as_u64().unwrap();
    let detail = call(host, METHOD_FEATURES_GET, json!({ "id": id }));
    detail["feature"]["scalars"][0]["value"].as_f64().unwrap()
}

#[test]
fn surfacing_f03_edit_point_parametrizations_produce_distinct_curves() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = CurveGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "F03Param" }),
    );
    let uni = add_param_ep_scalar(&host, "uniform");
    let chd = add_param_ep_scalar(&host, "chord");
    let cen = add_param_ep_scalar(&host, "centripetal");
    assert!((uni - chd).abs() > 1e-4, "uni={uni} chd={chd}");
    assert!((chd - cen).abs() > 1e-4, "chd={chd} cen={cen}");
}
