// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire, OS-input, and AccessKit helpers for 2D Sketch dimension steps (#4306).

use crate::{
    a11y::{collect_accessible_text, find_widget_by_name},
    steps::shell::open_pinned_in_live_window,
    world::BddWorld,
};
use oblikovati_api::wire::{
    AddDimensionArgs, CreateSketchArgs, DeleteSketchDimensionArgs, DriveDimensionArgs,
    ExecuteCommandArgs, MoveSketchDimensionArgs, SketchArgs,
};

pub(super) fn active_sketch_index(world: &BddWorld) -> i64 {
    world.sketch.active_sketch_index.unwrap_or(0)
}

pub(super) fn open_fixture(world: &mut BddWorld, relative: &str) {
    open_pinned_in_live_window(world, relative);
    enter_first_sketch(world);
}

pub(super) fn ensure_active_sketch(world: &mut BddWorld) -> i64 {
    if world.process.is_none() {
        world.launch_app(&[]).expect("launch live oblikovati");
    }
    let idx = resolve_or_create_sketch(world);
    sync_sketch_metrics(world, idx);
    idx
}

fn enter_first_sketch(world: &mut BddWorld) {
    let idx = resolve_or_create_sketch(world);
    world
        .client()
        .expect("wire client")
        .sketch()
        .edit(&SketchArgs { sketch_index: idx })
        .expect("sketch.edit");
    sync_sketch_metrics(world, idx);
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

pub(super) fn type_value(world: &mut BddWorld, text: &str) {
    world
        .type_text(text)
        .unwrap_or_else(|e| panic!("type_text({text:?}) failed: {e}"));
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

pub(super) fn add_dimension(
    world: &mut BddWorld,
    kind: &str,
    orientation: &str,
    expression: &str,
    driven: bool,
) {
    let idx = ensure_active_sketch(world);
    let args = AddDimensionArgs {
        sketch_index: idx,
        kind: kind.into(),
        entities: Some(collect_entity_ids(world, idx)),
        expression: expression.into(),
        orientation: orientation.into(),
        driven,
        ..Default::default()
    };
    world
        .client()
        .expect("wire client")
        .dimension()
        .add(&args)
        .unwrap_or_else(|e| panic!("dimension.add({kind}) failed: {e}"));
}

pub(super) fn drive_dimension(
    world: &mut BddWorld,
    expression: &str,
    set_driven: bool,
    driven: bool,
) {
    let idx = ensure_active_sketch(world);
    world
        .client()
        .expect("wire client")
        .dimension()
        .edit(&DriveDimensionArgs {
            sketch_index: idx,
            dimension_index: 0,
            expression: expression.into(),
            set_driven,
            driven,
            ..Default::default()
        })
        .expect("dimension.edit");
}

pub(super) fn delete_dimension(world: &mut BddWorld) {
    let idx = ensure_active_sketch(world);
    world
        .client()
        .expect("wire client")
        .dimension()
        .delete(&DeleteSketchDimensionArgs {
            sketch_index: idx,
            dimension_index: 0,
        })
        .expect("dimension.delete");
}

pub(super) fn move_dimension(world: &mut BddWorld, x: f64, y: f64) {
    let idx = ensure_active_sketch(world);
    world
        .client()
        .expect("wire client")
        .dimension()
        .move_(&MoveSketchDimensionArgs {
            sketch_index: idx,
            dimension_index: 0,
            text_point: Some(vec![x, y]),
        })
        .expect("dimension.move");
}

pub(super) fn auto_dimension(world: &mut BddWorld) {
    let idx = ensure_active_sketch(world);
    world
        .client()
        .expect("wire client")
        .sketch()
        .auto_dimension(&SketchArgs { sketch_index: idx })
        .expect("sketch.autoDimension");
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
        .take(2)
        .map(|e| e.id)
        .collect()
}

pub(super) fn assert_ui_or_status_contains(world: &BddWorld, needle: &str) {
    let nodes = world.query_widgets().expect("query_widgets");
    let a11y = collect_accessible_text(&nodes);
    let status = world
        .client()
        .expect("wire client")
        .status()
        .text()
        .expect("status.text");
    let needle_low = needle.to_lowercase();
    assert!(
        a11y.to_lowercase().contains(&needle_low)
            || status.text.to_lowercase().contains(&needle_low),
        "expected {needle:?} in UI ({a11y:?}) or status ({:?})",
        status.text
    );
}

pub(super) fn assert_widget_closed(world: &BddWorld, label: &str) {
    let nodes = world.query_widgets().expect("query_widgets");
    assert!(
        find_widget_by_name(&nodes, label).is_none(),
        "expected widget {label:?} to be closed"
    );
}

pub(super) fn assert_dimensions_present(world: &BddWorld) {
    let idx = active_sketch_index(world);
    let dims = world
        .client()
        .expect("wire client")
        .sketch()
        .dimensions(&SketchArgs { sketch_index: idx })
        .expect("sketch.dimensions");
    let count = dims.dimensions.as_deref().map_or(0, <[_]>::len);
    assert!(count > 0, "expected at least one sketch dimension");
}

pub(super) fn assert_dimension_matches(world: &BddWorld, needle: &str) {
    let idx = active_sketch_index(world);
    let dims = world
        .client()
        .expect("wire client")
        .sketch()
        .dimensions(&SketchArgs { sketch_index: idx })
        .expect("sketch.dimensions");
    let list = dims.dimensions.unwrap_or_default();
    let matched = list.iter().any(|d| {
        d.name.contains(needle) || d.expression.contains(needle) || d.kind.contains(needle)
    });
    assert!(
        matched,
        "expected dimension matching {needle:?}, got {list:?}"
    );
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
