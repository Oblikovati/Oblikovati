// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire, OS-input, and AccessKit helpers for 2D Sketch patterns & viewport (#4306).

use crate::world::BddWorld;
use oblikovati_api::wire::{AddSketchEntityArgs, AddSketchPatternArgs};

pub(super) use super::super::shared::*;
pub(super) use super::super::shared_asserts::*;

pub(super) fn scroll_viewport(world: &mut BddWorld, delta_y: i16) {
    world
        .scroll_at(400, 300, delta_y)
        .expect("scroll_at viewport");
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
