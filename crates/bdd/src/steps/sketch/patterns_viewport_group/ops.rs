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

pub(super) fn add_rectangular_pattern(world: &mut BddWorld, c1: i64, c2: i64, s1: &str, s2: &str) {
    let idx = ensure_active_sketch(world);
    let args = build_rect_pattern_args(idx, collect_entity_ids(world, idx), [c1, c2], [s1, s2]);
    world
        .client()
        .expect("wire client")
        .pattern()
        .rectangular(&args)
        .expect("pattern.rectangular");
}

fn build_rect_pattern_args(
    idx: i64,
    ids: Vec<u64>,
    [c1, c2]: [i64; 2],
    [s1, s2]: [&str; 2],
) -> AddSketchPatternArgs {
    AddSketchPatternArgs {
        sketch_index: idx,
        kind: "rectangular".into(),
        entities: Some(ids),
        count1: c1,
        count2: c2,
        spacing1: s1.into(),
        spacing2: s2.into(),
        dir1: Some(vec![1.0, 0.0]),
        dir2: Some(vec![0.0, 1.0]),
        ..Default::default()
    }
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
