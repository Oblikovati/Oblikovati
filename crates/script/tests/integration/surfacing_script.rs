// SPDX-License-Identifier: GPL-2.0-only
//! Lua scripting dispatch test for first-class M49 `features.add` surfacing kinds (#4251, #4261).

use oblikovati_api::{Error, client::Caller};
use oblikovati_script::{IsolatedLuaEngine, ScriptLimits, ScriptProgram};
use std::{cell::RefCell, path::Path};

#[derive(Default)]
struct RecordingFeatureHost {
    added_kinds: RefCell<Vec<String>>,
}

impl Caller for RecordingFeatureHost {
    fn call(&self, method: &str, arguments: &[u8]) -> Result<Vec<u8>, Error> {
        if method == "features.add" {
            let value: serde_json::Value =
                serde_json::from_slice(arguments).map_err(|e| Error(e.to_string()))?;
            if let Some(kind) = value.get("kind").and_then(|v| v.as_str()) {
                self.added_kinds.borrow_mut().push(kind.to_string());
            }
            return Ok(br#"{"status":"ok"}"#.to_vec());
        }
        Err(Error(format!("unexpected method {method}")))
    }
}

#[test]
fn lua_script_dispatches_surfacing_features_add_calls() {
    let engine = IsolatedLuaEngine::new(
        Path::new(env!("CARGO_BIN_EXE_oblikovati-script-worker")),
        Vec::new(),
    );
    let source = r#"
local r1 = oblikovati.features.add({
    kind = "surfacePrimitive",
    args = {
        primitive = "plane",
        origin = {0, 0, 0},
        uAxis = {1, 0, 0},
        vAxis = {0, 1, 0},
        width = 4,
        height = 3,
    },
})
assert(r1.status == "ok")
local r2 = oblikovati.features.add({
    kind = "skin",
    args = {
        sections = {
            { degree = 1, controlPoints = {{0,0,0}, {4,0,0}}, knots = {0,0,1,1} },
            { degree = 1, controlPoints = {{0,3,0}, {4,3,0}}, knots = {0,0,1,1} },
        },
    },
})
assert(r2.status == "ok")
local r3 = oblikovati.features.add({
    kind = "subdSurface",
    args = {
        vertices = {{0,0,0}, {1,0,0}, {1,1,0}, {0,1,0}},
        faces = {{0,1,2,3}},
        subdivLevels = 2,
    },
})
assert(r3.status == "ok")
local r4 = oblikovati.features.add({
    kind = "extendSurface",
    args = {
        edge = "uMax",
        percent = 50,
        mode = "linear",
    },
})
assert(r4.status == "ok")
local r5 = oblikovati.features.add({
    kind = "curve3d",
    args = {
        mode = "cv",
        degree = 3,
        controlPoints = {{0,0,0}, {2,0,1}, {4,0,1}, {6,0,0}},
        name = "LuaCV",
    },
})
assert(r5.status == "ok")
local r6 = oblikovati.features.add({
    kind = "editPointCurve",
    args = {
        degree = 3,
        points = {{0,4,0}, {2,4,1.5}, {4,4,1.2}, {6,4,0}},
        name = "LuaEP",
    },
})
assert(r6.status == "ok")
local r7 = oblikovati.features.add({
    kind = "sectionCurve",
    args = {
        bodyRefs = {"GuideSkin"},
        planeOrigin = {0, 2, 0},
        planeNormal = {0, 1, 0},
        name = "LuaSec",
    },
})
assert(r7.status == "ok")
local r8 = oblikovati.features.add({
    kind = "surfaceFillet",
    args = {
        bodyRefs = {"Roof", "Side"},
        radius = 0.75,
        name = "LuaFillet",
    },
})
assert(r8.status == "ok")
"#;
    let host = RecordingFeatureHost::default();
    let mut output = Vec::new();
    let mut execution = engine
        .start(ScriptProgram {
            source: source.into(),
            limits: ScriptLimits::default(),
            methods: vec!["features.add".into()],
            parse_only: false,
        })
        .expect("start lua script");
    execution.wait(&host, &mut output).expect("run lua script");
    assert_eq!(
        &*host.added_kinds.borrow(),
        &[
            "surfacePrimitive",
            "skin",
            "subdSurface",
            "extendSurface",
            "curve3d",
            "editPointCurve",
            "sectionCurve",
            "surfaceFillet",
        ]
    );
}

struct PerfFeatureHost;

impl Caller for PerfFeatureHost {
    fn call(&self, method: &str, _arguments: &[u8]) -> Result<Vec<u8>, Error> {
        match method {
            "features.add" => Ok(br#"{
                "id": 1,
                "name": "Skin1",
                "kind": "skin",
                "perf": {
                    "wallMs": 3.4,
                    "inputCvCount": 104,
                    "outputFaceCount": 1,
                    "facetCount": 0
                }
            }"#
            .to_vec()),
            "features.edit" => Ok(br#"{
                "feature": {
                    "id": 1,
                    "name": "Skin1",
                    "kind": "skin",
                    "perf": {
                        "wallMs": 2.1,
                        "inputCvCount": 104,
                        "outputFaceCount": 1,
                        "facetCount": 48
                    }
                },
                "perf": {
                    "wallMs": 2.1,
                    "inputCvCount": 104,
                    "outputFaceCount": 1,
                    "facetCount": 48
                }
            }"#
            .to_vec()),
            "features.perf" => Ok(br#"{
                "id": 1,
                "name": "Skin1",
                "kind": "skin",
                "perf": {
                    "wallMs": 2.1,
                    "inputCvCount": 104,
                    "outputFaceCount": 1,
                    "facetCount": 48
                }
            }"#
            .to_vec()),
            other => Err(Error(format!("unexpected method {other}"))),
        }
    }
}

