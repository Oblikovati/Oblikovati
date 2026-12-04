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
local feat = oblikovati.features.add({
    kind = "skin",
    args = { sections = {} },
})
oblikovati.features.add({
    kind = "mirror",
    args = {
        sourceFeatures = { feat.id },
        origin = {0, 0, 0},
        normal = {0, 1, 0},
    },
})
oblikovati.features.add({
    kind = "stitch",
    args = {
        surfaceRefs = {"Skin1", "Mirror1"},
        tolerance = 1.5,
        maintainAsSurface = true,
    },
})
oblikovati.features.add({
    kind = "stitch",
    args = {
        surfaceRefs = {"Skin1", "Mirror1"},
        tolerance = "1.5 mm",
        maintainAsSurface = true,
    },
})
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
