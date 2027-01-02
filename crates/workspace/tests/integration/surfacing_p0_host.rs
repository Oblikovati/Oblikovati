// SPDX-License-Identifier: GPL-2.0-only
//! Headless `WorkspaceHost` integration tests for Tier P0 Advanced Surfacing (`#4248` F01 &
//! `#4249` F02): construction datums + `workPlanes.flipNormal`, studio camera `view.{get,set}Camera`,
//! `workSurfaces.{list,get,rename,setVisible}`, canonical `networkSurface` / `freeformPlane` /
//! `cvSculpt`, Work-Plane-bound `symmetry.{get,set,realize}` (associative Mirror + Stitch),
//! undo/redo, `.opd` round-trip persistence, and named declines on invalid inputs.

use oblikovati_api::{
    client::Caller,
    types::{WORK_AXIS_LINE, WORK_PLANE_OFFSET},
    wire::{
        featureargs::{
            self, CvSculpt, CvSculptDelta, CvSculptFalloff, FreeformPlane, NetworkSurface,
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
struct SurfacingTestGuids(u64);

impl GuidSource for SurfacingTestGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("aaaa0000-0000-4000-8000-{:012x}", self.0)
            .parse()
            .unwrap())
    }
}

fn call(host: &dyn Caller, method: &str, payload: Value) -> Value {
    let raw = serde_json::to_vec(&payload).expect("encode payload");
    let reply = host
        .call(method, &raw)
        .unwrap_or_else(|err| panic!("{method} failed: {err}"));
    serde_json::from_slice(&reply).expect("decode reply")
}

fn call_err(host: &dyn Caller, method: &str, payload: Value) -> String {
    let raw = serde_json::to_vec(&payload).expect("encode payload");
    host.call(method, &raw)
        .expect_err("expected named decline")
        .to_string()
}

fn add_dto<T: featureargs::Arg + Serialize>(host: &dyn Caller, dto: &T) -> Value {
    call(
        host,
        METHOD_FEATURES_ADD,
        json!({ "kind": dto.kind(), "args": dto }),
    )
}

fn half_hood_network() -> NetworkSurface {
    let row = |y: f64, z: f64| {
        Some(vec![
            Some(vec![0.0, y, z]),
            Some(vec![2.0, y, z]),
            Some(vec![4.0, y, z]),
            Some(vec![6.0, y, z]),
        ])
    };
    NetworkSurface {
        u_curves: Some(vec![
            row(0.0, 0.0),
            row(1.3, 0.2),
            row(2.6, 0.35),
            row(4.0, 0.5),
        ]),
        v_curves: None,
        ..Default::default()
    }
}

fn verify_f01_construction_datums_and_camera(host: &dyn Caller, doc_id: u64) {
    let wp = call(
        host,
        METHOD_WORK_PLANES_CREATE,
        json!({ "kind": WORK_PLANE_OFFSET.0, "refs": ["origin/plane/xz"], "offset": "20 mm" }),
    );
    assert_eq!(wp["healthy"], true);
    let idx = wp["index"].as_i64().unwrap();
    let before = call(host, METHOD_WORK_PLANES_LIST, json!({}))["planes"][3]["normal"]
        .as_array()
        .unwrap()
        .clone();
    let flipped = call(
        host,
        METHOD_WORK_PLANES_FLIP_NORMAL,
        json!({ "index": idx }),
    );
    let after = flipped["plane"]["normal"].as_array().unwrap();
    let dot: f64 = before
        .iter()
        .zip(after.iter())
        .map(|(a, b)| a.as_f64().unwrap() * b.as_f64().unwrap())
        .sum();
    assert!(dot < -0.99, "normal should flip sign, dot={dot}");

    let pt = call(
        host,
        METHOD_WORK_POINTS_CREATE,
        json!({ "kind": "position", "at": [1.0, 2.0, 3.0] }),
    );
    assert_eq!(pt["healthy"], true);
    let ax = call(
        host,
        METHOD_WORK_AXES_CREATE,
        json!({ "kind": WORK_AXIS_LINE.0, "origin": [0.0, 0.0, 0.0], "direction": [0.0, 0.0, 1.0] }),
    );
    assert_eq!(ax["healthy"], true);

    call(
        host,
        METHOD_VIEW_SET_CAMERA,
        json!({
            "document": doc_id,
            "eye": [15.0, 12.0, 10.0],
            "target": [3.0, 2.0, 0.0],
            "up": [0.0, 0.0, 1.0],
            "fov": 0.785
        }),
    );
    let cam = call(host, METHOD_VIEW_GET_CAMERA, json!({ "document": doc_id }));
    assert!((cam["eye"][0].as_f64().unwrap() - 15.0).abs() < 1e-6);
}

