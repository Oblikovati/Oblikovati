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
        &["surfacePrimitive", "skin", "subdSurface", "extendSurface"]
    );
}
