// SPDX-License-Identifier: GPL-2.0-only
//! Deduplicated cross-suite Advanced Surfacing black-box helpers (#4304).

use crate::{
    a11y::{collect_accessible_text, find_widget_by_name},
    world::BddWorld,
};
use oblikovati_api::{
    json::{EmptyObject, JsonValue},
    wire::{
        ActivateDocumentArgs, AddFeatureArgs, BodyRangeBoxArgs, CommandInfo, CommandLineResult,
        CreateDocumentArgs, ExecuteCommandArgs, FeatureInfo, RenameFeatureArgs, SearchCommandsArgs,
        SubmitCommandLineArgs,
    },
};
use serde_json::{Value, json};

/// Ensure a live `oblikovati` process and an active Part document are open.
pub(crate) fn ensure_part_doc(world: &mut BddWorld) {
    ensure_live_process(world);
    let client = world.client().expect("wire client");
    let open = client
        .documents()
        .list()
        .expect("documents.list")
        .documents
        .unwrap_or_default();
    if open
        .iter()
        .any(|doc| doc.active && doc.type_.eq_ignore_ascii_case("part"))
    {
        return;
    }
    if let Some(part) = open
        .iter()
        .find(|doc| doc.type_.eq_ignore_ascii_case("part"))
    {
        client
            .documents()
            .activate(&ActivateDocumentArgs { id: part.id })
            .expect("documents.activate(part)");
        world.shell.active_document_id = Some(part.id);
        world.shell.active_document_name = Some(part.name.clone());
        return;
    }
    create_default_surfacing_part(world);
}

fn ensure_live_process(world: &mut BddWorld) {
    if world.process.is_none() {
        world
            .launch_app(&[])
            .expect("launch live oblikovati window");
    }
}

fn create_default_surfacing_part(world: &mut BddWorld) {
    let info = world
        .client()
        .expect("wire client")
        .documents()
        .create(&CreateDocumentArgs {
            type_: "part".into(),
            name: "SurfacingPart".into(),
            sub_type: String::new(),
        })
        .expect("documents.create(part)");
    world.shell.active_document_id = Some(info.id);
    world.shell.active_document_name = Some(info.name);
}

/// Add a first-class surfacing feature through `features.add` without swallowing errors.
pub(crate) fn add_feature(world: &mut BddWorld, kind: &str, payload: Value) -> Value {
    ensure_part_doc(world);
    let args = JsonValue::parse(&payload.to_string()).expect("valid feature args JSON");
    let reply = world
        .client()
        .expect("wire client")
        .features()
        .add(&AddFeatureArgs {
            kind: kind.into(),
            args,
        })
        .unwrap_or_else(|e| panic!("features.add({kind}) failed: {e}"));
    serde_json::to_value(&reply).expect("serialize feature reply")
}

/// Execute a named surfacing command via `commands.execute`.
pub(crate) fn exec_cmd(world: &mut BddWorld, id: &str) {
    ensure_part_doc(world);
    world
        .client()
        .expect("wire client")
        .commands()
        .execute(&ExecuteCommandArgs { id: id.into() })
        .unwrap_or_else(|e| panic!("commands.execute({id}) failed: {e}"));
}

/// Submit a command-line instruction via `commands.submit_line` and verify no error occurred.
pub(crate) fn submit_line(world: &mut BddWorld, line: &str) -> CommandLineResult {
    ensure_part_doc(world);
    let res = world
        .client()
        .expect("wire client")
        .commands()
        .submit_line(&SubmitCommandLineArgs { line: line.into() })
        .unwrap_or_else(|e| panic!("commands.submit_line({line:?}) failed: {e}"));
    assert!(
        res.error.is_empty(),
        "commands.submit_line({line:?}) returned error: {}",
        res.error
    );
    res
}

/// Submit a command line that is expected to fail or produce a diagnostic error.
pub(crate) fn submit_line_raw(world: &mut BddWorld, line: &str) -> CommandLineResult {
    ensure_part_doc(world);
    world
        .client()
        .expect("wire client")
        .commands()
        .submit_line(&SubmitCommandLineArgs { line: line.into() })
        .unwrap_or_else(|e| panic!("commands.submit_line({line:?}) transport failed: {e}"))
}

/// Primitive kinds the live host implements, as `(accepted aliases, wire kind)`.
const SUPPORTED_PRIMITIVES: &str = "cube|box -> freeformBox, sphere|ball|quadball -> freeformQuadBall, plane -> freeformPlane, cylinder|cone|torus -> surfacePrimitive";

