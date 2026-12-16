// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire RPC and OS input helpers for 2D Sketch slots and modify steps.

use crate::{steps::shell::open_pinned_in_live_window, world::BddWorld};
use oblikovati_api::wire::{
    AddSketchEntityArgs, CreateSketchArgs, ExecuteCommandArgs, OffsetSketchArgs, SketchArgs,
    SketchRectangleArgs,
};

pub(super) fn ensure_active_sketch(world: &mut BddWorld) -> i64 {
    if world.process.is_none() {
        world.launch_app(&[]).expect("launch live oblikovati");
    }
    let sid = resolve_or_create_sketch(world);
    world
        .client()
        .expect("wire client")
        .sketch()
        .edit(&SketchArgs { sketch_index: sid })
        .expect("sketch.edit");
    world.sketch.active_sketch_index = Some(sid);
    sid
}

fn resolve_or_create_sketch(world: &BddWorld) -> i64 {
    let client = world.client().expect("wire client");
    let listed = client.sketch().list().expect("sketch.list");
    if listed.sketches.as_ref().is_some_and(|s| !s.is_empty()) {
        return world.sketch.active_sketch_index.unwrap_or(0);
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

pub(super) fn open_sketch_fixture(world: &mut BddWorld, relative: &str) -> i64 {
    open_pinned_in_live_window(world, relative);
    let sid = ensure_active_sketch(world);
    let entities = world
        .client()
        .expect("wire client")
        .sketch()
        .entities(&SketchArgs { sketch_index: sid })
        .expect("sketch.entities");
    world.sketch.entity_count = entities.entities.as_ref().map_or(0, Vec::len);
    sid
}

pub(super) fn invoke_tool(world: &mut BddWorld, command_id: &str) {
    ensure_active_sketch(world);
    world
        .client()
        .expect("wire client")
        .commands()
        .execute(&ExecuteCommandArgs {
            id: command_id.into(),
        })
        .unwrap_or_else(|e| panic!("commands.execute({command_id}) failed: {e}"));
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

pub(super) fn seed_arc(world: &mut BddWorld, p0: [f64; 2], p1: [f64; 2], p2: [f64; 2]) -> u64 {
    let sid = ensure_active_sketch(world);
    let reply = world
        .client()
        .expect("wire client")
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sid,
            kind: "arc".into(),
            points: Some(vec![
                Some(vec![p0[0], p0[1]]),
                Some(vec![p1[0], p1[1]]),
                Some(vec![p2[0], p2[1]]),
            ]),
            ..Default::default()
        })
        .expect("sketch.addEntity(arc)");
    world.sketch.entity_count += 1;
    reply.entity_id
}

pub(super) fn seed_rectangle(world: &mut BddWorld, width: &str, height: &str) -> i64 {
    let sid = ensure_active_sketch(world);
    let reply = world
        .client()
        .expect("wire client")
        .sketch()
        .rectangle(&SketchRectangleArgs {
            sketch_index: sid,
            width: width.into(),
            height: height.into(),
        })
        .expect("sketch.rectangle");
    world.sketch.entity_count += 4;
    reply.profiles
}

pub(super) fn offset_active(world: &mut BddWorld, distance: &str) {
    let sid = ensure_active_sketch(world);
    let entity = first_or_seed_line(world, sid);
    world
        .client()
        .expect("wire client")
        .sketch()
        .offset(&OffsetSketchArgs {
            sketch_index: sid,
            entity,
            distance: distance.into(),
            ..Default::default()
        })
        .expect("sketch.offset");
}

fn first_or_seed_line(world: &mut BddWorld, sid: i64) -> u64 {
    let list = world
        .client()
        .expect("wire client")
        .sketch()
        .entities(&SketchArgs { sketch_index: sid })
        .expect("sketch.entities");
    match list.entities.as_deref().and_then(|e| e.first()) {
        Some(first) => first.id,
        None => seed_line(world, [0.0, 0.0], [10.0, 0.0]),
    }
}

pub(super) fn solve_active(world: &mut BddWorld) {
    let sid = ensure_active_sketch(world);
    world
        .client()
        .expect("wire client")
        .sketch()
        .solve(&SketchArgs { sketch_index: sid })
        .expect("sketch.solve");
}

pub(super) fn undo_step(world: &mut BddWorld) {
    world
        .client()
        .expect("wire client")
        .transactions()
        .undo()
        .expect("transactions.undo");
}

pub(super) fn redo_step(world: &mut BddWorld) {
    world
        .client()
        .expect("wire client")
        .transactions()
        .redo()
        .expect("transactions.redo");
}

pub(super) fn tap_key_step(world: &mut BddWorld, key: &str) {
    world
        .tap_key(key)
        .unwrap_or_else(|e| panic!("tap_key({key}) failed: {e}"));
}

pub(super) fn verify_entities_min(world: &BddWorld, min_count: usize) {
    let sid = world.sketch.active_sketch_index.unwrap_or(0);
    let reply = world
        .client()
        .expect("wire client")
        .sketch()
        .entities(&SketchArgs { sketch_index: sid })
        .expect("sketch.entities");
    let count = reply.entities.as_ref().map_or(0, Vec::len);
    assert!(
        count >= min_count,
        "expected >= {min_count} sketch entities, got {count}"
    );
}

pub(super) fn verify_sketch_status_ready(world: &BddWorld) {
    let sid = world.sketch.active_sketch_index.unwrap_or(0);
    let client = world.client().expect("wire client");
    let info = client
        .sketch()
        .get(&SketchArgs { sketch_index: sid })
        .expect("sketch.get");
    assert_eq!(info.index, sid, "expected active sketch index {sid}");
    let status = client.status().text().expect("status.text");
    assert!(!status.text.is_empty(), "expected non-empty status text");
}

pub(super) fn verify_dof_queried(world: &BddWorld) {
    let sid = world.sketch.active_sketch_index.unwrap_or(0);
    let status = world
        .client()
        .expect("wire client")
        .sketch()
        .constraint_status(&SketchArgs { sketch_index: sid })
        .expect("sketch.constraintStatus");
    assert!(status.dof >= 0, "expected non-negative DOF");
}

pub(super) fn verify_undo_state(world: &BddWorld) {
    let state = world
        .client()
        .expect("wire client")
        .transactions()
        .state()
        .expect("transactions.state");
    assert!(
        state.can_undo || state.can_redo,
        "expected active undo or redo history after transaction step"
    );
}
