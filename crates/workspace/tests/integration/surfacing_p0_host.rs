// SPDX-License-Identifier: GPL-2.0-only
//! Headless `WorkspaceHost` integration tests for Tier P0 Advanced Surfacing (`#4248` F01 &
//! `#4249` F02): construction datums + `workPlanes.flipNormal`, studio camera `view.{get,set}Camera`,
//! `workSurfaces.{list,get,rename,setVisible}`, `skin` / `surfacePrimitive` / `cvSculpt`,
//! Work-Plane-bound `symmetry.{get,set,realize}` (associative Mirror + Stitch), undo/redo,
//! `.opd` round-trip persistence, and named declines on invalid inputs.

use oblikovati_api::{
    client::Caller,
    types::{WORK_AXIS_LINE, WORK_PLANE_OFFSET},
    wire::*,
};
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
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

fn line_curve(a: [f64; 3], b: [f64; 3]) -> Value {
    json!({
        "degree": 1,
        "knots": [0.0, 0.0, 1.0, 1.0],
        "controlPoints": [a, b],
        "weights": [1.0, 1.0]
    })
}

fn planar_patch_json() -> Value {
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

fn verify_f01_construction_datums_and_camera(host: &dyn Caller, doc_id: u64) {
    let wp = call(
        host,
        METHOD_WORK_PLANES_CREATE,
        json!({ "kind": WORK_PLANE_OFFSET.0, "refs": ["origin/plane/xz"], "offset": "20 mm" }),
    );
    assert_eq!(wp["healthy"], true);
    let idx = wp["index"].as_i64().unwrap();
    let before = call(host, METHOD_WORK_PLANES_LIST, json!({}))["planes"][0]["normal"]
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
fn surfacing_p0_f01_f02_datums_skin_symmetry_cv_sculpt_undo_and_reopen() {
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

    // Author a half-hood Skin NURBS surface on the +Y half (y in [0, 4] cm) touching XZ (y = 0).
    let skin = call(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "skin",
            "args": {
                "name": "HalfHoodSkin",
                "sections": [
                    line_curve([0.0, 0.0, 0.0], [6.0, 0.0, 0.0]),
                    line_curve([0.0, 4.0, 0.5], [6.0, 4.0, 0.5])
                ]
            }
        }),
    );
    assert_eq!(skin["name"], "HalfHoodSkin");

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

    // Author a primitive plane and a CV-sculpted surface (normal CV displacement).
    let prim = call(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "surfacePrimitive",
            "args": { "name": "RefPlane", "shape": "plane", "width": 5.0, "height": 4.0 }
        }),
    );
    assert_eq!(prim["name"], "RefPlane");

    let sculpt = call(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "cvSculpt",
            "args": {
                "name": "CrownPull",
                "baseSurface": planar_patch_json(),
                "offsets": [{ "uIndex": 1, "vIndex": 1, "deltaUvn": [0.0, 0.0, 1.5] }]
            }
        }),
    );
    assert_eq!(sculpt["name"], "CrownPull");

    // Undo and redo `CrownPull`, then save and reopen `.opd`.
    let before_undo = call(&host, METHOD_BODY_LIST, json!({}))["bodies"]
        .as_array()
        .unwrap()
        .len();
    call(&host, METHOD_TRANSACTION_UNDO, json!({}));
    let after_undo = call(&host, METHOD_BODY_LIST, json!({}))["bodies"]
        .as_array()
        .unwrap()
        .len();
    assert_eq!(after_undo + 1, before_undo);
    call(&host, METHOD_TRANSACTION_REDO, json!({}));
    let after_redo = call(&host, METHOD_BODY_LIST, json!({}))["bodies"]
        .as_array()
        .unwrap()
        .len();
    assert_eq!(after_redo, before_undo);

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
    assert_eq!(reopened, before_undo);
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

    let err_skin = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({ "kind": "skin", "args": { "sections": [line_curve([0.0, 0.0, 0.0], [1.0, 0.0, 0.0])] } }),
    );
    assert!(err_skin.contains("at least 2"), "unexpected: {err_skin}");

    let err_cv = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({ "kind": "cvSculpt", "args": { "baseSurface": planar_patch_json(), "offsets": [] } }),
    );
    assert!(err_cv.contains("CV offset"), "unexpected: {err_cv}");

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
            "kind": "cvSculpt",
            "args": {
                "baseSurface": planar_patch_json(),
                "proportional": {
                    "uIndex": 0,
                    "vIndex": 0,
                    "deltaUvn": [0.0, 0.0, 1.0],
                    "radius": -2.0,
                    "falloff": "smooth"
                }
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
    let added = call(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "cvSculpt",
            "args": {
                "name": "ProportionalCrown",
                "baseSurface": planar_patch_json(),
                "proportional": {
                    "uIndex": 1,
                    "vIndex": 1,
                    "deltaUvn": [0.0, 0.0, 1.5],
                    "radius": 5.0,
                    "falloff": "smooth"
                }
            }
        }),
    );
    assert_eq!(added["name"], "ProportionalCrown");
    let bodies = call(&host, METHOD_BODY_LIST, json!({}))["bodies"]
        .as_array()
        .unwrap()
        .len();
    assert_eq!(bodies, 1);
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
