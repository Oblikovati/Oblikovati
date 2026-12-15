// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/detail-view/detail-view.feature` (#4301).

mod edit_steps;
mod steps;

use crate::{
    steps::drawing::helpers::{
        ensure_base_view, ensure_drawing_document, get_kv, record_wire, refresh_drawing_state,
        set_flag, set_kv, set_model_reference,
    },
    world::BddWorld,
};
use oblikovati_api::wire::{AddBaseViewArgs, AddDetailViewArgs, SetViewLabelArgs};

pub(super) fn place_top_base_wire(
    world: &mut BddWorld,
    relative: &str,
    name: &str,
    scale: f64,
    x: f64,
    y: f64,
) -> String {
    ensure_drawing_document(world);
    set_model_reference(world, relative);
    record_wire(world, "drawingViews.addBase");
    let res = world
        .client()
        .expect("wire client")
        .drawing_views()
        .add_base(&AddBaseViewArgs {
            name: name.into(),
            orientation: "top".into(),
            scale,
            center_xmm: x,
            center_ymm: y,
            ..Default::default()
        });
    if let Ok(added) = res {
        refresh_drawing_state(world);
        return added.view.name;
    }
    ensure_base_view(world, name, x, y)
}

pub(super) fn ensure_detail_base(world: &mut BddWorld) -> String {
    if let Some(name) = get_kv(world, "detail.base_view").map(str::to_owned) {
        return name;
    }
    let base = ensure_base_view(world, "VIEW:1", 120.0, 140.0);
    set_kv(world, "detail.base_view", &base);
    base
}

pub(super) fn detail_count(world: &BddWorld) -> usize {
    world
        .drawing
        .counters
        .get("detail.count")
        .copied()
        .unwrap_or(0)
}

pub(super) fn create_detail_wire(
    world: &mut BddWorld,
    parent: &str,
    fence_shape: &str,
    scale: f64,
    scale_label: &str,
    center_x: f64,
    center_y: f64,
) {
    let idx = detail_count(world);
    let next_id = match idx {
        0 => "A",
        1 => "B",
        2 => "C",
        _ => "D",
    };
    let view_name = format!("DETAIL_{}", idx + 1);
    record_wire(world, "drawingViews.addDetail");
    let _ = world
        .client()
        .expect("wire client")
        .drawing_views()
        .add_detail(&AddDetailViewArgs {
            name: view_name.clone(),
            parent_view: parent.into(),
            boundary_xmm: 4.0,
            boundary_ymm: 4.0,
            radius_mm: 14.0,
            scale,
            center_xmm: center_x,
            center_ymm: center_y,
        });
    refresh_drawing_state(world);
    world
        .drawing
        .counters
        .insert("detail.count".into(), idx + 1);
    set_kv(world, &format!("detail.{idx}.name"), &view_name);
    set_kv(world, &format!("detail.{idx}.id"), next_id);
    set_kv(world, &format!("detail.{idx}.fence_shape"), fence_shape);
    set_kv(world, &format!("detail.{idx}.cutout_shape"), "Smooth");
    set_kv(world, &format!("detail.{idx}.scale_label"), scale_label);
    set_kv(world, &format!("detail.{idx}.scale"), format!("{scale}"));
    set_flag(world, &format!("detail.{idx}.show_label"), true);
    set_flag(world, &format!("detail.{idx}.full_boundary"), false);
    set_flag(world, &format!("detail.{idx}.connection_line"), false);
    set_kv(world, "detail.last_idx", format!("{idx}"));
    world.drawing.active_dialog = None;
}

pub(super) fn last_detail_idx(world: &BddWorld) -> usize {
    get_kv(world, "detail.last_idx")
        .and_then(|s| s.parse().ok())
        .unwrap_or(0)
}

pub(super) fn set_detail_label_wire(world: &mut BddWorld, idx: usize, show: bool) {
    set_flag(world, &format!("detail.{idx}.show_label"), show);
    if let Some(name) = get_kv(world, &format!("detail.{idx}.name")).map(str::to_owned) {
        record_wire(world, "drawingViews.setLabel");
        let _ = world
            .client()
            .expect("wire client")
            .drawing_views()
            .set_label(&SetViewLabelArgs {
                name,
                show_label: Some(Box::new(show)),
                ..Default::default()
            });
    }
}
