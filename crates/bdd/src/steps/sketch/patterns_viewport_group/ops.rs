// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire, OS-input, and AccessKit helpers for 2D Sketch patterns & viewport (#4306).

use crate::world::BddWorld;
use oblikovati_api::wire::{AddSketchEntityArgs, AddSketchPatternArgs};

pub(super) use super::super::shared::*;
pub(super) use super::super::shared_asserts::*;
pub(super) use crate::steps::live_checks::assert_camera_valid;

pub(super) fn scroll_viewport(world: &mut BddWorld, delta_y: i16) {
    world
        .scroll_at(400, 300, delta_y)
        .expect("scroll_at viewport");
}

fn seed_entity_ids(world: &BddWorld, idx: i64) -> Vec<u64> {
    let entities = active_sketch_entities(world);
    if let Some(circle) = entities.iter().find(|e| e.kind == "circle") {
        return vec![circle.id];
    }
    collect_entity_ids(world, idx).into_iter().take(1).collect()
}

pub(super) fn add_circular_pattern(world: &mut BddWorld, count: i64, angle: &str) {
    let idx = ensure_active_sketch(world);
    let ids = seed_entity_ids(world, idx);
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
    let ids = seed_entity_ids(world, idx);
    let args = build_rect_pattern_args(idx, ids, [c1, c2], [s1, s2]);
    world
        .client()
        .expect("wire client")
        .pattern()
        .rectangular(&args)
        .expect("pattern.rectangular");
}

pub(super) fn close_pattern_panel(world: &mut BddWorld) {
    if world.click_widget("Cancel").is_err() {
        tap_key(world, "Escape");
    }
    let _ = crate::wait::wait_for(std::time::Duration::from_secs(2), || {
        let nodes = world.query_widgets().ok()?;
        nodes.iter().all(|n| n.name != "Cancel").then_some(())
    });
}

pub(super) fn select_first_entity(world: &mut BddWorld) {
    use super::super::pick::{self, Target};
    close_pattern_panel(world);
    pick::look_at_sketch(world);
    let pt = active_sketch_entities(world)
        .into_iter()
        .find_map(|e| {
            let pts = entity_points_cm(&e);
            match e.kind.as_str() {
                "circle" if !pts.is_empty() => Some([pts[0][0] + e.radius, pts[0][1]]),
                "line" if pts.len() >= 2 => {
                    Some([(pts[0][0] + pts[1][0]) * 0.5, (pts[0][1] + pts[1][1]) * 0.5])
                }
                _ => None,
            }
        });
    if let Some(p) = pt {
        pick::click(world, Target::At(p));
    }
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

pub(super) fn set_field(world: &mut BddWorld, label: &str, value: &str) {
    click_ui(world, label);
    press_ctrl(world, 'a');
    world
        .type_text(value)
        .unwrap_or_else(|e| panic!("type {value:?} into {label:?}: {e}"));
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
            points: Some(vec![Some(vec![0.0, 0.0]), Some(vec![2.0, 0.0])]),
            ..Default::default()
        })
        .expect("sketch.addEntity(polygon)");
}
