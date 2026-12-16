// SPDX-License-Identifier: GPL-2.0-only
//! Shared live black-box helpers for 3D Sketch curve/point BDD step modules,
//! delegating core operations to [`crate::steps::sketch3d::shared_live`].

use crate::{
    steps::{
        shell::{capture_and_verify_vulkan_frame, open_pinned_in_live_window},
        sketch3d::shared_live,
    },
    world::BddWorld,
};
use oblikovati_api::{
    types::{
        SKETCH3_D_ENTITY_ARC, SKETCH3_D_ENTITY_LINE, SKETCH3_D_ENTITY_POINT,
        SKETCH3_D_ENTITY_SPLINE,
    },
    wire::{AddSketch3DEntityResult, Sketch3DEntityInfo},
};

pub(in crate::steps::sketch3d) fn pts3(coords: &[[f64; 3]]) -> Option<Vec<Option<Vec<f64>>>> {
    Some(coords.iter().map(|p| Some(p.to_vec())).collect())
}

pub(in crate::steps::sketch3d) fn pts3_mm(coords: &[[f64; 3]]) -> Option<Vec<Option<Vec<f64>>>> {
    Some(
        coords
            .iter()
            .map(|p| Some(vec![p[0] * 0.1, p[1] * 0.1, p[2] * 0.1]))
            .collect(),
    )
}

pub(in crate::steps::sketch3d) fn ensure_active_sketch3d(world: &mut BddWorld) -> i64 {
    shared_live::ensure_active_sketch3d(world, None)
}

pub(in crate::steps::sketch3d) fn create_named_sketch3d(world: &mut BddWorld, name: &str) -> i64 {
    shared_live::create_and_edit_sketch3d(world, name)
}

pub(in crate::steps::sketch3d) fn sketch_index(world: &BddWorld) -> i64 {
    shared_live::active_sketch3d_index(world)
}

pub(in crate::steps::sketch3d) fn entities(world: &BddWorld) -> Vec<Sketch3DEntityInfo> {
    shared_live::sketch3d_entities(world, sketch_index(world))
}

pub(in crate::steps::sketch3d) fn count_kind(world: &BddWorld, kind: &str) -> usize {
    entities(world).iter().filter(|e| e.kind == kind).count()
}

pub(in crate::steps::sketch3d) fn record_entity_baseline(world: &mut BddWorld) {
    world.sketch.entity_count = entities(world).len();
}

pub(in crate::steps::sketch3d) fn add_point_mm(
    world: &mut BddWorld,
    pos: [f64; 3],
) -> AddSketch3DEntityResult {
    let idx = ensure_active_sketch3d(world);
    shared_live::add_entity_3d(
        world,
        idx,
        SKETCH3_D_ENTITY_POINT.0.as_ref(),
        pts3_mm(&[pos]),
        false,
    )
}

pub(in crate::steps::sketch3d) fn add_line_mm(
    world: &mut BddWorld,
    p0: [f64; 3],
    p1: [f64; 3],
    construction: bool,
) -> AddSketch3DEntityResult {
    let idx = ensure_active_sketch3d(world);
    shared_live::add_entity_3d(
        world,
        idx,
        SKETCH3_D_ENTITY_LINE.0.as_ref(),
        pts3_mm(&[p0, p1]),
        construction,
    )
}

pub(in crate::steps::sketch3d) fn add_arc_mm(
    world: &mut BddWorld,
    center: [f64; 3],
    start: [f64; 3],
    end: [f64; 3],
) -> AddSketch3DEntityResult {
    let idx = ensure_active_sketch3d(world);
    shared_live::add_entity_3d(
        world,
        idx,
        SKETCH3_D_ENTITY_ARC.0.as_ref(),
        pts3_mm(&[center, start, end]),
        false,
    )
}

pub(in crate::steps::sketch3d) fn add_spline_mm(
    world: &mut BddWorld,
    points: &[[f64; 3]],
    kind: &str,
) -> AddSketch3DEntityResult {
    let idx = ensure_active_sketch3d(world);
    let kind = if kind.is_empty() {
        SKETCH3_D_ENTITY_SPLINE.0.as_ref()
    } else {
        kind
    };
    shared_live::add_entity_3d(world, idx, kind, pts3_mm(points), false)
}

pub(in crate::steps::sketch3d) fn open_fixture_and_enter_sketch3d(
    world: &mut BddWorld,
    relative: &str,
) -> i64 {
    open_pinned_in_live_window(world, relative);
    ensure_active_sketch3d(world)
}

pub(in crate::steps::sketch3d) fn a11y_text(world: &BddWorld) -> String {
    shared_live::accessible_text(world)
}

pub(in crate::steps::sketch3d) fn assert_widget_visible(world: &BddWorld, label: &str) {
    shared_live::assert_widget_visible(world, label);
}

pub(in crate::steps::sketch3d) fn assert_widget_absent(world: &BddWorld, label: &str) {
    shared_live::assert_widget_absent(world, label);
}

pub(in crate::steps::sketch3d) fn assert_a11y_contains(world: &BddWorld, needle: &str) {
    shared_live::assert_accessible_contains(world, needle);
}

pub(in crate::steps::sketch3d) fn assert_a11y_absent(world: &BddWorld, needle: &str) {
    shared_live::assert_accessible_absent(world, needle);
}

pub(in crate::steps::sketch3d) fn click_control(world: &mut BddWorld, label: &str) {
    world
        .click_widget(label)
        .unwrap_or_else(|e| panic!("click widget {label:?}: {e}"));
}

pub(in crate::steps::sketch3d) fn click_viewport(world: &mut BddWorld, dx: i16, dy: i16) {
    shared_live::click_viewport_offset(world, dx, dy);
}

pub(in crate::steps::sketch3d) fn right_click_viewport(world: &mut BddWorld, dx: i16, dy: i16) {
    shared_live::right_click_viewport_offset(world, dx, dy);
}

pub(in crate::steps::sketch3d) fn double_click_viewport(world: &mut BddWorld, dx: i16, dy: i16) {
    shared_live::double_click_viewport_offset(world, dx, dy);
}

pub(in crate::steps::sketch3d) fn tap_key_checked(world: &mut BddWorld, key: &str) {
    world
        .tap_key(key)
        .unwrap_or_else(|e| panic!("tap key {key:?}: {e}"));
}

pub(in crate::steps::sketch3d) fn type_text_checked(world: &mut BddWorld, text: &str) {
    world
        .type_text(text)
        .unwrap_or_else(|e| panic!("type text {text:?}: {e}"));
}

pub(in crate::steps::sketch3d) fn verify_frame(world: &mut BddWorld, tag: &str) {
    capture_and_verify_vulkan_frame(world, tag);
}
