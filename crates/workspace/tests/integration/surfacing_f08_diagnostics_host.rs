// SPDX-License-Identifier: GPL-2.0-only
//! Headless `WorkspaceHost` integration tests for F08 diagnostic shading and surface
//! differential/curvature evaluation (`inspect.setDiagnosticShading`, `body.faceEvaluate`) (#4255).

use oblikovati_api::{
    client::Caller,
    wire::{
        featureargs::{self, FreeformQuadBall},
        *,
    },
};
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde::Serialize;
use serde_json::{Value, json};

#[derive(Default)]
struct DiagGuids(u64);

impl GuidSource for DiagGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("11110000-0000-4000-8000-{:012x}", self.0)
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
fn surfacing_f08_diagnostic_shading_modes_and_curvature_eval() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = DiagGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "SurfacingF08Diagnostics" }),
    );

    let ball = add_dto(
        &host,
        &FreeformQuadBall {
            radius: "4 cm".into(),
            level: 2,
            ..Default::default()
        },
    );
    assert!(ball["health"].as_str().unwrap_or_default().is_empty());

    for (mode, expect_active) in [
        ("zebra", true),
        ("isophotes", true),
        ("gaussianCurvature", true),
        ("meanCurvature", true),
        ("draft", true),
        ("off", false),
    ] {
        let reply = call(
            &host,
            METHOD_INSPECT_SET_DIAGNOSTIC_SHADING,
            json!({ "mode": mode, "stripeCount": 12 }),
        );
        assert_eq!(reply["mode"], mode);
        assert_eq!(reply["active"], expect_active);
    }

    let curv = call(
        &host,
        METHOD_BODY_FACE_EVALUATE,
        json!({
            "bodyIndex": 0,
            "faceIndex": 0,
            "mode": "curvature"
        }),
    );
    let sample = &curv["curvature"][0];
    let gaussian = sample["gaussian"].as_f64().expect("gaussian curvature");
    let mean = sample["mean"].as_f64().expect("mean curvature");
    assert!(gaussian.is_finite(), "expected finite K, got {gaussian}");
    assert!(mean.is_finite(), "expected finite H, got {mean}");

    let pt = call(
        &host,
        METHOD_BODY_FACE_EVALUATE,
        json!({ "bodyIndex": 0, "faceIndex": 0, "mode": "pointAtParam" }),
    );
    let p = pt["points"].as_array().expect("canonical points");
    let r = (p[0].as_f64().unwrap().powi(2)
        + p[1].as_f64().unwrap().powi(2)
        + p[2].as_f64().unwrap().powi(2))
    .sqrt();
    assert!(r > 1.0 && r < 8.0, "expected point on quadball, got r={r}");
}

#[test]
fn surfacing_f08_declines_invalid_shading_mode_and_negative_stripes() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = DiagGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "BadF08" }),
    );
    let err_mode = call_err(
        &host,
        METHOD_INSPECT_SET_DIAGNOSTIC_SHADING,
        json!({ "mode": "neonRainbow" }),
    );
    assert!(err_mode.contains("neonRainbow"), "unexpected: {err_mode}");

    let err_stripes = call_err(
        &host,
        METHOD_INSPECT_SET_DIAGNOSTIC_SHADING,
        json!({ "mode": "zebra", "stripeCount": -3 }),
    );
    assert!(
        err_stripes.contains("stripeCount"),
        "unexpected: {err_stripes}"
    );
}
