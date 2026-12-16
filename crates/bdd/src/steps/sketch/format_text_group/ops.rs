// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire, OS-input, and AccessKit helpers for 2D Sketch format & text steps (#4306).

use crate::{a11y::find_widget_by_name, steps::shell::open_pinned_in_live_window, world::BddWorld};
use oblikovati_api::wire::{
    AddTextArgs, CreateSketchArgs, ExecuteCommandArgs, SetSketchPropertyArgs, SetTextFontArgs,
    SketchArgs, SketchFormatModesView,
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

pub(super) fn set_format_mode(
    world: &mut BddWorld,
    construction: Option<bool>,
    centerline: Option<bool>,
    driven: Option<bool>,
) {
    ensure_active_sketch(world);
    let client = world.client().expect("wire client");
    let mut modes = client
        .sketch()
        .format_modes()
        .expect("sketch.formatModes")
        .modes;
    modes.construction = construction.unwrap_or(modes.construction);
    modes.centerline = centerline.unwrap_or(modes.centerline);
    modes.driven_dimension = driven.unwrap_or(modes.driven_dimension);
    let view = SketchFormatModesView { modes };
    client
        .sketch()
        .set_format_modes(&view)
        .expect("sketch.setFormatModes");
}

pub(super) fn add_text(world: &mut BddWorld, text: &str, height: &str) {
    let idx = ensure_active_sketch(world);
    world
        .client()
        .expect("wire client")
        .sketch()
        .add_text(&AddTextArgs {
            sketch_index: idx,
            anchor: Some(vec![0.0, 0.0]),
            text: text.into(),
            height: height.into(),
            ..Default::default()
        })
        .expect("sketch.addText");
}

pub(super) fn set_text_font(world: &mut BddWorld, family: &str) {
    let idx = ensure_active_sketch(world);
    let entity_id = first_entity_id(world, idx);
    world
        .client()
        .expect("wire client")
        .sketch()
        .set_text_font(&SetTextFontArgs {
            sketch_index: idx,
            entity_id,
            family: family.into(),
            path: String::new(),
        })
        .expect("sketch.setTextFont");
}

pub(super) fn set_sketch_property(world: &mut BddWorld, property: &str, value: &str) {
    let idx = ensure_active_sketch(world);
    world
        .client()
        .expect("wire client")
        .sketch()
        .set_property(&SetSketchPropertyArgs {
            sketch_index: idx,
            property: property.into(),
            value: value.into(),
        })
        .expect("sketch.setProperty");
}

fn first_entity_id(world: &BddWorld, idx: i64) -> u64 {
    let listed = world
        .client()
        .expect("wire client")
        .sketch()
        .entities(&SketchArgs { sketch_index: idx })
        .expect("sketch.entities");
    listed
        .entities
        .as_deref()
        .and_then(|s| s.first())
        .map_or(1, |e| e.id)
}

pub(super) fn assert_widget_closed(world: &BddWorld, label: &str) {
    let nodes = world.query_widgets().expect("query_widgets");
    assert!(
        find_widget_by_name(&nodes, label).is_none(),
        "expected widget {label:?} to be closed"
    );
}

pub(super) fn assert_format_modes_readable(world: &BddWorld) {
    let view = world
        .client()
        .expect("wire client")
        .sketch()
        .format_modes()
        .expect("sketch.formatModes");
    let idx = active_sketch_index(world);
    let info = world
        .client()
        .expect("wire client")
        .sketch()
        .get(&SketchArgs { sketch_index: idx })
        .expect("sketch.get");
    assert!(
        info.healthy && !info.name.is_empty(),
        "expected healthy sketch with format modes {:?}",
        view.modes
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

pub(super) fn assert_status_ready(world: &BddWorld) {
    let client = world.client().expect("wire client");
    let inter = client.interaction().state().expect("interaction.state");
    let status = client.status().text().expect("status.text");
    assert!(
        !inter.busy && !status.text.is_empty(),
        "expected Ready status"
    );
}
