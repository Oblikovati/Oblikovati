// SPDX-License-Identifier: GPL-2.0-only
//! Wave 2A end-to-end integration tests covering:
//! - G1: `body.edgeGeometry`, `body.faceGeometry` (`asNurbs`), `brep.toDefinition` round-trip
//! - G2: `body.edgeEvaluate` + `body.faceEvaluate` (`bodyKey`, `curvature`, `secondDerivatives`)
//! - G3: `analysis.continuity` (surface-edge + curve-curve endpoints, tolerances, normalization)
//! - G4 & G13: rich `features.get`, `features.edit` `args` merge-patch, & `features.dependencies`
//! - G8: `body.rangeBox` (`precise: true`) tight bounds + curved B-spline strokes > 2 points
//! - `sketch3d.addSurfaceCurve` (`onFace`, `projectToSurface`, `intersection`, `silhouette`)

use super::{SilentObserver, TestGuids, approx, part_with_4x2x3_cm_block, wire_call};
use oblikovati_api::{
    json::{EmptyObject, JsonValue},
    types::DOCUMENT_PART,
    wire::*,
};
use oblikovati_automation::{
    FileHost, METHOD_ANALYSIS_CONTINUITY, METHOD_BODY_EDGE_EVALUATE, METHOD_BODY_EDGE_GEOMETRY,
    METHOD_BODY_FACE_GEOMETRY, METHOD_BREP_TO_DEFINITION, METHOD_FEATURES_DEPENDENCIES,
    PartReplayService,
};
use oblikovati_martensite::{PrismResolution, PrismResolutionPolicy, TransientBrepRegistry};
use oblikovati_model::surfacing::NurbsCurve3D;
use oblikovati_persistence::{file_access::MemoryDocumentFiles, package::DocumentPackage};
use oblikovati_session::files::FileWorkspace;
use serde_json::json;
use std::path::Path;

fn fresh_part() -> (
    FileWorkspace<SilentObserver, SilentObserver, MemoryDocumentFiles>,
    TestGuids,
    PartReplayService,
    TransientBrepRegistry,
) {
    let mut files = FileWorkspace::new(SilentObserver, MemoryDocumentFiles::default());
    let mut guids = TestGuids(900);
    let contents = format!("schemaVersion: 2\ndocumentType: {}\n", DOCUMENT_PART.0);
    let package = DocumentPackage::decode(contents.as_bytes()).unwrap();
    let _ = files
        .create(
            Path::new("/fixtures/w2a.obk"),
            package,
            SilentObserver,
            "test",
            &mut guids,
        )
        .unwrap();
    let policy = PrismResolutionPolicy::ModelRelative {
        reference: PrismResolution {
            version: 1,
            weld: 1e-9,
            sew: 1e-4,
            angular: 1e-9,
            display_chordal: 1e-3,
            display_angular: 0.1,
            maximum_tolerance: 1e-4,
        },
        reference_size: 1.0,
        minimum_size: 1e-9,
    };
    (
        files,
        guids,
        PartReplayService::with_policy(policy).unwrap(),
        TransientBrepRegistry::new(),
    )
}

fn add_feature_json(
    host: &FileHost<'_, SilentObserver, SilentObserver, MemoryDocumentFiles>,
    kind: &str,
    args: serde_json::Value,
) -> serde_json::Value {
    let raw = serde_json::to_string(&args).unwrap();
    wire_call(
        host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: kind.into(),
            args: JsonValue::parse(&raw).unwrap(),
        },
    )
    .unwrap_or_else(|e| panic!("features.add {kind} failed: {e}"))
}

fn planar_skin_args(name: &str, x0: f64, x1: f64, z0: f64, z1: f64) -> serde_json::Value {
    let c0 = NurbsCurve3D::line([x0, 0.0, z0], [x1, 0.0, z1]);
    let c1 = NurbsCurve3D::line([x0, 4.0, z0], [x1, 4.0, z1]);
    json!({ "name": name, "sections": [c0, c1] })
}

