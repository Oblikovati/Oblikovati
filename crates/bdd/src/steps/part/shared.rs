// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box Part helpers and deduplicated cross-suite Solid-Model steps (#4305).

use crate::{
    a11y::find_widget_by_name,
    steps::shell::{capture_and_verify_vulkan_frame, open_pinned_in_live_window},
    world::BddWorld,
};
use cucumber::then;
use oblikovati_api::{
    json::{EmptyObject, JsonValue},
    wire::{
        AddFeatureArgs, AddSketchEntityArgs, BodyPhysicalPropertiesArgs, CreateDocumentArgs,
        CreateSketchArgs, ExecuteCommandArgs, ModelHealthArgs, ResolveThreadArgs, SelectArgs,
        ThreadTableQueryArgs, ValidateBodyArgs,
    },
};
use serde_json::{Value, json};

#[then("accepting reduces the part volume")]
fn then_accepting_reduces_part_volume(world: &mut BddWorld) {
    assert_volume_reduced(world);
}

/// Ensure a live `oblikovati` process is running with an active Part document.
pub(super) fn ensure_live_part(world: &mut BddWorld) {
    if world.process.is_some() {
        return;
    }
    world.launch_app(&[]).expect("launch live oblikovati");
    world
        .client()
        .expect("wire client")
        .documents()
        .create(&CreateDocumentArgs {
            type_: "part".into(),
            name: "BddPart".into(),
            ..Default::default()
        })
        .expect("documents.create(part)");
}

/// Open a pinned Part fixture in a live window and verify its model tree loads.
pub(super) fn open_part_fixture(world: &mut BddWorld, relative: &str) {
    open_pinned_in_live_window(world, relative);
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
    let client = world.client().expect("wire client");
    let segs = [
        ([0.0, 0.0], [w, 0.0]),
        ([w, 0.0], [w, h]),
        ([w, h], [0.0, h]),
        ([0.0, h], [0.0, 0.0]),
    ];
    for (p0, p1) in segs {
        client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: sid,
                kind: "line".into(),
                points: Some(vec![Some(vec![p0[0], p0[1]]), Some(vec![p1[0], p1[1]])]),
                ..Default::default()
            })
            .expect("sketch.addEntity(line)");
    }
}

/// Execute a Part command ID over the public wire API to activate its declarative panel/tool.
pub(super) fn open_part_panel(world: &mut BddWorld, command_id: &str, panel_title: &str) {
    ensure_live_part(world);
    let res = world
        .client()
        .expect("wire client")
        .commands()
        .execute(&ExecuteCommandArgs {
            id: command_id.into(),
        })
        .unwrap_or_else(|e| panic!("commands.execute({command_id}) failed: {e}"));
    assert!(res.ok, "commands.execute({command_id}) must return ok=true");
    world.part.active_dialog = Some(panel_title.to_owned());
}

/// Dismiss the active Part panel via real OS Escape key tap (or wire command on non-Linux).
pub(super) fn cancel_part_panel(world: &mut BddWorld) {
    tap_part_key(world, "Escape");
    world.part.active_dialog = None;
}

/// Confirm the active Part panel via real OS Return key tap.
pub(super) fn accept_part_panel(world: &mut BddWorld) {
    tap_part_key(world, "Return");
    world.part.active_dialog = None;
}

/// Tap a named OS key into the live window.
pub(super) fn tap_part_key(world: &mut BddWorld, key: &str) {
    ensure_live_part(world);
    #[cfg(target_os = "linux")]
    world
        .tap_key(key)
        .unwrap_or_else(|e| panic!("tap_key({key}) failed: {e}"));
    #[cfg(not(target_os = "linux"))]
    {
        let _ = key;
        panic!("tap_part_key requires Linux X11 native OS input");
    }
}

/// Type printable ASCII text into the focused live window control.
pub(super) fn type_part_text(world: &mut BddWorld, text: &str) {
    ensure_live_part(world);
    #[cfg(target_os = "linux")]
    world
        .type_text(text)
        .unwrap_or_else(|e| panic!("type_text({text:?}) failed: {e}"));
    #[cfg(not(target_os = "linux"))]
    {
        let _ = text;
        panic!("type_part_text requires Linux X11 native OS input");
    }
}

