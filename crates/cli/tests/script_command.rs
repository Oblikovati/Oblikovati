// SPDX-License-Identifier: GPL-2.0-only
use crate::fake::{self, RecordedFiles, SequenceGuids};
use oblikovati_cli::{ScriptSources, run_script_with_files};

use oblikovati_script::{IsolatedLuaEngine, WORKER_ARGUMENT};
use std::{
    cell::RefCell,
    ffi::OsString,
    path::{Path, PathBuf},
    rc::Rc,
};
struct FakeScriptSources {
    text: String,
    reads: Vec<PathBuf>,
    fail: bool,
}
impl FakeScriptSources {
    fn new(text: &str) -> Self {
        Self {
            text: text.into(),
            reads: Vec::new(),
            fail: false,
        }
    }
}
impl ScriptSources for FakeScriptSources {
    fn read_source(&mut self, path: &Path, maximum: usize) -> Result<String, String> {
        self.reads.push(path.into());
        if self.fail {
            return Err(format!("source {path:?}: injected read failure"));
        }
        assert!(self.text.len() <= maximum);
        Ok(self.text.clone())
    }
}
fn run_script(args: &[&str], source: &str, files: RecordedFiles) -> Result<String, String> {
    let mut sources = FakeScriptSources {
        text: source.into(),
        reads: Vec::new(),
        fail: false,
    };
    execute(args, files, &mut sources)
}
fn execute(
    args: &[&str],
    files: RecordedFiles,
    sources: &mut FakeScriptSources,
) -> Result<String, String> {
    execute_with_guids(args, files, sources, &mut SequenceGuids::default())
}
fn execute_with_guids(
    args: &[&str],
    files: RecordedFiles,
    sources: &mut FakeScriptSources,
    guids: &mut SequenceGuids,
) -> Result<String, String> {
    let args: Vec<OsString> = args.iter().map(OsString::from).collect();
    let engine = IsolatedLuaEngine::new(
        Path::new(env!("CARGO_BIN_EXE_oblikovati-cli")),
        vec![WORKER_ARGUMENT.into()],
    );
    let mut output = Vec::new();
    run_script_with_files(&args, files, guids, &mut output, sources, &engine)?;
    Ok(String::from_utf8(output).unwrap())
}
#[test]
fn script_builds_edits_undoes_and_saves_through_the_existing_owner() {
    let files = RecordedFiles::default();
    let store = files.store.clone();
    let source = r#"oblikovati.documents.create{type="part",name="script part"}
oblikovati.parameters.add{name="width",expression="20 mm"}
oblikovati.parameters.set{name="width",expression="35 mm"}
oblikovati.transaction.undo{}
assert(oblikovati.parameters.get{name="width"}.expression=="20 mm")
oblikovati.transaction.redo{}
assert(oblikovati.parameters.get{name="width"}.expression=="35 mm")
print("built")"#;
    let output = run_script(
        &["run", "program.lua", "--save", "/models/built.opd"],
        source,
        files,
    )
    .unwrap();
    assert_eq!(
        output,
        "built\nsaved active document to /models/built.opd\n"
    );
    assert!(
        store
            .borrow()
            .files
            .contains_key(Path::new("/models/built.opd"))
    );
    assert!(store.borrow().events.contains(&"commit"));
}
#[test]
fn script_failure_keeps_explicit_saves_but_does_not_apply_the_save_flag() {
    let files = RecordedFiles::default();
    let store = files.store.clone();
    let source = r#"local doc=oblikovati.documents.create{type="part",name="script part"}
oblikovati.documents.saveAs{document=doc.id,newFullDocumentName="/models/committed.opd"}
error("later failure")"#;
    let error = run_script(
        &["run", "program.lua", "--save", "/models/after.opd"],
        source,
        files,
    )
    .unwrap_err();
    assert!(error.contains("later failure"));
    assert!(
        store
            .borrow()
            .files
            .contains_key(Path::new("/models/committed.opd"))
    );
    assert!(
        !store
            .borrow()
            .files
            .contains_key(Path::new("/models/after.opd"))
    );
}
#[test]
fn doc_flag_opens_before_source_and_save_flag_uses_the_reopened_owner() {
    let (store, mut guids, mut sources) = seed_script_document();
    let output = edit_reopened_script(store.clone(), &mut guids, &mut sources);
    assert!(output.contains("opened"));
    assert!(
        store
            .borrow()
            .files
            .contains_key(Path::new("/models/edited.opd"))
    );
}
fn seed_script_document() -> (
    Rc<RefCell<fake::RecordedStore>>,
    SequenceGuids,
    FakeScriptSources,
) {
    let files = RecordedFiles::default();
    let store = files.store.clone();
    let mut guids = SequenceGuids::default();
    let mut sources =
        FakeScriptSources::new(r#"oblikovati.documents.create{type="part",name="script part"}"#);
    execute_with_guids(
        &["run", "program.lua", "--save", "/models/input.opd"],
        files,
        &mut sources,
        &mut guids,
    )
    .unwrap();
    (store, guids, sources)
}
fn edit_reopened_script(
    store: Rc<RefCell<fake::RecordedStore>>,
    guids: &mut SequenceGuids,
    sources: &mut FakeScriptSources,
) -> String {
    let mut files = RecordedFiles::default();
    files.store = store;
    sources.text =
        r#"oblikovati.parameters.add{name="edited",expression="4 cm"}; print("opened")"#.into();
    execute_with_guids(
        &[
            "run",
            "program.lua",
            "--doc=/models/input.opd",
            "--save=/models/edited.opd",
        ],
        files,
        sources,
        guids,
    )
    .unwrap()
}

#[test]
fn malformed_operands_and_flags_fail_before_reading_source() {
    for args in [
        vec![],
        vec!["check"],
        vec!["run"],
        vec!["run", "--doc"],
        vec!["run", "file.lua", "--save"],
        vec!["run", "file.lua", "--unknown", "x"],
        vec!["run", "file.lua", "extra", "x"],
    ] {
        let mut sources = FakeScriptSources {
            text: String::new(),
            reads: Vec::new(),
            fail: false,
        };
        assert!(execute(&args, RecordedFiles::default(), &mut sources).is_err());
        assert!(sources.reads.is_empty());
    }
}
#[test]
fn source_open_and_save_failures_are_named_without_fake_success() {
    verify_source_read_failure();
    verify_owner_file_failures();
}
fn verify_source_read_failure() {
    let mut sources = FakeScriptSources::new("");
    sources.fail = true;
    let error = execute(
        &["run", "missing.lua"],
        RecordedFiles::default(),
        &mut sources,
    )
    .unwrap_err();
    assert!(error.contains("read failure"));
}
fn verify_owner_file_failures() {
    for flag in ["--doc", "--save"] {
        assert!(
            run_script(
                &["run", "program.lua", flag, "/models/missing.opd"],
                "",
                RecordedFiles::default()
            )
            .is_err()
        );
    }
    let source = r#"oblikovati.documents.create{type="part",name="script part"}"#;
    let failure = run_script(
        &["run", "program.lua", "--save", "/models/blocked.opd"],
        source,
        RecordedFiles::with_failure("write"),
    )
    .unwrap_err();
    assert!(failure.contains("write refused"));
}

#[test]
fn lua_script_authors_nurbs_patch_and_promotes_non_parametric_base_feature() {
    let files = RecordedFiles::default();
    let store = files.store.clone();
    let source = r#"local doc = oblikovati.documents.create{ type = "part", name = "two-patch-g0-gap" }
local res = oblikovati.brep.createFromDefinition{
  definition = {
    solid = false,
    faces = {
      {
        surface = {
          kind = "bspline",
          bspline = {
            degreeU = 3, degreeV = 3,
            polesU = 4, polesV = 4,
            poles = {
              { x = 0,     y = 0,     z = 0   }, { x = 0,     y = 3.333, z = 0.5 }, { x = 0,     y = 6.667, z = 0.5 }, { x = 0,     y = 10, z = 0   },
              { x = 3.333, y = 0,     z = 0.4 }, { x = 3.333, y = 3.333, z = 1.0 }, { x = 3.333, y = 6.667, z = 1.0 }, { x = 3.333, y = 10, z = 0.4 },
              { x = 6.667, y = 0,     z = 0.4 }, { x = 6.667, y = 3.333, z = 1.0 }, { x = 6.667, y = 6.667, z = 1.0 }, { x = 6.667, y = 10, z = 0.4 },
              { x = 10,    y = 0,     z = 0   }, { x = 10,    y = 3.333, z = 0.5 }, { x = 10,    y = 6.667, z = 0.5 }, { x = 10,    y = 10, z = 0   },
            },
            knotsU = { 0, 0, 0, 0, 1, 1, 1, 1 },
            knotsV = { 0, 0, 0, 0, 1, 1, 1, 1 },
          },
        },
      },
    },
    vertices = {
      { position = { 0, -2, 0 } },
      { position = { 10, -2, 0 } },
    },
    edges = {
      {
        startVertex = 0,
        endVertex = 1,
        curve = {
          kind = "bspline",
          bspline = {
            degree = 3,
            poles = {
              { x = 0,     y = -2, z = 0 },
              { x = 3.333, y = -1, z = 0 },
              { x = 6.667, y = -3, z = 0 },
              { x = 10,    y = -2, z = 0 },
            },
            knots = { 0, 0, 0, 0, 1, 1, 1, 1 },
          },
        },
      },
    },
    lumps = {
      {
        shells = { { faces = { 0 } } },
        wires = { { edges = { 0 } } },
      },
    },
  },
}
assert(res.handle > 0)
oblikovati.features.add{
  kind = "nonParametricBaseFeature",
  args = {
    name = "P1AndCurve",
    bodyHandle = res.handle,
    outputType = "composite",
  },
}
oblikovati.documents.saveAs{
  document = doc.id,
  newFullDocumentName = "/models/two-patch-g0-gap.opd",
}
print("nurbs-ok")"#;
    let output = run_script(&["run", "nurbs.lua"], source, files).unwrap();
    assert_eq!(output, "nurbs-ok\n");
    assert!(
        store
            .borrow()
            .files
            .contains_key(Path::new("/models/two-patch-g0-gap.opd"))
    );
}

#[test]
fn lua_script_runs_surface_stitch_and_project_cut_edges_probes_headless() {
    let files = RecordedFiles::default();
    let source = r#"local doc = oblikovati.documents.create{ type = "part", name = "headless-probes" }
local function sloped_patch(x0, x1)
  local poles = {}
  for iu = 0, 3 do
    local x = x0 + (x1 - x0) * (iu / 3.0)
    for iv = 0, 3 do
      local y = 10.0 * (iv / 3.0)
      poles[#poles + 1] = { x = x, y = y, z = 0.2 * x }
    end
  end
  return {
    solid = false,
    faces = {
      {
        surface = {
          kind = "bspline",
          bspline = {
            degreeU = 3, degreeV = 3,
            polesU = 4, polesV = 4,
            poles = poles,
            knotsU = { 0, 0, 0, 0, 1, 1, 1, 1 },
            knotsV = { 0, 0, 0, 0, 1, 1, 1, 1 },
          },
        },
      },
    },
    lumps = { { shells = { { faces = { 0 } } } } },
  }
end

-- Probe P2: two NURBS surface bodies sharing x = 5 cm, stitched with tolerance 0.01 mm.
oblikovati.features.add{
  kind = "nonParametricBaseFeature",
  args = { name = "PatchA", definition = sloped_patch(0.0, 5.0), outputType = "surface" },
}
oblikovati.features.add{
  kind = "nonParametricBaseFeature",
  args = { name = "PatchB", definition = sloped_patch(5.0, 10.0), outputType = "surface" },
}

-- Verify CLI injects exact topology owner (model.referenceKeys + body.list + workSurfaces.list).
local refKeys = oblikovati.model.referenceKeys{}
assert(refKeys.bodies and #refKeys.bodies == 2, "expected 2 bodies in referenceKeys")
local surfs = oblikovati.workSurfaces.list{}
assert(surfs.surfaces and #surfs.surfaces == 2, "expected 2 work surfaces")

oblikovati.features.add{
  kind = "stitch",
  args = { tolerance = "0.01 mm", maintainAsSurface = true },
}
local bodies = oblikovati.body.list{}
assert(bodies.bodies and #bodies.bodies == 1, "expected 1 stitched body after stitch consumes inputs")
assert(bodies.bodies[1].shells == 1 and bodies.bodies[1].faces == 2, "expected 1 stitched shell with 2 faces")

-- Probe P3: section NURBS surface with offset work plane at z = 10 mm (x = 5 cm).
local wp = oblikovati.workPlanes.create{
  kind = "plane-offset",
  refs = { "origin/plane/xy" },
  offset = "10 mm",
}
local sk = oblikovati.sketch.create{ workPlaneIndex = wp.index }
local proj = oblikovati.sketch.projectCutEdges{ sketchIndex = sk.sketchIndex }
assert(proj.healthy, "expected healthy projectCutEdges")
assert(proj.created and #proj.created > 0, "expected projected cut edges")

-- Probe P4: move work plane to z = 16 mm (1.6 cm) -> intersection moves to x = 8.0 cm.
oblikovati.workPlanes.redefine{
  index = wp.index,
  scalars = { { index = 0, value = "16 mm" } },
}
oblikovati.documents.update{}
local listed = oblikovati.sketch.entities{ sketchIndex = sk.sketchIndex }
local found_x8 = false
for _, e in ipairs(listed.entities or {}) do
  if e.kind == "line" and e.points and e.points[1] and math.abs(e.points[1][1] - 8.0) < 1e-2 then
    found_x8 = true
  end
end
assert(found_x8, "expected updated projected cut-edge line at x = 8.0 cm")
print("probes-p2-p3-p4-ok")"#;
    let output = run_script(&["run", "probes.lua"], source, files).unwrap();
    assert_eq!(output, "probes-p2-p3-p4-ok\n");
}

#[test]
fn lua_script_runs_unified_workspace_inventory_without_injected_owner_errors() {
    let files = RecordedFiles::default();
    let source = r#"oblikovati.documents.create{ type = "part", name = "UnifiedLua" }
local sk = oblikovati.sketch.create{ plane = "xy" }
oblikovati.sketch.addEntity{ sketchIndex = sk.sketchIndex, kind = "line", points = { {0, 0}, {40, 0} } }
oblikovati.sketch.addEntity{ sketchIndex = sk.sketchIndex, kind = "line", points = { {40, 0}, {40, 30} } }
oblikovati.sketch.addEntity{ sketchIndex = sk.sketchIndex, kind = "line", points = { {40, 30}, {0, 30} } }
oblikovati.sketch.addEntity{ sketchIndex = sk.sketchIndex, kind = "line", points = { {0, 30}, {0, 0} } }
local ext = oblikovati.features.add{ kind = "extrude", args = { name = "Ext1", sketch = sk.sketchIndex, distance = "20 mm" } }
assert(oblikovati.features.get{ id = ext.id }.feature.name == "Ext1")
oblikovati.features.edit{ id = ext.id, scalars = { { index = 0, value = "4" } } }
local props = oblikovati.call("body.physicalProperties", {})
assert(props.volumeMm3 > 47000.0 and props.volumeMm3 < 49000.0)
assert(#oblikovati.commands.list().commands > 20)
assert(#oblikovati.call("ui.search", { query = "Extrude" }).commands > 0)
assert(oblikovati.call("commands.execute", { id = "Create.Extrude" }).ok)
assert(oblikovati.call("commandLine.submit", { line = "E" }).awaiting == true)
print("unified-lua-ok")"#;
    let output = run_script(&["run", "unified.lua"], source, files).unwrap();
    assert_eq!(output, "unified-lua-ok\n");
}