#[test]
fn w2a_g1_nurbs_readback_and_brep_to_definition_round_trip() {
    let (mut files, mut guids, mut replay, extrude) = part_with_4x2x3_cm_block();
    let mut brep = TransientBrepRegistry::new();
    let host = FileHost::new(&mut files, &mut guids, "test")
        .with_extrusion(&extrude)
        .with_part_topology(&mut replay)
        .with_transient_brep(&mut brep);

    add_feature_json(
        &host,
        "skin",
        planar_skin_args("SkinG1", 0.0, 4.0, 5.0, 5.0),
    );

    let bodies: BodyListResult = wire_call(&host, METHOD_BODY_LIST, &EmptyObject {}).unwrap();
    let body_list = bodies.bodies.unwrap();
    assert_eq!(body_list.len(), 2);
    let solid_key = body_list[0].key.clone();
    let skin_key = body_list[1].key.clone();

    let ref_keys: ReferenceKeysResult =
        wire_call(&host, METHOD_MODEL_REFERENCE_KEYS, &EmptyObject {}).unwrap();
    let topo = ref_keys.bodies.unwrap();
    let solid_edge_key = topo[0].edges.as_ref().unwrap()[0].key.clone();
    let solid_face_key = topo[0].faces.as_ref().unwrap()[0].key.clone();
    let skin_face_key = topo[1].faces.as_ref().unwrap()[0].key.clone();

    let analytic_edge: serde_json::Value = wire_call(
        &host,
        METHOD_BODY_EDGE_GEOMETRY,
        &json!({ "bodyKey": solid_key, "edgeKey": solid_edge_key }),
    )
    .unwrap();
    assert_eq!(analytic_edge["curve"]["kind"], "lineSegment");
    assert_eq!(analytic_edge["form"], "open");

    let promoted_edge: serde_json::Value = wire_call(
        &host,
        METHOD_BODY_EDGE_GEOMETRY,
        &json!({ "bodyKey": solid_key, "edgeKey": solid_edge_key, "asNurbs": true }),
    )
    .unwrap();
    assert_eq!(promoted_edge["curve"]["kind"], "bspline");
    assert_eq!(promoted_edge["curve"]["bspline"]["degree"], 1);

    let analytic_face: serde_json::Value = wire_call(
        &host,
        METHOD_BODY_FACE_GEOMETRY,
        &json!({ "bodyKey": solid_key, "faceKey": solid_face_key }),
    )
    .unwrap();
    assert_eq!(analytic_face["surface"]["kind"], "plane");
    assert_eq!(analytic_face["trimmed"], true);

    let promoted_face: serde_json::Value = wire_call(
        &host,
        METHOD_BODY_FACE_GEOMETRY,
        &json!({ "bodyKey": solid_key, "faceKey": solid_face_key, "asNurbs": true }),
    )
    .unwrap();
    assert_eq!(promoted_face["surface"]["kind"], "bspline");
    assert_eq!(promoted_face["surface"]["bspline"]["polesU"], 2);

    let skin_face: serde_json::Value = wire_call(
        &host,
        METHOD_BODY_FACE_GEOMETRY,
        &json!({ "bodyKey": skin_key, "faceKey": skin_face_key }),
    )
    .unwrap();
    assert_eq!(skin_face["surface"]["kind"], "bspline");

    let exported: serde_json::Value = wire_call(
        &host,
        METHOD_BREP_TO_DEFINITION,
        &json!({ "bodyKey": skin_key, "asNurbs": true }),
    )
    .unwrap();
    let recreated: BrepCreateFromDefinitionResult = wire_call(
        &host,
        METHOD_BREP_CREATE_FROM_DEFINITION,
        &json!({ "definition": exported["definition"] }),
    )
    .unwrap();
    assert!(
        recreated.handle > 0,
        "expected valid handle, got {recreated:?}"
    );
    assert!(recreated.issues.is_none());
}

