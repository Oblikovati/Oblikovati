// SPDX-License-Identifier: GPL-2.0-only
//! Shared live black-box helpers (`oblikovati-api` wire client + OS input + AccessKit)
//! for 3D Sketch curve/point BDD step modules.

use crate::{
    a11y::{collect_accessible_text, find_widget_by_name},
    steps::shell::{capture_and_verify_vulkan_frame, open_pinned_in_live_window},
    world::BddWorld,
};
use oblikovati_api::{
    types::{
        SKETCH3_D_ENTITY_ARC, SKETCH3_D_ENTITY_LINE, SKETCH3_D_ENTITY_POINT,
        SKETCH3_D_ENTITY_SPLINE,
    },
    wire::{
        AddSketch3DEntityArgs, AddSketch3DEntityResult, CreateSketch3DArgs, Sketch3DArgs,
        Sketch3DEntityInfo,
    },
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
    let client = world.client().expect("wire client");
    let s3d = client.sketch3_d();
    let sketches = s3d
        .list()
        .expect("sketch3d.list")
        .sketches
        .unwrap_or_default();
    let idx = if let Some(id) = world.sketch.active_sketch3d_id
        && sketches.iter().any(|s| s.index == id)
    {
        id
    } else if let Some(first) = sketches.first() {
        first.index
    } else {
        s3d.create(&CreateSketch3DArgs::default())
            .expect("sketch3d.create")
            .sketch_index
    };
    s3d.edit(&Sketch3DArgs { sketch_index: idx })
        .expect("sketch3d.edit");
    world.sketch.active_sketch3d_id = Some(idx);
    idx
}

pub(in crate::steps::sketch3d) fn create_named_sketch3d(world: &mut BddWorld, name: &str) -> i64 {
    let client = world.client().expect("wire client");
    let s3d = client.sketch3_d();
    let created = s3d
        .create(&CreateSketch3DArgs { name: name.into() })
        .expect("sketch3d.create");
    s3d.edit(&Sketch3DArgs {
        sketch_index: created.sketch_index,
    })
    .expect("sketch3d.edit");
    world.sketch.active_sketch3d_id = Some(created.sketch_index);
    created.sketch_index
}

pub(in crate::steps::sketch3d) fn sketch_index(world: &BddWorld) -> i64 {
    if let Some(idx) = world.sketch.active_sketch3d_id {
        return idx;
    }
    let client = world.client().expect("wire client");
    let sketches = client
        .sketch3_d()
        .list()
        .expect("sketch3d.list")
        .sketches
        .unwrap_or_default();
    sketches
        .last()
        .expect("expected at least one 3D sketch")
        .index
}

pub(in crate::steps::sketch3d) fn entities(world: &BddWorld) -> Vec<Sketch3DEntityInfo> {
    let idx = sketch_index(world);
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .entities(&Sketch3DArgs { sketch_index: idx })
        .expect("sketch3d.entities")
        .entities
        .unwrap_or_default()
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
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_entity(&AddSketch3DEntityArgs {
            sketch_index: idx,
            kind: SKETCH3_D_ENTITY_POINT.0.into_owned(),
            points: pts3_mm(&[pos]),
            ..Default::default()
        })
        .expect("sketch3d.addEntity(point)")
}

pub(in crate::steps::sketch3d) fn add_line_mm(
    world: &mut BddWorld,
    p0: [f64; 3],
    p1: [f64; 3],
    construction: bool,
) -> AddSketch3DEntityResult {
    let idx = ensure_active_sketch3d(world);
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_entity(&AddSketch3DEntityArgs {
            sketch_index: idx,
            kind: SKETCH3_D_ENTITY_LINE.0.into_owned(),
            points: pts3_mm(&[p0, p1]),
            construction,
            ..Default::default()
        })
        .expect("sketch3d.addEntity(line)")
}

pub(in crate::steps::sketch3d) fn add_arc_mm(
    world: &mut BddWorld,
    center: [f64; 3],
    start: [f64; 3],
    end: [f64; 3],
) -> AddSketch3DEntityResult {
    let idx = ensure_active_sketch3d(world);
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_entity(&AddSketch3DEntityArgs {
            sketch_index: idx,
            kind: SKETCH3_D_ENTITY_ARC.0.into_owned(),
            points: pts3_mm(&[center, start, end]),
            ..Default::default()
        })
        .expect("sketch3d.addEntity(arc)")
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
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_entity(&AddSketch3DEntityArgs {
            sketch_index: idx,
            kind: kind.to_owned(),
            points: pts3_mm(points),
            ..Default::default()
        })
        .expect("sketch3d.addEntity(spline)")
}

pub(in crate::steps::sketch3d) fn open_fixture_and_enter_sketch3d(
    world: &mut BddWorld,
    relative: &str,
) -> i64 {
    open_pinned_in_live_window(world, relative);
    ensure_active_sketch3d(world)
}

pub(in crate::steps::sketch3d) fn a11y_text(world: &BddWorld) -> String {
    let nodes = world.query_widgets().expect("query accessible widgets");
    collect_accessible_text(&nodes)
}

pub(in crate::steps::sketch3d) fn assert_widget_visible(world: &BddWorld, label: &str) {
    world
        .find_widget(label)
        .unwrap_or_else(|e| panic!("expected accessible widget {label:?}: {e}"));
}

pub(in crate::steps::sketch3d) fn assert_widget_absent(world: &BddWorld, label: &str) {
    let nodes = world.query_widgets().expect("query accessible widgets");
    assert!(
        find_widget_by_name(&nodes, label).is_none(),
        "expected accessible widget {label:?} to be absent"
    );
}

pub(in crate::steps::sketch3d) fn assert_a11y_contains(world: &BddWorld, needle: &str) {
    let text = a11y_text(world);
    assert!(
        text.to_ascii_lowercase()
            .contains(&needle.to_ascii_lowercase()),
        "expected accessible UI text to contain {needle:?}, got:\n{text}"
    );
}

pub(in crate::steps::sketch3d) fn assert_a11y_absent(world: &BddWorld, needle: &str) {
    let text = a11y_text(world);
    assert!(
        !text
            .to_ascii_lowercase()
            .contains(&needle.to_ascii_lowercase()),
        "expected accessible UI text not to contain {needle:?}, got:\n{text}"
    );
}

pub(in crate::steps::sketch3d) fn click_control(world: &mut BddWorld, label: &str) {
    world
        .click_widget(label)
        .unwrap_or_else(|e| panic!("click widget {label:?}: {e}"));
}

pub(in crate::steps::sketch3d) fn viewport_offset(world: &BddWorld, dx: i16, dy: i16) -> [i16; 2] {
    let center = world
        .shell
        .os_window
        .as_ref()
        .expect("live OS window")
        .center();
    [center[0].saturating_add(dx), center[1].saturating_add(dy)]
}

pub(in crate::steps::sketch3d) fn click_viewport(world: &mut BddWorld, dx: i16, dy: i16) {
    let pos = viewport_offset(world, dx, dy);
    world.click_at(pos).expect("click viewport");
}

pub(in crate::steps::sketch3d) fn right_click_viewport(world: &mut BddWorld, dx: i16, dy: i16) {
    let pos = viewport_offset(world, dx, dy);
    world.right_click_at(pos).expect("right-click viewport");
}

pub(in crate::steps::sketch3d) fn double_click_viewport(world: &mut BddWorld, dx: i16, dy: i16) {
    let pos = viewport_offset(world, dx, dy);
    world.double_click_at(pos).expect("double-click viewport");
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