/// Locate an accessible widget via live AccessKit AT-SPI and left-click it.
pub(super) fn click_part_widget(world: &mut BddWorld, label: &str) {
    ensure_live_part(world);
    world
        .click_widget(label)
        .unwrap_or_else(|e| panic!("click_widget({label:?}) failed: {e}"));
}

/// Locate an accessible widget via live AccessKit AT-SPI and double-click it.
pub(super) fn double_click_part_widget(world: &mut BddWorld, label: &str) {
    ensure_live_part(world);
    world
        .double_click_widget(label)
        .unwrap_or_else(|e| panic!("double_click_widget({label:?}) failed: {e}"));
}

/// Assert an accessible widget or panel label is currently visible in live AccessKit.
pub(super) fn assert_widget_visible(world: &BddWorld, label: &str) {
    let node = world
        .find_widget(label)
        .unwrap_or_else(|e| panic!("expected accessible widget {label:?}: {e}"));
    assert!(
        !node.name.is_empty(),
        "accessible widget {label:?} must carry a label"
    );
}

/// Assert an accessible dialog or panel title is no longer present in live AccessKit.
pub(super) fn assert_panel_closed(world: &BddWorld, title: &str) {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    assert!(
        find_widget_by_name(&nodes, title).is_none(),
        "expected panel {title:?} to be closed"
    );
}

/// Add a parametric feature via `features.add` and record its returned feature ID.
pub(super) fn add_feature_wire(world: &mut BddWorld, kind: &str, params: Value) -> i64 {
    let args = JsonValue::parse(&params.to_string()).expect("encode feature args");
    let reply = world
        .client()
        .expect("wire client")
        .features()
        .add(&AddFeatureArgs {
            kind: kind.into(),
            args,
        })
        .unwrap_or_else(|e| panic!("features.add({kind}) failed: {e}"));
    let val: Value = serde_json::to_value(&reply).expect("decode feature reply");
    let id = val["id"]
        .as_i64()
        .or_else(|| val["feature"]["id"].as_i64())
        .expect("feature id in features.add reply");
    world.part.last_feature_id = Some(id);
    id
}

/// Snapshot primary body volume, surface area, and face count from real wire queries.
pub(super) fn snapshot_primary_body_metrics(world: &mut BddWorld) {
    let client = world.client().expect("wire client");
    let bodies = client
        .body()
        .list(&EmptyObject::default())
        .expect("body.list");
    let Some(first) = bodies.bodies.unwrap_or_default().into_iter().next() else {
        return;
    };
    let args = BodyPhysicalPropertiesArgs {
        body_index: 0,
        ..Default::default()
    };
    let props = client
        .body()
        .physical_properties(&args)
        .expect("body.physicalProperties");
    world.part.last_face_count = Some(first.faces);
    world.part.last_volume_cm3 = Some(props.volume_mm3 / 1000.0);
    world.part.last_area_cm2 = Some(props.surface_area_mm2 / 100.0);
}

/// Assert the primary solid body exists, validates cleanly, and has positive analytic volume/area.
pub(super) fn assert_valid_solid_body(world: &mut BddWorld) {
    let bodies = world
        .client()
        .expect("wire client")
        .body()
        .list(&EmptyObject::default())
        .expect("body.list");
    let first = bodies
        .bodies
        .unwrap_or_default()
        .into_iter()
        .next()
        .expect("solid body");
    assert!(first.faces > 0 && first.shells >= 1, "invalid body counts");
    validate_primary_body(world);
    snapshot_primary_body_metrics(world);
    assert!(world.part.last_volume_cm3.unwrap_or(0.0) > 0.0);
}

fn validate_primary_body(world: &BddWorld) {
    let args = ValidateBodyArgs {
        body_index: 0,
        check_level: 1,
    };
    let res = world
        .client()
        .expect("wire client")
        .body()
        .validate(&args)
        .expect("body.validate");
    assert!(res.valid, "body.validate reported invalid solid");
}

/// Assert the primary body volume strictly decreased relative to the last recorded baseline.
pub(super) fn assert_volume_reduced(world: &mut BddWorld) {
    let previous = world.part.last_volume_cm3;
    let props = world
        .client()
        .expect("wire client")
        .body()
        .physical_properties(&BodyPhysicalPropertiesArgs {
            body_index: 0,
            ..Default::default()
        })
        .expect("body.physicalProperties");
    let current = props.volume_mm3 / 1000.0;
    assert!(current > 0.0, "expected remaining solid volume > 0");
    if let Some(prev) = previous {
        assert!(
            current < prev,
            "expected cut to reduce volume: before={prev} cm3, after={current} cm3"
        );
    }
    world.part.last_volume_cm3 = Some(current);
}

