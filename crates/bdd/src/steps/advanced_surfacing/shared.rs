// SPDX-License-Identifier: GPL-2.0-only
//! Deduplicated cross-suite Advanced Surfacing black-box helpers (#4304).

use crate::{
    a11y::{collect_accessible_text, find_widget_by_name},
    world::BddWorld,
};
use oblikovati_api::{
    json::{EmptyObject, JsonValue},
    wire::{
        AddFeatureArgs, BodyRangeBoxArgs, CommandLineResult, CreateDocumentArgs,
        ExecuteCommandArgs, FeatureInfo, RenameFeatureArgs, SubmitCommandLineArgs,
    },
};
use serde_json::{Value, json};

/// Ensure a live `oblikovati` process and at least one Part document are open.
pub(crate) fn ensure_part_doc(world: &mut BddWorld) {
    ensure_live_process(world);
    let docs = world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list");
    if !docs.documents.unwrap_or_default().is_empty() {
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
const SUPPORTED_PRIMITIVES: &str =
    "cube|box -> freeformBox, sphere|ball|quadball -> freeformQuadBall, plane -> freeformPlane";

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
    let reply = add_feature(world, wire_kind, payload);
    let id = reply["id"].as_u64().unwrap_or_else(|| {
        panic!("features.add({wire_kind}) reply {reply}: expected a numeric \"id\" field")
    });
    rename_feature(world, id, name);
    assert_feature_named(world, id, name);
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

/// Create a 3D NURBS CV curve (`cvCurve`) in the active Part document.
pub(crate) fn create_cv_curve(world: &mut BddWorld, _name: &str, pts: &[[f64; 3]]) {
    let payload = json!({
        "points": pts,
        "degree": 3
    });
    add_feature(world, "cvCurve", payload);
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