#[test]
fn surfacing_p0_f01_f02_datums_network_symmetry_cv_sculpt_undo_and_reopen() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SurfacingTestGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    let created = call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "HalfHood" }),
    );
    let doc_id = created["id"].as_u64().unwrap();
    verify_f01_construction_datums_and_camera(&host, doc_id);

    // Author a half-hood NURBS surface on the +Y half via canonical `networkSurface`.
    let hood = add_dto(&host, &half_hood_network());
    assert!(hood["health"].as_str().unwrap_or_default().is_empty());

    // Inspect, rename, and toggle visibility on the created construction surface.
    let surfaces = call(&host, METHOD_WORK_SURFACES_LIST, json!({}));
    let list = surfaces["surfaces"].as_array().expect("surfaces");
    assert_eq!(list.len(), 1);
    let srf_idx = list[0]["index"].as_i64().unwrap();
    let srf_key = list[0]["ref"].as_str().unwrap().to_owned();
    let renamed = call(
        &host,
        METHOD_WORK_SURFACES_RENAME,
        json!({ "index": srf_idx, "name": "HoodOuter" }),
    );
    assert_eq!(renamed["surface"]["name"], "HoodOuter");
    let hidden = call(
        &host,
        METHOD_WORK_SURFACES_SET_VISIBLE,
        json!({ "index": srf_idx, "visible": false }),
    );
    assert_eq!(hidden["surface"]["visible"], false);
    let fetched = call(&host, METHOD_WORK_SURFACES_GET, json!({ "index": srf_idx }));
    assert_eq!(fetched["surface"]["name"], "HoodOuter");
    assert_eq!(fetched["surface"]["visible"], false);

    // Configure XZ symmetric modeling and realize an associative Mirror + Stitch.
    let sym = call(
        &host,
        METHOD_SYMMETRY_SET,
        json!({
            "enabled": true,
            "workPlaneRef": "origin/plane/xz",
            "targetBodyKeys": [srf_key],
            "centerlineContinuity": "g1",
            "showZebra": true
        }),
    );
    assert_eq!(sym["enabled"], true);
    assert_eq!(sym["workPlaneRef"], "origin/plane/xz");
    let sym_get = call(&host, METHOD_SYMMETRY_GET, json!({}));
    assert_eq!(sym_get["showZebra"], true);

    let realized = call(
        &host,
        METHOD_SYMMETRY_REALIZE,
        json!({ "stitch": true, "stitchTolerance": "0.1 mm", "name": "HoodMirror" }),
    );
    assert_eq!(realized["mirrorFeature"]["name"], "HoodMirror");
    assert!(realized["stitchFeature"].is_object());
    assert!(
        !realized["outputs"]["bodyKey"]
            .as_str()
            .unwrap_or_default()
            .is_empty()
    );

    // Author a canonical FreeformPlane and a second NetworkSurface, then CV-sculpt it in place.
    let ff = add_dto(
        &host,
        &FreeformPlane {
            size_x: "5 cm".into(),
            size_y: "4 cm".into(),
            level: 2,
            ..Default::default()
        },
    );
    assert!(ff["health"].as_str().unwrap_or_default().is_empty());

    let panel = add_dto(&host, &half_hood_network());
    let panel_id = panel["id"].as_u64().unwrap();
    let bodies = call(&host, METHOD_BODY_LIST, json!({}))["bodies"]
        .as_array()
        .unwrap()
        .clone();
    let panel_key = bodies.last().unwrap()["key"].as_str().unwrap().to_owned();

    let sculpt = add_dto(
        &host,
        &CvSculpt {
            target_feature_id: panel_id,
            target_face_key: panel_key,
            frame: "uvn".into(),
            deltas: Some(vec![CvSculptDelta {
                u: 1,
                v: 1,
                delta: [0.0, 0.0, 1.5],
                delta_expr: [String::new(), String::new(), String::new()],
                weight: None,
            }]),
            ..Default::default()
        },
    );
    let sculpt_id = sculpt["id"].as_u64().unwrap();
    assert!(sculpt["health"].as_str().unwrap_or_default().is_empty());

    // Undo and redo `CvSculpt`, then save and reopen `.opd`.
    call(&host, METHOD_TRANSACTION_UNDO, json!({}));
    assert!(!call_err(&host, METHOD_FEATURES_GET, json!({ "id": sculpt_id })).is_empty());
    call(&host, METHOD_TRANSACTION_REDO, json!({}));
    assert_eq!(
        call(&host, METHOD_FEATURES_GET, json!({ "id": sculpt_id }))["feature"]["id"],
        sculpt_id
    );

    let before_save = call(&host, METHOD_BODY_LIST, json!({}))["bodies"]
        .as_array()
        .unwrap()
        .len();
    call(
        &host,
        METHOD_DOCUMENTS_SAVE_AS,
        json!({ "newFullDocumentName": "half-hood-p0.opd" }),
    );
    call(
        &host,
        METHOD_DOCUMENTS_OPEN,
        json!({ "fullDocumentName": "half-hood-p0.opd" }),
    );
    let reopened = call(&host, METHOD_BODY_LIST, json!({}))["bodies"]
        .as_array()
        .unwrap()
        .len();
    assert_eq!(reopened, before_save);
}