/// Map a scenario primitive `kind` to its `features.add` kind and payload, panicking on kinds the
/// host does not implement instead of silently substituting another primitive.
fn primitive_wire_args(kind: &str) -> (&'static str, Value) {
    match kind.trim().to_ascii_lowercase().as_str() {
        "cube" | "box" => (
            "freeformBox",
            json!({ "sizeX": "10 cm", "sizeY": "10 cm", "sizeZ": "10 cm" }),
        ),
        "sphere" | "ball" | "quadball" => ("freeformQuadBall", json!({ "radius": "5 cm" })),
        "plane" => (
            "freeformPlane",
            json!({ "sizeX": "10 cm", "sizeY": "10 cm" }),
        ),
        "cylinder" => (
            "surfacePrimitive",
            json!({ "shape": "cylinder", "radius": "5 cm", "height": "10 cm" }),
        ),
        "cone" => (
            "surfacePrimitive",
            json!({ "shape": "cone", "radius": "5 cm", "secondRadius": "0 cm", "height": "10 cm" }),
        ),
        "torus" => (
            "surfacePrimitive",
            json!({ "shape": "torus", "radius": "5 cm", "secondRadius": "2 cm" }),
        ),
        _ => panic!(
            "unsupported surfacing primitive kind {kind:?}: expected one of {SUPPORTED_PRIMITIVES}"
        ),
    }
}

/// Create a unit surfacing/freeform primitive named `name` in the active Part document.
///
/// `features.add` for freeform primitives carries no name, so the created feature is renamed
/// through `features.rename` and the live `model.tree` must then report `name` for its id.
pub(crate) fn create_nurbs_primitive(world: &mut BddWorld, kind: &str, name: &str) {
    let (wire_kind, payload) = primitive_wire_args(kind);
    add_named_feature(world, wire_kind, payload, name);
}

/// Add a surfacing feature via `features.add` and rename it via `features.rename` when `name`
/// is non-empty, verifying the live `model.tree` reports the requested name.
pub(crate) fn add_named_feature(world: &mut BddWorld, kind: &str, payload: Value, name: &str) {
    let reply = add_feature(world, kind, payload);
    let trimmed = name.trim();
    if !trimmed.is_empty() {
        let id = reply["id"].as_u64().unwrap_or_else(|| {
            panic!("features.add({kind}) reply {reply}: expected a numeric \"id\" field")
        });
        rename_feature(world, id, trimmed);
        assert_feature_named(world, id, trimmed);
        world
            .part
            .named_feature_kinds
            .insert(trimmed.to_owned(), kind.to_owned());
    }
}

/// Rename feature `id` to `name` through the real `features.rename` wire method.
pub(crate) fn rename_feature(world: &mut BddWorld, id: u64, name: &str) {
    world
        .client()
        .expect("wire client")
        .features()
        .rename(&RenameFeatureArgs {
            id,
            name: name.into(),
        })
        .unwrap_or_else(|e| panic!("features.rename(id {id} -> {name:?}) failed: {e}"));
}

/// Assert the live `model.tree` reports feature `id` with exactly `name`.
pub(crate) fn assert_feature_named(world: &BddWorld, id: u64, name: &str) {
    let features = list_model_features(world);
    let actual = features
        .iter()
        .find(|f| f.id == id)
        .map(|f| f.name.as_str());
    assert_eq!(
        actual,
        Some(name),
        "expected model.tree feature id {id} named {name:?}, got {:?}",
        features.iter().map(|f| (f.id, &f.name)).collect::<Vec<_>>()
    );
}

/// Create a 3D NURBS CV curve (`cvCurve`) in the active Part document and rename it when non-empty.
pub(crate) fn create_cv_curve(world: &mut BddWorld, name: &str, pts: &[[f64; 3]]) {
    let payload = json!({
        "points": pts,
        "degree": 3
    });
    add_named_feature(world, "cvCurve", payload, name);
}

/// Start a surfacing tool by canonical command ID (or single-token REPL alias), never routing
/// multi-word UI phrases into whitespace-tokenized `commands.submit_line`.
pub(crate) fn start_named_tool(world: &mut BddWorld, tool: &str) {
    let trimmed = tool.trim();
    if let Some(cmd_id) = explicit_surfacing_command_id(trimmed) {
        exec_cmd(world, cmd_id);
        return;
    }
    if !trimmed.contains(char::is_whitespace) {
        submit_line(world, trimmed);
        return;
    }
    let hits = search_live_commands(world, trimmed);
    let cmd_id = select_command_id(trimmed, &hits)
        .unwrap_or_else(|err| panic!("start surfacing tool {trimmed:?}: {err}"));
    exec_cmd(world, cmd_id);
}

pub(crate) fn explicit_surfacing_command_id(tool: &str) -> Option<&'static str> {
    match tool {
        "New CV Curve" => Some("Surface.CvCurve"),
        "New Edit Point Curve" => Some("Surface.EditPointCurve"),
        "Lines" => Some("Surface.KeypointCurve"),
        "Project" => Some("Surface.ProjectCos"),
        "Round" => Some("Surface.Fillet"),
        "Curve Curvature" => Some("Inspect.CurvatureComb"),
        "Look At" => Some("View.LookAt"),
        "NURBS to Mesh" => Some("Surface.NurbsToMesh"),
        "Mesh Hole Fill" => Some("Surface.MeshHoleFill"),
        "Mesh Smooth" => Some("Surface.MeshSmooth"),
        "Mesh Reduce" => Some("Surface.MeshReduce"),
        "Mesh Offset" => Some("Surface.MeshOffset"),
        _ => None,
    }
}