#[test]
fn lua_script_reads_feature_perf_telemetry_fields() {
    let engine = IsolatedLuaEngine::new(
        Path::new(env!("CARGO_BIN_EXE_oblikovati-script-worker")),
        Vec::new(),
    );
    let source = r#"
local feat = oblikovati.features.add({
    kind = "skin",
    args = { sections = {} },
})
assert(feat.perf ~= nil, "expected perf on features.add")
assert(feat.perf.wallMs == 3.4)
assert(feat.perf.inputCvCount == 104)
assert(feat.perf.outputFaceCount == 1)
assert(feat.perf.facetCount == 0)

local edited = oblikovati.features.edit({ id = feat.id })
assert(edited.perf ~= nil, "expected top-level perf on features.edit")
assert(edited.perf.wallMs == 2.1)
assert(edited.perf.inputCvCount == 104)
assert(edited.perf.outputFaceCount == 1)
assert(edited.perf.facetCount == 48)
assert(edited.feature.perf.wallMs == 2.1)

local queried = oblikovati.features.perf({ name = "Skin1" })
assert(queried.perf.wallMs == 2.1)
assert(queried.perf.inputCvCount == 104)
assert(queried.perf.outputFaceCount == 1)
assert(queried.perf.facetCount == 48)
"#;
    let mut output = Vec::new();
    let mut execution = engine
        .start(ScriptProgram {
            source: source.into(),
            limits: ScriptLimits::default(),
            methods: vec![
                "features.add".into(),
                "features.edit".into(),
                "features.perf".into(),
            ],
            parse_only: false,
        })
        .expect("start perf lua script");
    execution
        .wait(&PerfFeatureHost, &mut output)
        .expect("run perf lua script");
}

#[derive(Default)]
struct SurfaceQueryHost {
    aligned: RefCell<bool>,
    face_eval_key: RefCell<Option<String>>,
}

