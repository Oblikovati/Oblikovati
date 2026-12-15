// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/detail-view/detail-view.feature` (#4301).

mod edit_steps;
mod steps;

use crate::{
    steps::drawing::helpers::{
        ensure_base_view, ensure_drawing_document, list_views, record_wire, refresh_drawing_state,
        set_model_reference,
    },
    world::BddWorld,
};
use oblikovati_api::wire::{AddBaseViewArgs, AddDetailViewArgs, DrawingViewInfo, SetViewLabelArgs};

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
    let added = world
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
        })
        .expect("drawingViews.addBase should succeed");
    refresh_drawing_state(world);
    added.view.name
}

pub(super) fn ensure_detail_base(world: &mut BddWorld) -> String {
    ensure_drawing_document(world);
    if let Some(base) = list_views(world).into_iter().find(|v| v.type_ == "base") {
        return base.name;
    }
    ensure_base_view(world, "VIEW:1", 120.0, 140.0)
}

pub(super) fn detail_views(world: &BddWorld) -> Vec<DrawingViewInfo> {
    list_views(world)
        .into_iter()
        .filter(|v| v.type_ == "detail")
        .collect()
}

pub(super) fn last_detail_view(world: &BddWorld) -> DrawingViewInfo {
    detail_views(world)
        .into_iter()
        .last()
        .expect("expected at least one placed detail view")
}

pub(super) fn create_detail_wire(
    world: &mut BddWorld,
    parent: &str,
    scale: f64,
    center_x: f64,
    center_y: f64,
) -> DrawingViewInfo {
    let idx = detail_views(world).len() + 1;
    let view_name = format!("DETAIL_{idx}");
    record_wire(world, "drawingViews.addDetail");
    let res = world
        .client()
        .expect("wire client")
        .drawing_views()
        .add_detail(&AddDetailViewArgs {
            name: view_name,
            parent_view: parent.into(),
            boundary_xmm: 4.0,
            boundary_ymm: 4.0,
            radius_mm: 14.0,
            scale,
            center_xmm: center_x,
            center_ymm: center_y,
        })
        .expect("drawingViews.addDetail should succeed");
    refresh_drawing_state(world);
    world.drawing.active_dialog = None;
    res.view
}

pub(super) fn set_detail_label_wire(world: &mut BddWorld, name: &str, show: bool) {
    record_wire(world, "drawingViews.setLabel");
    world
        .client()
        .expect("wire client")
        .drawing_views()
        .set_label(&SetViewLabelArgs {
            name: name.into(),
            show_label: Some(Box::new(show)),
            ..Default::default()
        })
        .expect("drawingViews.setLabel should succeed");
    refresh_drawing_state(world);
}
