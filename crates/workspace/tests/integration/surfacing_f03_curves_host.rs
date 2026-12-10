// SPDX-License-Identifier: GPL-2.0-only
//! Headless `WorkspaceHost` integration tests for F03 3D NURBS curves, keypoint curves,
//! section curves, and Class-A G2 blend curves (#4250).

use oblikovati_api::{client::Caller, wire::*};
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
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

fn line_nurbs(a: [f64; 3], b: [f64; 3]) -> Value {
    json!({
        "degree": 1,
        "knots": [0.0, 0.0, 1.0, 1.0],
        "controlPoints": [a, b],
        "weights": [1.0, 1.0]
    })
}

fn planar_patch() -> Value {
    json!({
        "uDegree": 1,
        "vDegree": 1,
        "uKnots": [0.0, 0.0, 1.0, 1.0],
        "vKnots": [0.0, 0.0, 1.0, 1.0],
        "cvGrid": [
            [[0.0, 0.0, 0.0], [0.0, 6.0, 0.0]],
            [[8.0, 0.0, 0.0], [8.0, 6.0, 0.0]]
        ]
    })
}

#[test]
fn surfacing_f03_curves_keypoint_blend_section_undo_and_opd_roundtrip() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = CurveGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "SurfacingF03Curves" }),
    );

    let cv = call(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "cvCurve",
            "args": {
                "name": "HoodCharacterLine",
                "degree": 3,
                "controlPoints": [
                    [0.0, 0.0, 0.0],
                    [2.0, 1.0, 0.5],
                    [4.0, 1.5, 0.8],
                    [6.0, 0.0, 1.0]
                ]
            }
        }),
    );
    assert_eq!(cv["name"], "HoodCharacterLine");

    let ep = call(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "editPointCurve",
            "args": {
                "name": "BeltlineEP",
                "degree": 3,
                "editPoints": [
                    [0.0, 3.0, 0.0],
                    [2.0, 3.2, 0.4],
                    [4.0, 3.4, 0.6],
                    [6.0, 3.0, 0.8]
                ]
            }
        }),
    );
    assert_eq!(ep["name"], "BeltlineEP");

    for (name, args) in [
        (
            "KpLine",
            json!({ "name": "KpLine", "shape": "line", "start": [0.0, 0.0, 2.0], "end": [5.0, 0.0, 2.0] }),
        ),
        (
            "KpArc",
            json!({ "name": "KpArc", "shape": "arc", "start": [3.0, 0.0, 0.0], "mid": [0.0, 3.0, 0.0], "end": [-3.0, 0.0, 0.0] }),
        ),
        (
            "KpCircle",
            json!({ "name": "KpCircle", "shape": "circle", "center": [0.0, 0.0, 1.0], "normal": [0.0, 0.0, 1.0], "radius": 2.5 }),
        ),
        (
            "KpEllipse",
            json!({ "name": "KpEllipse", "shape": "ellipse", "center": [0.0, 0.0, 2.0], "majorAxis": [4.0, 0.0, 0.0], "minorAxis": [0.0, 2.0, 0.0] }),
        ),
    ] {
        let added = call(
            &host,
            METHOD_FEATURES_ADD,
            json!({ "kind": "keypointCurve", "args": args }),
        );
        assert_eq!(added["name"], name);
    }

    let blend = call(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "blendCurve",
            "args": {
                "name": "ClassAG2Blend",
                "curveA": line_nurbs([0.0, 0.0, 0.0], [3.0, 0.0, 0.0]),
                "curveB": line_nurbs([6.0, 2.0, 0.0], [9.0, 2.0, 0.0]),
                "options": {
                    "startContinuity": "g2Curvature",
                    "endContinuity": "g2Curvature",
                    "startScale": 1.0,
                    "endScale": 1.0
                }
            }
        }),
    );
    assert_eq!(blend["name"], "ClassAG2Blend");

    let sec = call(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "sectionCurve",
            "args": {
                "name": "MidSection",
                "baseSurface": planar_patch(),
                "planeOrigin": [4.0, 0.0, 0.0],
                "planeNormal": [1.0, 0.0, 0.0]
            }
        }),
    );
    assert_eq!(sec["name"], "MidSection");

    let sec_id = sec["id"].as_u64().expect("section feature id");
    let got = call(&host, METHOD_FEATURES_GET, json!({ "id": sec_id }));
    assert_eq!(got["feature"]["name"], "MidSection");

    call(&host, METHOD_TRANSACTION_UNDO, json!({}));
    let undone_err = call_err(&host, METHOD_FEATURES_GET, json!({ "id": sec_id }));
    assert!(!undone_err.is_empty());
    call(&host, METHOD_TRANSACTION_REDO, json!({}));
    assert_eq!(
        call(&host, METHOD_FEATURES_GET, json!({ "id": sec_id }))["feature"]["name"],
        "MidSection"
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
        call(&host, METHOD_FEATURES_GET, json!({ "id": sec_id }))["feature"]["name"],
        "MidSection"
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
        json!({ "kind": "cvCurve", "args": { "controlPoints": [[0.0, 0.0, 0.0]] } }),
    );
    assert!(err_cv.contains("at least 2"), "unexpected: {err_cv}");

    let err_kp = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({ "kind": "keypointCurve", "args": { "shape": "spiral" } }),
    );
    assert!(err_kp.contains("spiral"), "unexpected: {err_kp}");
}
