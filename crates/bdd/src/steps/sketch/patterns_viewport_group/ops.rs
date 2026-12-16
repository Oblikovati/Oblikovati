// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire, OS-input, and AccessKit helpers for 2D Sketch patterns & viewport (#4306).

use crate::{a11y::find_widget_by_name, steps::shell::open_pinned_in_live_window, world::BddWorld};
use oblikovati_api::wire::{
    AddSketchEntityArgs, AddSketchPatternArgs, CreateSketchArgs, ExecuteCommandArgs, SketchArgs,
};

pub(super) fn active_sketch_index(world: &BddWorld) -> i64 {
    world.sketch.active_sketch_index.unwrap_or(0)
}

pub(super) fn open_fixture(world: &mut BddWorld, relative: &str) {
    open_pinned_in_live_window(world, relative);
    let idx = resolve_or_create_sketch(world);
    world
        .client()
        .expect("wire client")
        .sketch()
        .edit(&SketchArgs { sketch_index: idx })
        .expect("sketch.edit");
    sync_sketch_metrics(world, idx);
}

pub(super) fn ensure_active_sketch(world: &mut BddWorld) -> i64 {
    if world.process.is_none() {
        world.launch_app(&[]).expect("launch live oblikovati");
    }
    let idx = resolve_or_create_sketch(world);
    sync_sketch_metrics(world, idx);
    idx
}

fn resolve_or_create_sketch(world: &BddWorld) -> i64 {
    let client = world.client().expect("wire client");
    let listed = client.sketch().list().expect("sketch.list");
    if let Some(first) = listed.sketches.as_deref().and_then(|s| s.first()) {
        return first.index;
    }
    client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("sketch.create")
        .sketch_index
}

fn sync_sketch_metrics(world: &mut BddWorld, idx: i64) {
    let client = world.client().expect("wire client");
    let entities = client
        .sketch()
        .entities(&SketchArgs { sketch_index: idx })
        .expect("sketch.entities");
    let status = client
        .sketch()
        .constraint_status(&SketchArgs { sketch_index: idx })
        .expect("sketch.constraintStatus");
    world.sketch.active_sketch_index = Some(idx);
    world.sketch.entity_count = entities.entities.as_deref().map_or(0, <[_]>::len);
    world.sketch.last_dof = Some(status.dof);
}

pub(super) fn invoke_command(world: &mut BddWorld, id: &str) {
    ensure_active_sketch(world);
    world
        .client()
        .expect("wire client")
        .commands()
        .execute(&ExecuteCommandArgs { id: id.into() })
        .unwrap_or_else(|e| panic!("commands.execute({id:?}) failed: {e}"));
}

pub(super) fn click_ui(world: &mut BddWorld, label: &str) {
    world
        .click_widget(label)
        .unwrap_or_else(|e| panic!("click_widget({label:?}) failed: {e}"));
}

pub(super) fn tap_key(world: &mut BddWorld, key: &str) {
    world
        .tap_key(key)
        .unwrap_or_else(|e| panic!("tap_key({key:?}) failed: {e}"));
}

pub(super) fn scroll_viewport(world: &mut BddWorld, delta_y: i16) {
    world
        .scroll_at(400, 300, delta_y)
        .expect("scroll_at viewport");
}

pub(super) fn undo(world: &mut BddWorld) {
    world
        .client()
        .expect("wire client")
        .transactions()
        .undo()
        .expect("transactions.undo");
}

pub(super) fn redo(world: &mut BddWorld) {
    world
        .client()
        .expect("wire client")
        .transactions()
        .redo()
        .expect("transactions.redo");
}

pub(super) fn add_circular_pattern(world: &mut BddWorld, count: i64, angle: &str) {
    let idx = ensure_active_sketch(world);
    let ids = collect_entity_ids(world, idx);
    world
        .client()
        .expect("wire client")
        .pattern()
        .circular(&AddSketchPatternArgs {
            sketch_index: idx,
            kind: "circular".into(),
            entities: Some(ids),
            count,
            angle: angle.into(),
            center: Some(vec![0.0, 0.0]),
            ..Default::default()
        })
        .expect("pattern.circular");
}

pub(super) fn add_rectangular_pattern(
    world: &mut BddWorld,
    count1: i64,
    count2: i64,
    spacing1: &str,
    spacing2: &str,
) {
    let idx = ensure_active_sketch(world);
    let args = AddSketchPatternArgs {
        sketch_index: idx,
        kind: "rectangular".into(),
        entities: Some(collect_entity_ids(world, idx)),
        count1,
        count2,
        spacing1: spacing1.into(),
        spacing2: spacing2.into(),
        dir1: Some(vec![1.0, 0.0]),
        dir2: Some(vec![0.0, 1.0]),
        ..Default::default()
    };
    world
        .client()
        .expect("wire client")
        .pattern()
        .rectangular(&args)
        .expect("pattern.rectangular");
}

pub(super) fn add_polygon(world: &mut BddWorld, sides: i64, variant: &str) {
    let idx = ensure_active_sketch(world);
    world
        .client()
        .expect("wire client")
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: idx,
            kind: "polygon".into(),
            variant: variant.into(),
            sides,
            points: Some(vec![Some(vec![0.0, 0.0]), Some(vec![20.0, 0.0])]),
            ..Default::default()
        })
        .expect("sketch.addEntity(polygon)");
}

fn collect_entity_ids(world: &BddWorld, idx: i64) -> Vec<u64> {
    let listed = world
        .client()
        .expect("wire client")
        .sketch()
        .entities(&SketchArgs { sketch_index: idx })
        .expect("sketch.entities");
    listed
        .entities
        .unwrap_or_default()
        .into_iter()
        .map(|e| e.id)
        .collect()
}

pub(super) fn assert_widget_closed(world: &BddWorld, label: &str) {
    let nodes = world.query_widgets().expect("query_widgets");
    assert!(
        find_widget_by_name(&nodes, label).is_none(),
        "expected widget {label:?} to be closed"
    );
}

pub(super) fn assert_entities_present(world: &BddWorld) {
    let idx = active_sketch_index(world);
    let listed = world
        .client()
        .expect("wire client")
        .sketch()
        .entities(&SketchArgs { sketch_index: idx })
        .expect("sketch.entities");
    let count = listed.entities.as_deref().map_or(0, <[_]>::len);
    assert!(count > 0, "expected sketch entities to be present");
}

pub(super) fn assert_camera_valid(world: &BddWorld) {
    let cam = world
        .client()
        .expect("wire client")
        .view()
        .camera()
        .expect("view.camera");
    let mode = world
        .client()
        .expect("wire client")
        .view()
        .display_mode()
        .expect("view.display_mode");
    assert!(cam.fov.is_finite() && !mode.name.is_empty());
}

pub(super) fn assert_sketch_healthy(world: &BddWorld) {
    let idx = active_sketch_index(world);
    let client = world.client().expect("wire client");
    let info = client
        .sketch()
        .get(&SketchArgs { sketch_index: idx })
        .expect("sketch.get");
    let status = client
        .sketch()
        .constraint_status(&SketchArgs { sketch_index: idx })
        .expect("sketch.constraintStatus");
    assert!(info.healthy && status.dof >= 0, "expected healthy sketch");
}

pub(super) fn assert_status_ready(world: &BddWorld) {
    let client = world.client().expect("wire client");
    let inter = client.interaction().state().expect("interaction.state");
    let status = client.status().text().expect("status.text");
    assert!(
        !inter.busy && !status.text.is_empty(),
        "expected Ready status"
    );
}