impl Caller for SurfaceQueryHost {
    fn call(&self, method: &str, arguments: &[u8]) -> Result<Vec<u8>, Error> {
        let args: serde_json::Value =
            serde_json::from_slice(arguments).map_err(|e| Error(e.to_string()))?;
        match method {
            "body.list" => Ok(br#"{
                "bodies": [{
                    "index": 0, "name": "Srf1", "solid": false, "visible": true,
                    "faces": 1, "edges": 4, "vertices": 4, "shells": 1, "wires": 0,
                    "key": "aa01", "style": "", "materialId": "", "faceKeys": ["ff010203"]
                }]
            }"#
            .to_vec()),
            "body.faceEvaluate" => {
                if let Some(fk) = args.get("faceKey").and_then(|v| v.as_str()) {
                    *self.face_eval_key.borrow_mut() = Some(fk.to_owned());
                }
                Ok(br#"{"points":[1.0,2.0,0.5]}"#.to_vec())
            }
            "surface.worldToUv" => {
                if args.get("points").is_some() {
                    Ok(br#"{"results":[{"u":0.25,"v":0.5,"point":[1.0,2.0,0.5],"distance":0.0},{"u":0.75,"v":0.25,"point":[3.0,1.0,0.2],"distance":0.0}]}"#.to_vec())
                } else {
                    Ok(br#"{"u":0.35,"v":0.72,"point":[2.1,3.6,0.9],"distance":0.0}"#.to_vec())
                }
            }
            "features.add" => {
                if args.get("kind").and_then(|v| v.as_str()) == Some("alignSurface") {
                    *self.aligned.borrow_mut() = true;
                }
                Ok(br#"{"id":1,"name":"Align1","kind":"alignSurface"}"#.to_vec())
            }
            "surface.continuity" => {
                if *self.aligned.borrow() {
                    Ok(br#"{"maxGap":0.0001,"maxAngleDeg":0.002,"maxCurvatureDiff":0.005,"g0":true,"g1":true,"g2":true,"samples":17}"#.to_vec())
                } else {
                    Ok(br#"{"maxGap":4.0,"maxAngleDeg":12.5,"maxCurvatureDiff":0.85,"g0":false,"g1":false,"g2":false,"samples":17}"#.to_vec())
                }
            }
            other => Err(Error(format!("unexpected method {other}"))),
        }
    }
}

#[test]
fn lua_script_calls_body_face_keys_world_to_uv_and_surface_continuity() {
    let engine = IsolatedLuaEngine::new(
        Path::new(env!("CARGO_BIN_EXE_oblikovati-script-worker")),
        Vec::new(),
    );
    let source = r#"
local listed = oblikovati.body.list({})
assert(#listed.bodies == 1 and #listed.bodies[1].faceKeys == 1)
local fk = listed.bodies[1].faceKeys[1]
assert(fk == "ff010203")
local fe = oblikovati.body.faceEvaluate({ bodyIndex = 0, faceKey = fk, mode = "pointAtParam", inputs = {0.5, 0.5} })
assert(#fe.points == 3)
local uv = oblikovati.surface.worldToUv({ body = "Skin1", point = {2.1, 3.6, 0.9} })
assert(math.abs(uv.u - 0.35) < 1e-6 and math.abs(uv.v - 0.72) < 1e-6 and uv.distance < 1e-6)
local batch = oblikovati.surface.worldToUv({ body = "Skin1", points = {{1.0, 2.0, 0.5}, {3.0, 1.0, 0.2}} })
assert(#batch.results == 2 and math.abs(batch.results[1].u - 0.25) < 1e-6)
local before = oblikovati.surface.continuity({ bodyA = "Skin1", edgeA = "uMax", bodyB = "Skin2", edgeB = "uMin", samples = 17 })
assert(before.samples == 17 and before.g0 == false and before.maxGap > 1.0)
oblikovati.features.add({ kind = "alignSurface", args = { bodyRefs = {"Skin1", "Skin2"}, masterEdge = "uMax", slaveEdge = "uMin", continuity = "g2Curvature" } })
local after = oblikovati.surface.continuity({ bodyA = "Skin1", edgeA = "uMax", bodyB = "Skin2", edgeB = "uMin", samples = 17 })
assert(after.g0 and after.g1 and after.g2 and after.maxGap < 0.01 and after.maxAngleDeg < 0.1 and after.maxCurvatureDiff < 0.1)
"#;
    let host = SurfaceQueryHost::default();
    let mut output = Vec::new();
    let mut execution = engine
        .start(ScriptProgram {
            source: source.into(),
            limits: ScriptLimits::default(),
            methods: vec![
                "body.list".into(),
                "body.faceEvaluate".into(),
                "features.add".into(),
                "surface.worldToUv".into(),
                "surface.continuity".into(),
            ],
            parse_only: false,
        })
        .expect("start surface query lua script");
    execution
        .wait(&host, &mut output)
        .expect("run surface query lua script");
    assert_eq!(host.face_eval_key.borrow().as_deref(), Some("ff010203"));
}

#[derive(Default)]
struct RecordingArgsHost {
    calls: RefCell<Vec<serde_json::Value>>,
}

impl Caller for RecordingArgsHost {
    fn call(&self, method: &str, arguments: &[u8]) -> Result<Vec<u8>, Error> {
        if method == "features.add" {
            let value: serde_json::Value =
                serde_json::from_slice(arguments).map_err(|e| Error(e.to_string()))?;
            self.calls.borrow_mut().push(value);
            return Ok(br#"{"id":2,"name":"Skin1","kind":"skin"}"#.to_vec());
        }
        Err(Error(format!("unexpected method {method}")))
    }
}

#[test]
fn lua_script_dispatches_numeric_mirror_source_and_stitch_tolerance_variants() {
    let engine = IsolatedLuaEngine::new(
        Path::new(env!("CARGO_BIN_EXE_oblikovati-script-worker")),
        Vec::new(),
    );
    let source = r#"
local feat = oblikovati.features.add({ kind = "skin", args = { sections = {} } })
oblikovati.features.add({ kind = "mirror", args = { sourceFeatures = { feat.id }, origin = {0, 0, 0}, normal = {0, 1, 0} } })
oblikovati.features.add({ kind = "stitch", args = { surfaceRefs = {"Skin1", "Mirror1"}, tolerance = 1.5, maintainAsSurface = true } })
oblikovati.features.add({ kind = "stitch", args = { surfaceRefs = {"Skin1", "Mirror1"}, tolerance = "1.5 mm", maintainAsSurface = true } })
"#;
    let host = RecordingArgsHost::default();
    let mut output = Vec::new();
    let mut execution = engine
        .start(ScriptProgram {
            source: source.into(),
            limits: ScriptLimits::default(),
            methods: vec!["features.add".into()],
            parse_only: false,
        })
        .expect("start lua script");
    execution.wait(&host, &mut output).expect("run lua script");
    let calls = host.calls.borrow();
    assert_eq!(calls.len(), 4);
    assert_eq!(calls[1]["kind"], "mirror");
    assert_eq!(calls[1]["args"]["sourceFeatures"], serde_json::json!([2]));
    assert_eq!(calls[2]["kind"], "stitch");
    assert_eq!(calls[2]["args"]["tolerance"], serde_json::json!(1.5));
    assert_eq!(calls[3]["kind"], "stitch");
    assert_eq!(calls[3]["args"]["tolerance"], serde_json::json!("1.5 mm"));
}

#[derive(Default)]
struct D3ReportHost {
    calls: RefCell<Vec<serde_json::Value>>,
}

impl Caller for D3ReportHost {
    fn call(&self, method: &str, arguments: &[u8]) -> Result<Vec<u8>, Error> {
        if method != "features.add" {
            return Err(Error(format!("unexpected method {method}")));
        }
        let value: serde_json::Value =
            serde_json::from_slice(arguments).map_err(|e| Error(e.to_string()))?;
        let kind = value
            .get("kind")
            .and_then(|v| v.as_str())
            .unwrap_or_default();
        self.calls.borrow_mut().push(value.clone());
        match kind {
            "fairSurface" => Ok(br#"{
                "id": 10, "name": "Faired1", "kind": "fairSurface",
                "fairReport": {"maxCvDelta": 0.42, "maxDeviation": 0.18, "iterations": 6, "smoothingFactor": 0.5}
            }"#
            .to_vec()),
            "rebuildSurface" => Ok(br#"{
                "id": 11, "name": "Rebuilt1", "kind": "rebuildSurface",
                "rebuildReport": {"maxDeviation": 0.002, "uSpans": 4, "vSpans": 3, "uDegree": 3, "vDegree": 3}
            }"#
            .to_vec()),
            _ => Ok(br#"{"id": 1, "name": "Ok1", "kind": "ok"}"#.to_vec()),
        }
    }
}

#[test]
fn lua_script_dispatches_d3_set_planar_blend_flange_and_reads_reports() {
    let engine = IsolatedLuaEngine::new(
        Path::new(env!("CARGO_BIN_EXE_oblikovati-script-worker")),
        Vec::new(),
    );
    let source = r#"
oblikovati.features.add({
    kind = "setPlanar",
    args = { curveRefs = {"ClosedCurve1"}, name = "PlanarRef" },
})
oblikovati.features.add({
    kind = "setPlanar",
    args = { boundary = {{0, 0, 0}, {10, 0, 0}, {10, 8, 0}, {0, 8, 0}}, name = "PlanarLoop" },
})
oblikovati.features.add({
    kind = "freeformBlend",
    args = { bodyRefs = {"SkinA", "SkinB"}, edgeA = "uMax", edgeB = "uMin", continuity = "g2Curvature" },
})
oblikovati.features.add({
    kind = "flange",
    args = { bodyRefs = {"SkinA"}, height = 2.0, angleDeg = 10.0 },
})
local faired = oblikovati.features.add({
    kind = "fairSurface",
    args = { bodyRefs = {"SkinA"}, smoothingFactor = 0.5, iterations = 6 },
})
assert(faired.fairReport ~= nil and faired.fairReport.maxCvDelta > 0 and faired.fairReport.iterations == 6)
local rebuilt = oblikovati.features.add({
    kind = "rebuildSurface",
    args = { bodyRefs = {"SkinA"}, uDegree = 3, vDegree = 3, uSpans = 4, vSpans = 3 },
})
assert(rebuilt.rebuildReport ~= nil and rebuilt.rebuildReport.uSpans == 4 and rebuilt.rebuildReport.vSpans == 3)
"#;
    let host = D3ReportHost::default();
    let mut output = Vec::new();
    let mut execution = engine
        .start(ScriptProgram {
            source: source.into(),
            limits: ScriptLimits::default(),
            methods: vec!["features.add".into()],
            parse_only: false,
        })
        .expect("start d3 lua script");
    execution
        .wait(&host, &mut output)
        .expect("run d3 lua script");
    let calls = host.calls.borrow();
    assert_eq!(calls.len(), 6);
    assert_eq!(calls[0]["kind"], "setPlanar");
    assert_eq!(
        calls[0]["args"]["curveRefs"],
        serde_json::json!(["ClosedCurve1"])
    );
    assert_eq!(calls[1]["kind"], "setPlanar");
    assert_eq!(calls[1]["args"]["boundary"].as_array().unwrap().len(), 4);
    assert_eq!(calls[2]["kind"], "freeformBlend");
    assert_eq!(
        calls[2]["args"]["bodyRefs"],
        serde_json::json!(["SkinA", "SkinB"])
    );
    assert_eq!(calls[3]["kind"], "flange");
    assert_eq!(calls[3]["args"]["bodyRefs"], serde_json::json!(["SkinA"]));
}
