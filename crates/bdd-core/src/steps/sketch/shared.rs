// SPDX-License-Identifier: GPL-2.0-only
//! Deduplicated black-box wire RPC, fixture, and OS-input helpers shared across all
//! 9 2D Sketch BDD step groups (#4306).

use crate::steps::expect;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use oblikovati_api::wire::{
    ActivateDocumentArgs, CreateDocumentArgs, CreateSketchArgs, ExecuteCommandArgs, SketchArgs,
};

/// The position of the sketch that the scenario edits, else of the first sketch. Positions start
/// at 0, thus 0 is a sketch and not a missing value.
pub fn active_sketch_index(world: &BddWorld) -> i64 {
    if let Some(index) = world.sketch.active_sketch_index {
        return index;
    }
    let client = world.client().expect("wire client");
    let listed = client.sketch().list().expect("sketch.list").sketches;
    let first = listed.as_ref().and_then(|sketches| sketches.first());
    first
        .unwrap_or_else(|| {
            panic!("active sketch: expected a sketch in the document, got {listed:?}")
        })
        .index
}

pub fn edit_and_sync(world: &mut BddWorld, idx: i64) {
    world
        .client()
        .expect("wire client")
        .sketch()
        .edit(&SketchArgs { sketch_index: idx })
        .expect("sketch.edit");
    sync_sketch_metrics(world, idx);
    super::pick::look_at_sketch(world);
}

pub fn ensure_active_sketch(world: &mut BddWorld) -> i64 {
    if world.process.is_none() {
        world.launch_app(&[]).expect("launch live oblikovati");
    }
    ensure_part_document(world);
    let idx = resolve_or_create_sketch(world);
    edit_and_sync(world, idx);
    idx
}

/// A sketch needs an active Part document. The application starts at Home, a reused process has
/// no document, and another document type (Assembly/Drawing) cannot host a 2D sketch.
pub fn ensure_part_document(world: &mut BddWorld) {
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
    create_sketch_part(world);
}

pub fn create_sketch_part(world: &mut BddWorld) {
    let part = CreateDocumentArgs {
        type_: "part".into(),
        name: "SketchPart".into(),
        ..Default::default()
    };
    let created = world
        .client()
        .expect("wire client")
        .documents()
        .create(&part)
        .unwrap_or_else(|e| panic!("documents.create({part:?}) failed: {e}"));
    world.shell.active_document_id = Some(created.id);
    world.sketch.active_sketch_index = None;
}

pub fn resolve_or_create_sketch(world: &mut BddWorld) -> i64 {
    if world.process.is_none() {
        world.launch_app(&[]).expect("launch live oblikovati");
    }
    ensure_part_document(world);
    let client = world.client().expect("wire client");
    let listed = client.sketch().list().expect("sketch.list");
    let sketches = listed.sketches.as_deref().unwrap_or_default();
    if let Some(idx) = world
        .sketch
        .active_sketch_index
        .filter(|idx| sketches.iter().any(|s| s.index == *idx))
    {
        return idx;
    }
    if let Some(first) = sketches.first() {
        return first.index;
    }
    client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("sketch.create(xy)")
        .sketch_index
}

pub fn sync_sketch_metrics(world: &mut BddWorld, idx: i64) {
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

pub fn invoke_command(world: &mut BddWorld, id: &str) {
    ensure_active_sketch(world);
    trace::note_start(world);
    restart_command(world, id);
}

/// Start the command again after a step that had to stop it. The trace keeps its first start.
///
/// # Example
/// `restart_command(world, "Sketch.Scale")`
pub fn restart_command(world: &mut BddWorld, id: &str) {
    world
        .client()
        .expect("wire client")
        .commands()
        .execute(&ExecuteCommandArgs { id: id.into() })
        .unwrap_or_else(|e| panic!("commands.execute({id:?}) failed: {e}"));
}

pub fn invoke_tool(world: &mut BddWorld, command_id: &str) {
    invoke_command(world, command_id);
}

/// Open the ribbon tab `tab` and click the button `button`, as the user does.
///
/// # Example
/// `open_ribbon_tool(world, "Constrain", "Dimension")`
pub fn open_ribbon_tool(world: &mut BddWorld, tab: &str, button: &str) {
    // The commands of this tab change nothing, thus an Undo after them goes back to the start of
    // the earlier command.
    if tab != "Inspect" {
        trace::note_start(world);
    }
    expect::text_shown(world, &[tab]);
    click_ui(world, tab);
    expect::text_shown(world, &[button]);
    click_ui(world, button);
}

pub fn click_ui(world: &mut BddWorld, label: &str) {
    world
        .click_widget(label)
        .unwrap_or_else(|e| panic!("click_widget({label:?}) failed: {e}"));
}

pub fn tap_key(world: &mut BddWorld, key: &str) {
    world
        .tap_key(key)
        .unwrap_or_else(|e| panic!("tap_key({key:?}) failed: {e}"));
}

pub fn tap_key_step(world: &mut BddWorld, key: &str) {
    tap_key(world, key);
}
