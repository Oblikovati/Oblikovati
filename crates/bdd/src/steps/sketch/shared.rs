// SPDX-License-Identifier: GPL-2.0-only
//! Deduplicated black-box wire RPC, fixture, and OS-input helpers shared across all
//! 9 2D Sketch BDD step groups (#4306).

use crate::{steps::shell::open_pinned_in_live_window, world::BddWorld};
use oblikovati_api::wire::{
    AddSketchEntityArgs, AllConstraintGlyphsVisibilityArgs, CreateSketchArgs, ExecuteCommandArgs,
    SketchArgs,
};

pub(super) fn active_sketch_index(world: &BddWorld) -> i64 {
    if let Some(id) = world.sketch.active_sketch_index.filter(|&id| id > 0) {
        return id;
    }
    world
        .client()
        .ok()
        .and_then(|c| c.sketch().list().ok())
        .and_then(|l| l.sketches?.first().map(|s| s.index))
        .filter(|&id| id > 0)
        .unwrap_or(1)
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

pub(super) fn open_sketch_fixture(world: &mut BddWorld, relative: &str) -> i64 {
    open_fixture(world, relative);
    active_sketch_index(world)
}

pub(super) fn ensure_active_sketch(world: &mut BddWorld) -> i64 {
    if world.process.is_none() {
        world.launch_app(&[]).expect("launch live oblikovati");
    }
    let idx = resolve_or_create_sketch(world);
    world
        .client()
        .expect("wire client")
        .sketch()
        .edit(&SketchArgs { sketch_index: idx })
        .expect("sketch.edit");
    sync_sketch_metrics(world, idx);
    idx
}

pub(super) fn resolve_or_create_sketch(world: &BddWorld) -> i64 {
    let client = world.client().expect("wire client");
    let listed = client.sketch().list().expect("sketch.list");
    if let Some(first) = listed.sketches.as_deref().and_then(|s| s.first()) {
        return world
            .sketch
            .active_sketch_index
            .filter(|&id| id > 0)
            .unwrap_or(first.index);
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

pub(super) fn sync_sketch_metrics(world: &mut BddWorld, idx: i64) {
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

pub(super) fn invoke_tool(world: &mut BddWorld, command_id: &str) {
    invoke_command(world, command_id);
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

pub(super) fn tap_key_step(world: &mut BddWorld, key: &str) {
    tap_key(world, key);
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

pub(super) fn undo_step(world: &mut BddWorld) {
    undo(world);
}

pub(super) fn redo(world: &mut BddWorld) {
    world
        .client()
        .expect("wire client")
        .transactions()
        .redo()
        .expect("transactions.redo");
}

pub(super) fn redo_step(world: &mut BddWorld) {
    redo(world);
}

pub(super) fn solve_active(world: &mut BddWorld) {
    let idx = ensure_active_sketch(world);
    let solved = world
        .client()
        .expect("wire client")
        .sketch()
        .solve(&SketchArgs { sketch_index: idx })
        .expect("sketch.solve");
    world.sketch.last_dof = Some(solved.dof);
}

pub(super) fn collect_entity_ids(world: &BddWorld, idx: i64) -> Vec<u64> {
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

pub(super) fn seed_line(world: &mut BddWorld, p0: [f64; 2], p1: [f64; 2]) -> u64 {
    let sid = ensure_active_sketch(world);
    let reply = world
        .client()
        .expect("wire client")
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sid,
            kind: "line".into(),
            points: Some(vec![Some(vec![p0[0], p0[1]]), Some(vec![p1[0], p1[1]])]),
            ..Default::default()
        })
        .expect("sketch.addEntity(line)");
    world.sketch.entity_count += 1;
    reply.entity_id
}

pub(super) fn set_sketch_glyphs_visible(world: &mut BddWorld, visible: bool) {
    let sid = ensure_active_sketch(world);
    world
        .client()
        .expect("wire client")
        .constrain()
        .set_all_glyphs_visible(&AllConstraintGlyphsVisibilityArgs {
            sketch_index: sid,
            visible,
        })
        .expect("constrain.setAllGlyphsVisible");
}