/// Assert the document model health reports zero sick features.
pub(super) fn assert_model_healthy(world: &BddWorld) {
    let health = world
        .client()
        .expect("wire client")
        .analysis()
        .model_health(&ModelHealthArgs::default())
        .expect("analysis.modelHealth");
    assert_eq!(health.sick_count, 0, "expected 0 sick features");
}

/// Assert the model tree contains at least `min_features` features and at least `min_bodies` bodies.
pub(super) fn assert_model_tree_counts(world: &BddWorld, min_features: usize, min_bodies: i64) {
    let tree = world
        .client()
        .expect("wire client")
        .model()
        .tree()
        .expect("model.tree");
    let feat_count = tree.features.unwrap_or_default().len();
    assert!(
        feat_count >= min_features,
        "expected >= {min_features} features, got {feat_count}"
    );
    assert!(
        tree.bodies >= min_bodies,
        "expected >= {min_bodies} bodies, got {}",
        tree.bodies
    );
}

/// Select the first persistent face key on body 0 via `model.select` and return it.
pub(super) fn select_first_body_face(world: &mut BddWorld) -> String {
    let key = first_body_ref_key(world, true);
    world
        .client()
        .expect("wire client")
        .model()
        .select(&SelectArgs {
            refs: Some(vec![key.clone()]),
            ..Default::default()
        })
        .expect("model.select(face)");
    world.part.selected_entities = vec![key.clone()];
    key
}

/// Select the first persistent edge key on body 0 via `model.select` and return it.
pub(super) fn select_first_body_edge(world: &mut BddWorld) -> String {
    let key = first_body_ref_key(world, false);
    world
        .client()
        .expect("wire client")
        .model()
        .select(&SelectArgs {
            refs: Some(vec![key.clone()]),
            ..Default::default()
        })
        .expect("model.select(edge)");
    world.part.selected_entities = vec![key.clone()];
    key
}

fn first_body_ref_key(world: &BddWorld, want_face: bool) -> String {
    let keys = world
        .client()
        .expect("wire client")
        .model()
        .reference_keys()
        .expect("model.referenceKeys");
    let body = keys
        .bodies
        .unwrap_or_default()
        .into_iter()
        .next()
        .expect("body reference keys");
    let list = if want_face { body.faces } else { body.edges };
    list.unwrap_or_default()
        .into_iter()
        .next()
        .expect("persistent topology key")
        .key
}

/// Query thread table designations over `threads.tableQuery` and assert non-empty results.
pub(super) fn assert_thread_table_has_size(world: &BddWorld, thread_type: &str, size: &str) {
    let res = world
        .client()
        .expect("wire client")
        .threads()
        .table_query(&ThreadTableQueryArgs {
            thread_type: thread_type.into(),
            nominal_size: size.into(),
            ..Default::default()
        })
        .expect("threads.tableQuery");
    assert!(
        res.designations.is_some_and(|d| !d.is_empty()),
        "expected thread designations for {thread_type} {size}"
    );
}

/// Resolve a thread designation via `threads.resolve` and verify positive major diameter and pitch.
pub(super) fn assert_thread_resolves(world: &BddWorld, designation: &str, class: &str) {
    let info = world
        .client()
        .expect("wire client")
        .threads()
        .resolve(&ResolveThreadArgs {
            designation: designation.into(),
            class: class.into(),
            ..Default::default()
        })
        .expect("threads.resolve");
    assert!(
        info.major_diameter > 0.0 && info.pitch > 0.0,
        "expected positive major_diameter and pitch for {designation}"
    );
}

/// Trigger Undo over `transactions.undo` and assert the wire call succeeds.
pub(super) fn undo_part_wire(world: &BddWorld) {
    world
        .client()
        .expect("wire client")
        .transactions()
        .undo()
        .expect("transactions.undo");
}

/// Capture a live Vulkan frame for visual viewport/preview verification.
pub(super) fn verify_live_viewport(world: &mut BddWorld, tag: &str) {
    capture_and_verify_vulkan_frame(world, tag);
}
