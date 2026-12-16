// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire RPC and OS input helpers for 2D Sketch slots and modify steps.

use crate::world::BddWorld;
use oblikovati_api::wire::{
    AddSketchEntityArgs, OffsetSketchArgs, SketchArgs, SketchRectangleArgs,
};

pub(super) use super::super::shared::*;
pub(super) use super::super::shared_asserts::*;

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
