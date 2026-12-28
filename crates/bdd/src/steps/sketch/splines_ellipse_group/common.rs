// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire RPC and OS input helpers for 2D Sketch spline, equation-curve, and ellipse steps.

use crate::mm_point;
use crate::world::BddWorld;
use oblikovati_api::wire::{AddSketchEntityArgs, SetSplineHandleArgs, SketchArgs};

pub(super) use super::super::shared::*;
pub(super) use super::super::shared_asserts::*;

pub(super) fn add_ellipse(world: &mut BddWorld, center: [f64; 2], major: &str, minor: &str) -> u64 {
    let sid = ensure_active_sketch(world);
    let reply = world
        .client()
        .expect("wire client")
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sid,
            kind: "ellipse".into(),
            points: Some(vec![mm_point(center)]),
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
    let encoded: Vec<Option<Vec<f64>>> = pts.iter().map(|p| mm_point(*p)).collect();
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
    match list.entities.as_deref().and_then(|e| {
        e.iter()
            .rev()
            .find(|ent| ent.kind.to_ascii_lowercase().contains("spline"))
    }) {
        Some(last) => last.id,
        None => add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]),
    }
}

pub(super) fn verify_dimensions_queried(world: &BddWorld) {
    let sid = active_sketch_index(world);
    let client = world.client().expect("wire client");
    let info = client
        .sketch()
        .get(&SketchArgs { sketch_index: sid })
        .expect("sketch.get");
    let dims = client
        .sketch()
        .dimensions(&SketchArgs { sketch_index: sid })
        .expect("sketch.dimensions")
        .dimensions
        .unwrap_or_default();
    assert!(
        info.healthy && info.index == sid && dims.iter().all(|d| d.value.is_finite()),
        "expected healthy sketch {sid} with finite dimensions, got {dims:?}"
    );
}
