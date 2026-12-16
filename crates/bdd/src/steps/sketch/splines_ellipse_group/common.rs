// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire RPC and OS input helpers for 2D Sketch spline, equation-curve, and ellipse steps.

use crate::{steps::shell::open_pinned_in_live_window, world::BddWorld};
use oblikovati_api::wire::{
    AddSketchEntityArgs, CreateSketchArgs, ExecuteCommandArgs, SetSplineHandleArgs, SketchArgs,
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

pub(super) fn add_ellipse(world: &mut BddWorld, center: [f64; 2], major: &str, minor: &str) -> u64 {
    let sid = ensure_active_sketch(world);
    let reply = world
        .client()
        .expect("wire client")
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sid,
            kind: "ellipse".into(),
            points: Some(vec![Some(vec![center[0], center[1]])]),
            axis: Some(vec![1.0, 0.0]),
            major_radius: major.into(),
            minor_radius: minor.into(),
            ..Default::default()
        })
        .expect("sketch.addEntity(ellipse)");
    world.sketch.entity_count += 1;
    reply.entity_id
}

pub(super) fn add_spline(world: &mut BddWorld, kind: &str, pts: &[[f64; 2]]) -> u64 {
    let sid = ensure_active_sketch(world);
    let encoded: Vec<Option<Vec<f64>>> = pts.iter().map(|p| Some(vec![p[0], p[1]])).collect();
    let reply = world
        .client()
        .expect("wire client")
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sid,
            kind: kind.into(),
            points: Some(encoded),
            ..Default::default()
        })
        .expect("sketch.addEntity(spline)");
    world.sketch.entity_count += 1;
    reply.entity_id
}

pub(super) fn set_spline_handle_live(world: &mut BddWorld, active: bool, weight: f64) {
    let sid = ensure_active_sketch(world);
    let spline = last_or_seed_spline(world, sid);
    world
        .client()
        .expect("wire client")
        .sketch()
        .set_spline_handle(&SetSplineHandleArgs {
            sketch_index: sid,
            spline,
            fit_point_index: 0,
            active,
            tangent: Some(vec![1.0, 0.0]),
            weight,
        })
        .expect("sketch.setSplineHandle");
}

fn last_or_seed_spline(world: &mut BddWorld, sid: i64) -> u64 {
    let list = world
        .client()
        .expect("wire client")
        .sketch()
        .entities(&SketchArgs { sketch_index: sid })
        .expect("sketch.entities");
    match list.entities.as_deref().and_then(|e| e.last()) {
        Some(last) => last.id,
        None => add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]),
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

pub(super) fn verify_dimensions_queried(world: &BddWorld) {
    let sid = world.sketch.active_sketch_index.unwrap_or(0);
    let reply = world
        .client()
        .expect("wire client")
        .sketch()
        .dimensions(&SketchArgs { sketch_index: sid })
        .expect("sketch.dimensions");
    assert!(
        reply.dimensions.is_some(),
        "expected sketch dimensions response"
    );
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
