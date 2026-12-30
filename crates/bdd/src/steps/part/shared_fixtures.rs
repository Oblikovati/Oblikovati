// SPDX-License-Identifier: GPL-2.0-only
//! Shared live Part document, fixture, sketch, and primitive solid setup helpers (#4305).

use crate::mm_point;
use crate::{
    steps::{
        part::shared::{add_feature_wire, snapshot_primary_body_metrics, tap_part_key},
        shell::{open_document_wire, open_pinned_in_live_window},
    },
    world::BddWorld,
};
use oblikovati_api::{
    json::EmptyObject,
    wire::{
        ActivateDocumentArgs, AddSketchEntityArgs, CreateDocumentArgs, CreateSketchArgs,
        ImportRequest,
    },
};
use serde_json::json;

/// Ensure a live `oblikovati` process is running with an active Part document.
pub(super) fn ensure_live_part(world: &mut BddWorld) {
    if world.process.is_none() {
        new_part(world);
        return;
    }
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
        world.sketch.active_sketch_index = None;
        return;
    }
    new_part(world);
}

/// Make an empty Part document the active document.
pub(super) fn new_part(world: &mut BddWorld) {
    if world.process.is_none() {
        world.launch_app(&[]).expect("launch live oblikovati");
    }
    let created = world
        .client()
        .expect("wire client")
        .documents()
        .create(&CreateDocumentArgs {
            type_: "part".into(),
            name: "BddPart".into(),
            ..Default::default()
        })
        .expect("documents.create(part)");
    world.shell.active_document_id = Some(created.id);
    world.sketch.active_sketch_index = None;
}

/// Open a pinned Part fixture in a live window and verify its model tree loads. An application that
/// runs already stays, because an earlier step can have loaded a project in it.
pub(super) fn open_part_fixture(world: &mut BddWorld, relative: &str) {
    if world.process.is_some() {
        let fixture = world.copy_pinned_fixture(relative);
        open_document_wire(world, &fixture.expect("copy pinned fixture"));
        world.sketch.active_sketch_index = None;
    } else {
        open_pinned_in_live_window(world, relative);
    }
    let tree = world
        .client()
        .expect("wire client")
        .model()
        .tree()
        .expect("model.tree");
    assert!(
        !tree.document.is_empty(),
        "expected loaded Part document name"
    );
    // The click that gives the keyboard to a new window can select an edge in the middle of the view,
    // and the next command would take it.
    tap_part_key(world, "Escape");
    snapshot_primary_body_metrics(world);
}

/// Ensure the active Part has at least one valid solid body, authoring a 20 mm cube if empty.
pub(super) fn ensure_live_solid_box(world: &mut BddWorld) {
    ensure_live_part(world);
    let bodies = world
        .client()
        .expect("wire client")
        .body()
        .list(&EmptyObject::default())
        .expect("body.list");
    if bodies.bodies.is_some_and(|list| !list.is_empty()) {
        snapshot_primary_body_metrics(world);
        return;
    }
    let sid = ensure_live_sketch_rect(world);
    add_feature_wire(
        world,
        "extrude",
        json!({ "sketchIndex": sid, "distance": "20 mm" }),
    );
    snapshot_primary_body_metrics(world);
}

/// Ensure an active 2D rectangular sketch exists on XY and return its sketch index.
pub(super) fn ensure_live_sketch_rect(world: &mut BddWorld) -> i64 {
    ensure_live_part(world);
    if let Some(sid) = world.sketch.active_sketch_index {
        return sid;
    }
    let sid = world
        .client()
        .expect("wire client")
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("sketch.create(xy)")
        .sketch_index;
    draw_rect_entities(world, sid, 20.0, 20.0);
    world.sketch.active_sketch_index = Some(sid);
    world.sketch.entity_count = 4;
    sid
}

fn draw_rect_entities(world: &BddWorld, sid: i64, w: f64, h: f64) {
    let segs = [
        ([0.0, 0.0], [w, 0.0]),
        ([w, 0.0], [w, h]),
        ([w, h], [0.0, h]),
        ([0.0, h], [0.0, 0.0]),
    ];
    add_sketch_lines(world, sid, &segs);
}

/// Ensure the active Part contains a tapered solid (revolved frustum / conical outer face).
pub(super) fn ensure_live_conical_solid(world: &mut BddWorld) {
    ensure_live_part(world);
    let bodies = world
        .client()
        .expect("wire client")
        .body()
        .list(&EmptyObject::default())
        .expect("body.list");
    if bodies.bodies.is_some_and(|list| !list.is_empty()) {
        snapshot_primary_body_metrics(world);
        return;
    }
    let sid = create_tapered_revolve_sketch(world);
    let axis_id = world
        .client()
        .expect("wire client")
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sid,
            kind: "line".into(),
            points: Some(vec![mm_point([0.0, 0.0]), mm_point([0.0, 48.0])]),
            construction: true,
            ..Default::default()
        })
        .expect("sketch.add_entity(axis)")
        .entity_id;
    add_feature_wire(
        world,
        "revolve",
        json!({ "sketchIndex": sid, "angle": "360 deg", "axisRef": format!("entity/{axis_id}") }),
    );
    snapshot_primary_body_metrics(world);
}

fn create_tapered_revolve_sketch(world: &mut BddWorld) -> i64 {
    let sid = create_xy_sketch(world);
    // Right trapezoid revolved about Y axis produces an outer conical frustum face.
    let segs = [
        ([0.0, 0.0], [10.0, 0.0]),
        ([10.0, 0.0], [6.0, 48.0]),
        ([6.0, 48.0], [0.0, 48.0]),
        ([0.0, 48.0], [0.0, 0.0]),
    ];
    add_sketch_lines(world, sid, &segs);
    world.sketch.active_sketch_index = Some(sid);
    sid
}

fn create_xy_sketch(world: &BddWorld) -> i64 {
    world
        .client()
        .expect("wire client")
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("sketch.create(xy)")
        .sketch_index
}

fn add_sketch_lines(world: &BddWorld, sid: i64, segs: &[([f64; 2], [f64; 2])]) {
    let client = world.client().expect("wire client");
    for &(p0, p1) in segs {
        client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: sid,
                kind: "line".into(),
                points: Some(vec![mm_point(p0), mm_point(p1)]),
                ..Default::default()
            })
            .expect("sketch.addEntity(line)");
    }
}

/// Import `relative` as a body of the active part, with the format of its file extension.
pub(in crate::steps::part) fn import_into_part(world: &mut BddWorld, relative: &str) {
    let source = world.copy_pinned_fixture(relative).expect("stage import");
    let format = match source.extension().and_then(|extension| extension.to_str()) {
        Some("stl") => "stl",
        Some("stp" | "step") => "step",
        other => panic!("import {relative:?}: expected an .stl or .stp file, got {other:?}"),
    };
    let request = ImportRequest {
        path: source.to_string_lossy().into_owned(),
        format: format.into(),
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    let imported = client.documents().import(&request);
    let imported = imported.expect("documents.import");
    assert!(imported.body_count > 0, "import {relative:?}: {imported:?}");
}