pub(crate) fn search_live_commands(world: &mut BddWorld, query: &str) -> Vec<CommandInfo> {
    world
        .client()
        .expect("wire client")
        .ui()
        .search(&SearchCommandsArgs {
            query: query.to_owned(),
        })
        .unwrap_or_else(|e| panic!("ui.search({query:?}) failed: {e}"))
        .commands
        .unwrap_or_default()
}

/// Select the canonical command ID matching `query` from live `ui.search` hits.
pub(crate) fn select_command_id<'a>(
    query: &str,
    hits: &'a [CommandInfo],
) -> Result<&'a str, String> {
    let q = query.trim();
    if let Some(exact) = hits.iter().find(|h| {
        h.display_name.eq_ignore_ascii_case(q)
            || h.id.eq_ignore_ascii_case(q)
            || (!h.alias.is_empty() && h.alias.eq_ignore_ascii_case(q))
    }) {
        return Ok(exact.id.as_str());
    }
    let names: Vec<&str> = hits.iter().map(|h| h.display_name.as_str()).collect();
    Err(format!(
        "no exact live command for {query:?}; expected an exact display_name, id, or alias match among {names:?}"
    ))
}

/// Query all features from `model.tree` in the live process.
pub(crate) fn list_model_features(world: &BddWorld) -> Vec<FeatureInfo> {
    world
        .client()
        .expect("wire client")
        .model()
        .tree()
        .expect("model.tree")
        .features
        .unwrap_or_default()
}

/// Assert that the live model contains at least `min` bodies (`body.list`).
pub(crate) fn assert_min_bodies(world: &BddWorld, min: usize) {
    let bodies = world
        .client()
        .expect("wire client")
        .body()
        .list(&EmptyObject::default())
        .expect("body.list")
        .bodies
        .unwrap_or_default();
    assert!(
        bodies.len() >= min,
        "expected >= {min} bodies in live document, got {}",
        bodies.len()
    );
}

/// Assert that `body.range_box` for `body_index` returns 3 finite min and max coordinates.
pub(crate) fn assert_body_range_box_finite(world: &BddWorld, body_index: i64) {
    let rb = world
        .client()
        .expect("wire client")
        .body()
        .range_box(&BodyRangeBoxArgs {
            body_index,
            ..Default::default()
        })
        .expect("body.range_box");
    let min = rb.min.unwrap_or_default();
    let max = rb.max.unwrap_or_default();
    assert!(
        min.len() == 3 && max.len() == 3 && min.iter().chain(&max).all(|v| v.is_finite()),
        "expected finite 3D range_box on body {body_index}, got min={min:?}, max={max:?}"
    );
}

/// Assert that `model.tree` contains at least `min` features.
pub(crate) fn assert_min_features(world: &BddWorld, min: usize) {
    let features = list_model_features(world);
    assert!(
        features.len() >= min,
        "expected >= {min} features in model.tree, got {}",
        features.len()
    );
}

/// Assert that `model.tree` contains a feature whose name or kind matches `needle` (case-insensitive).
pub(crate) fn assert_feature_present(world: &BddWorld, needle: &str) {
    let features = list_model_features(world);
    let low = needle.to_ascii_lowercase();
    assert!(
        features.iter().any(|f| {
            f.name.to_ascii_lowercase().contains(&low) || f.kind.to_ascii_lowercase().contains(&low)
        }),
        "expected feature matching {needle:?} in model.tree, got {:?}",
        features
            .iter()
            .map(|f| (&f.name, &f.kind))
            .collect::<Vec<_>>()
    );
}

/// Assert that at least one live AccessKit widget label matches `query`.
pub(crate) fn assert_widget_present(world: &BddWorld, query: &str) {
    let nodes = world.query_widgets().expect("query AT-SPI widgets");
    assert!(
        find_widget_by_name(&nodes, query).is_some(),
        "expected accessible widget matching {query:?} in {} node(s)",
        nodes.len()
    );
}

/// Assert that live AccessKit text or status bar text contains `needle` (case-insensitive).
pub(crate) fn assert_live_ui_text(world: &BddWorld, needle: &str) {
    let status = world
        .client()
        .expect("wire client")
        .status()
        .text()
        .expect("status.text")
        .text;
    let low = needle.to_ascii_lowercase();
    if status.to_ascii_lowercase().contains(&low) {
        return;
    }
    let nodes = world.query_widgets().expect("query AT-SPI widgets");
    let text = collect_accessible_text(&nodes);
    assert!(
        text.to_ascii_lowercase().contains(&low),
        "expected {needle:?} in status ({status:?}) or AccessKit text"
    );
}

/// Click a live UI widget by accessible label via OS input.
pub(crate) fn click_ui_widget(world: &mut BddWorld, label: &str) {
    world
        .click_widget(label)
        .unwrap_or_else(|e| panic!("click widget {label:?}: {e}"));
}

/// Send a named key via real native OS input (X11/Wayland, Win32, or macOS) on every platform.
pub(crate) fn send_key(world: &mut BddWorld, key: &str) {
    world
        .tap_key(key)
        .unwrap_or_else(|e| panic!("native tap key {key:?}: {e}"));
}
