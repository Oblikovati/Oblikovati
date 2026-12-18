// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire RPC, OS input, and AccessKit helpers for 2D Sketch primitive steps.

use crate::world::BddWorld;
use oblikovati_api::wire::{AddSketchEntityArgs, SketchArgs, SketchRectangleArgs};

pub(super) use super::super::shared::*;
pub(super) use super::super::shared_asserts::*;

pub(super) fn add_line(world: &mut BddWorld, p0: [f64; 2], p1: [f64; 2]) -> u64 {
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

pub(super) fn add_circle(world: &mut BddWorld, center: [f64; 2], radius: &str) -> u64 {
    let sid = ensure_active_sketch(world);
    let reply = world
        .client()
        .expect("wire client")
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sid,
            kind: "circle".into(),
            points: Some(vec![Some(vec![center[0], center[1]])]),
            radius: radius.into(),
            ..Default::default()
        })
        .expect("sketch.addEntity(circle)");
    world.sketch.entity_count += 1;
    reply.entity_id
}

pub(super) fn add_arc(world: &mut BddWorld, p0: [f64; 2], p1: [f64; 2], p2: [f64; 2]) -> u64 {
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

pub(super) fn add_point(world: &mut BddWorld, pt: [f64; 2]) -> u64 {
    let sid = ensure_active_sketch(world);
    let reply = world
        .client()
        .expect("wire client")
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sid,
            kind: "point".into(),
            points: Some(vec![Some(vec![pt[0], pt[1]])]),
            ..Default::default()
        })
        .expect("sketch.addEntity(point)");
    world.sketch.entity_count += 1;
    reply.entity_id
}

pub(super) fn add_rectangle(world: &mut BddWorld, width: &str, height: &str) -> i64 {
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

pub(super) fn verify_profiles_present(world: &BddWorld) {
    let sid = active_sketch_index(world);
    let reply = world
        .client()
        .expect("wire client")
        .sketch()
        .profiles(&SketchArgs { sketch_index: sid })
        .expect("sketch.profiles");
    let count = reply.profiles.as_ref().map_or(0, Vec::len);
    assert!(count > 0, "expected at least one closed sketch profile");
}