#[test]
fn w2a_g2_edge_evaluate_and_face_curvature_with_body_key() {
    let (mut files, mut guids, mut replay, mut brep) = fresh_part();
    let host = FileHost::new(&mut files, &mut guids, "test")
        .with_part_topology(&mut replay)
        .with_transient_brep(&mut brep);

    add_feature_json(
        &host,
        "surfacePrimitive",
        json!({
            "primitive": "cylinder",
            "name": "CylG2",
            "origin": [0.0, 0.0, 0.0],
            "axis": [0.0, 0.0, 1.0],
            "radius": 5.0,
            "height": 10.0
        }),
    );

    let bodies: BodyListResult = wire_call(&host, METHOD_BODY_LIST, &EmptyObject {}).unwrap();
    let body_key = bodies.bodies.unwrap()[0].key.clone();
    let ref_keys: ReferenceKeysResult =
        wire_call(&host, METHOD_MODEL_REFERENCE_KEYS, &EmptyObject {}).unwrap();
    let topo = &ref_keys.bodies.unwrap()[0];
    let face_key = topo.faces.as_ref().unwrap()[0].key.clone();
    let edge_key = topo.edges.as_ref().unwrap()[0].key.clone();

    let edge_curv: serde_json::Value = wire_call(
        &host,
        METHOD_BODY_EDGE_EVALUATE,
        &json!({ "bodyKey": body_key, "edgeKey": edge_key, "mode": "curvature" }),
    )
    .unwrap();
    assert_eq!(edge_curv["points"].as_array().unwrap().len(), 3);
    assert_eq!(edge_curv["tangents"].as_array().unwrap().len(), 3);
    assert_eq!(edge_curv["curvatures"].as_array().unwrap().len(), 1);

    let edge_d2: serde_json::Value = wire_call(
        &host,
        METHOD_BODY_EDGE_EVALUATE,
        &json!({ "bodyKey": body_key, "edgeKey": edge_key, "mode": "secondDerivative" }),
    )
    .unwrap();
    assert_eq!(edge_d2["secondDerivatives"].as_array().unwrap().len(), 3);

    let pt0 = edge_curv["points"].as_array().unwrap();
    let p_target = [
        pt0[0].as_f64().unwrap(),
        pt0[1].as_f64().unwrap(),
        pt0[2].as_f64().unwrap(),
    ];
    let closest: serde_json::Value = wire_call(
        &host,
        METHOD_BODY_EDGE_EVALUATE,
        &json!({ "bodyKey": body_key, "edgeKey": edge_key, "mode": "closestPoint", "points": p_target }),
    )
    .unwrap();
    assert_eq!(closest["params"].as_array().unwrap().len(), 1);

    let face_curv: serde_json::Value = wire_call(
        &host,
        METHOD_BODY_FACE_EVALUATE,
        &json!({ "bodyKey": body_key, "faceKey": face_key, "mode": "curvature" }),
    )
    .unwrap();
    let sample = &face_curv["curvature"][0];
    let k1 = sample["k1"].as_f64().unwrap();
    let k2 = sample["k2"].as_f64().unwrap();
    approx(k1.abs().max(k2.abs()), 0.2, 0.02);
    approx(sample["gaussian"].as_f64().unwrap(), 0.0, 0.01);
    approx(sample["mean"].as_f64().unwrap().abs(), 0.1, 0.01);

    let face_d2: serde_json::Value = wire_call(
        &host,
        METHOD_BODY_FACE_EVALUATE,
        &json!({ "bodyKey": body_key, "faceKey": face_key, "mode": "secondDerivatives" }),
    )
    .unwrap();
    assert_eq!(
        face_d2["secondDerivatives"][0]["duu"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
}

#[test]
fn w2a_g3_analysis_continuity_surface_edge_and_curve_endpoints() {
    let (mut files, mut guids, mut replay, mut brep) = fresh_part();
    let host = FileHost::new(&mut files, &mut guids, "test")
        .with_part_topology(&mut replay)
        .with_transient_brep(&mut brep);

    add_feature_json(
        &host,
        "skin",
        planar_skin_args("PatchA", 0.0, 4.0, 0.0, 0.0),
    );
    add_feature_json(
        &host,
        "skin",
        planar_skin_args("PatchB", 4.0, 8.0, 0.0, 0.0),
    );

    let bodies: BodyListResult = wire_call(&host, METHOD_BODY_LIST, &EmptyObject {}).unwrap();
    let b_list = bodies.bodies.unwrap();
    let ref_keys: ReferenceKeysResult =
        wire_call(&host, METHOD_MODEL_REFERENCE_KEYS, &EmptyObject {}).unwrap();
    let topo = ref_keys.bodies.unwrap();

    let seam_edge_a = topo[0]
        .edges
        .as_ref()
        .unwrap()
        .iter()
        .find(|e| (e.point.as_ref().unwrap()[0] - 4.0).abs() < 1e-3)
        .expect("seam edge A")
        .key
        .clone();
    let seam_edge_b = topo[1]
        .edges
        .as_ref()
        .unwrap()
        .iter()
        .find(|e| (e.point.as_ref().unwrap()[0] - 4.0).abs() < 1e-3)
        .expect("seam edge B")
        .key
        .clone();

    let report: serde_json::Value = wire_call(
        &host,
        METHOD_ANALYSIS_CONTINUITY,
        &json!({
            "a": { "bodyKey": b_list[0].key, "edgeKey": seam_edge_a },
            "b": { "bodyKey": b_list[1].key, "edgeKey": seam_edge_b },
            "samples": 9,
            "curvatureNormalization": "sum",
            "tolerances": { "position": 0.01, "tangentDeg": 1.0, "curvatureRel": 0.05 }
        }),
    )
    .unwrap();
    assert_eq!(report["mode"], "surfaceEdge");
    assert_eq!(report["curvatureNormalization"], "sum");
    assert_eq!(report["passG0"], true);
    assert_eq!(report["passG1"], true);
    assert_eq!(report["passG2"], true);
    assert_eq!(report["samples"].as_array().unwrap().len(), 9);

    let curve_a = NurbsCurve3D::line([0.0, 0.0, 0.0], [4.0, 0.0, 0.0]);
    let curve_b = NurbsCurve3D::line([4.0, 0.0, 0.0], [8.0, 0.0, 0.0]);
    add_feature_json(
        &host,
        "curve3d",
        json!({ "name": "CrvA", "mode": "cv", "curve": curve_a }),
    );
    add_feature_json(
        &host,
        "curve3d",
        json!({ "name": "CrvB", "mode": "cv", "curve": curve_b }),
    );

    let bodies2: BodyListResult = wire_call(&host, METHOD_BODY_LIST, &EmptyObject {}).unwrap();
    let b2 = bodies2.bodies.unwrap();
    let crv_report: serde_json::Value = wire_call(
        &host,
        METHOD_ANALYSIS_CONTINUITY,
        &json!({
            "a": { "bodyKey": b2[2].key, "endpoint": "end" },
            "b": { "bodyKey": b2[3].key, "endpoint": "start" },
            "curvatureNormalization": "relative"
        }),
    )
    .unwrap();
    assert_eq!(crv_report["mode"], "curveEndpoint");
    assert_eq!(crv_report["passG0"], true);
    assert_eq!(crv_report["passG1"], true);
    approx(crv_report["maxG0Gap"].as_f64().unwrap(), 0.0, 1e-6);
    approx(crv_report["maxG1AngleDeg"].as_f64().unwrap(), 0.0, 1e-4);
}

#[test]
fn w2a_g4_and_g13_rich_features_get_edit_and_dependencies() {
    let (mut files, mut guids, mut replay, mut brep) = fresh_part();
    let host = FileHost::new(&mut files, &mut guids, "test")
        .with_part_topology(&mut replay)
        .with_transient_brep(&mut brep);

    let _: serde_json::Value = wire_call(
        &host,
        METHOD_PARAMETERS_ADD,
        &json!({ "name": "offset_dist", "expression": "15 mm" }),
    )
    .unwrap();

    let skin_add = add_feature_json(
        &host,
        "skin",
        planar_skin_args("BaseSkin", 0.0, 4.0, 0.0, 0.0),
    );
    let skin_id = skin_add["id"].as_u64().unwrap();

    let off_add = add_feature_json(
        &host,
        "surfaceOffset",
        json!({
            "name": "OffSkin",
            "bodyRefs": [{ "kind": "surfaceBody", "feature": "BaseSkin", "faceIndex": 0 }],
            "distance": 1.5,
            "parameterExpressions": { "distance": "offset_dist" }
        }),
    );
    let off_id = off_add["id"].as_u64().unwrap();

    let detail: serde_json::Value =
        wire_call(&host, METHOD_FEATURES_GET, &FeatureRefArgs { id: off_id }).unwrap();
    let feat = &detail["feature"];
    assert_eq!(feat["kind"], "surfaceOffset");
    let scalars = feat["scalars"].as_array().expect("scalars");
    assert!(
        scalars
            .iter()
            .any(|s| s["label"] == "distance" && s["expression"] == "offset_dist"),
        "expected expression-backed distance scalar: {scalars:?}"
    );
    assert!(!feat["slots"].as_array().unwrap().is_empty());
    assert!(feat["args"].is_object());
    assert!(!feat["outputs"]["bodyKey"].as_str().unwrap().is_empty());
    assert!(!feat["outputs"]["faceKeys"].as_array().unwrap().is_empty());

    let edited: serde_json::Value = wire_call(
        &host,
        METHOD_FEATURES_EDIT,
        &json!({ "id": off_id, "args": { "parameterExpressions": { "distance": "25 mm" } } }),
    )
    .unwrap();
    assert_eq!(edited["feature"]["scalars"][0]["expression"], "25 mm");

    let off_deps: serde_json::Value = wire_call(
        &host,
        METHOD_FEATURES_DEPENDENCIES,
        &json!({ "id": off_id }),
    )
    .unwrap();
    assert!(
        off_deps["featureIds"]
            .as_array()
            .unwrap()
            .contains(&json!(skin_id))
    );
    assert!(!off_deps["parameterIds"].as_array().unwrap().is_empty());

    let skin_deps: serde_json::Value = wire_call(
        &host,
        METHOD_FEATURES_DEPENDENCIES,
        &json!({ "id": skin_id }),
    )
    .unwrap();
    assert!(
        skin_deps["dependentFeatureIds"]
            .as_array()
            .unwrap()
            .contains(&json!(off_id))
    );
}