#[test]
fn surfacing_p0_rejects_invalid_inputs_with_named_declines() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SurfacingTestGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "BadSurfacing" }),
    );
    let panel = add_dto(&host, &half_hood_network());
    let panel_id = panel["id"].as_u64().unwrap();
    let panel_key = call(&host, METHOD_BODY_LIST, json!({}))["bodies"][0]["key"]
        .as_str()
        .unwrap()
        .to_owned();

    let err_net = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": featureargs::KIND_NETWORK_SURFACE,
            "args": NetworkSurface {
                u_curves: Some(vec![Some(vec![Some(vec![0.0, 0.0, 0.0]), Some(vec![1.0, 0.0, 0.0])])]),
                v_curves: None, ..Default::default() }
        }),
    );
    assert!(err_net.contains("at least 2"), "unexpected: {err_net}");

    let err_cv = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": featureargs::KIND_CV_SCULPT,
            "args": CvSculpt {
                target_feature_id: panel_id,
                target_face_key: panel_key.clone(),
                deltas: Some(vec![]),
                ..Default::default()
            }
        }),
    );
    assert!(err_cv.contains("CV delta"), "unexpected: {err_cv}");

    let err_sym = call_err(
        &host,
        METHOD_SYMMETRY_SET,
        json!({ "enabled": true, "workPlaneRef": "plane/999", "centerlineContinuity": "g1" }),
    );
    assert!(
        err_sym.contains("999") || err_sym.contains("plane"),
        "unexpected: {err_sym}"
    );

    let err_cont = call_err(
        &host,
        METHOD_SYMMETRY_SET,
        json!({ "enabled": true, "workPlaneRef": "origin/plane/xz", "centerlineContinuity": "g9" }),
    );
    assert!(err_cont.contains("g9"), "unexpected: {err_cont}");

    let err_prop = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": featureargs::KIND_CV_SCULPT,
            "args": CvSculpt {
                target_feature_id: panel_id,
                target_face_key: panel_key,
                deltas: Some(vec![CvSculptDelta {
                    u: 0,
                    v: 0,
                    delta: [0.0, 0.0, 1.0],
                    delta_expr: [String::new(), String::new(), String::new()],
                    weight: None,
                }]),
                falloff: Some(Box::new(CvSculptFalloff {
                    radius: "-2 cm".into(),
                    shape: "smooth".into(),
                })),
                ..Default::default()
            }
        }),
    );
    assert!(err_prop.contains("radius"), "unexpected: {err_prop}");
}

#[test]
fn surfacing_f02_proportional_cv_sculpt_smooth_falloff_persists() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SurfacingTestGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "PropCvSculpt" }),
    );
    let panel = add_dto(&host, &half_hood_network());
    let panel_id = panel["id"].as_u64().unwrap();
    let panel_key = call(&host, METHOD_BODY_LIST, json!({}))["bodies"][0]["key"]
        .as_str()
        .unwrap()
        .to_owned();

    let added = add_dto(
        &host,
        &CvSculpt {
            target_feature_id: panel_id,
            target_face_key: panel_key,
            frame: "uvn".into(),
            deltas: Some(vec![CvSculptDelta {
                u: 1,
                v: 1,
                delta: [0.0, 0.0, 1.5],
                delta_expr: [String::new(), String::new(), String::new()],
                weight: None,
            }]),
            falloff: Some(Box::new(CvSculptFalloff {
                radius: "5 cm".into(),
                shape: "smooth".into(),
            })),
            ..Default::default()
        },
    );
    assert!(added["health"].as_str().unwrap_or_default().is_empty());
    assert_eq!(
        call(&host, METHOD_BODY_LIST, json!({}))["bodies"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    call(
        &host,
        METHOD_DOCUMENTS_SAVE_AS,
        json!({ "newFullDocumentName": "prop-cv.opd" }),
    );
    call(
        &host,
        METHOD_DOCUMENTS_OPEN,
        json!({ "fullDocumentName": "prop-cv.opd" }),
    );
    assert_eq!(
        call(&host, METHOD_BODY_LIST, json!({}))["bodies"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}
