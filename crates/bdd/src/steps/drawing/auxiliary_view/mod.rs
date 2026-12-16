// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/auxiliary-view/auxiliary-view.feature` (#4301).

mod scale_steps;
mod steps;

use crate::{
    steps::drawing::{
        drawing_view_shared::{sheet_mm_to_screen, view_center_screen},
        helpers::{
            ensure_drawing_document, list_views, record_wire, refresh_drawing_state,
            set_model_reference, wait_for_widget,
        },
    },
    world::BddWorld,
};
use oblikovati_api::wire::{AddAuxiliaryViewArgs, AddBaseViewArgs, DrawingViewInfo};

pub(super) fn latest_base_view(world: &BddWorld) -> DrawingViewInfo {
    list_views(world)
        .into_iter()
        .rev()
        .find(|v| v.type_ == "base")
        .expect("expected placed base view on active sheet")
}

pub(super) fn auxiliary_views(world: &BddWorld) -> Vec<DrawingViewInfo> {
    list_views(world)
        .into_iter()
        .filter(|v| v.type_ == "auxiliary")
        .collect()
}

pub(super) fn latest_auxiliary_view(world: &BddWorld) -> DrawingViewInfo {
    auxiliary_views(world)
        .into_iter()
        .last()
        .expect("expected at least one placed auxiliary view")
}

pub(super) fn sheet_point(world: &BddWorld, x_mm: f64, y_mm: f64) -> [i16; 2] {
    sheet_mm_to_screen(world, x_mm, y_mm)
}

pub(super) fn place_base_from_fixture_wire(
    world: &mut BddWorld,
    relative: &str,
    scale: f64,
    center_xmm: f64,
    center_ymm: f64,
) -> String {
    ensure_drawing_document(world);
    set_model_reference(world, relative);
    let idx = list_views(world).len() + 1;
    let name = format!("VIEW:{idx}");
    record_wire(world, "drawingViews.addBase");
    let added = world
        .client()
        .expect("wire client")
        .drawing_views()
        .add_base(&AddBaseViewArgs {
            name,
            orientation: "front".into(),
            style: "hiddenLine".into(),
            scale,
            center_xmm,
            center_ymm,
        })
        .expect("drawingViews.addBase should succeed");
    refresh_drawing_state(world);
    world.drawing.selected_view = Some(added.view.name.clone());
    added.view.name
}

pub(super) fn place_auxiliary_wire(world: &mut BddWorld, right_side: bool) -> String {
    let parent = latest_base_view(world);
    let idx = list_views(world).len() + 1;
    let name = format!("AUX:{idx}");
    let center_xmm = if right_side {
        (parent.center_xmm + 120.0).min(360.0)
    } else {
        45.0
    };
    record_wire(world, "drawingViews.addAuxiliary");
    let added = world
        .client()
        .expect("wire client")
        .drawing_views()
        .add_auxiliary(&AddAuxiliaryViewArgs {
            name,
            parent_view: parent.name,
            fold_angle_deg: 30.0,
            center_xmm,
            center_ymm: parent.center_ymm,
        })
        .expect("drawingViews.addAuxiliary should succeed");
    refresh_drawing_state(world);
    world.drawing.selected_view = Some(added.view.name.clone());
    world.drawing.active_dialog = None;
    added.view.name
}

pub(super) fn open_view_editor(world: &mut BddWorld, view: &DrawingViewInfo) {
    world.drawing.selected_view = Some(view.name.clone());
    let pt = view_center_screen(world, view);
    world
        .double_click_at(pt)
        .unwrap_or_else(|e| panic!("double-click view {} at {pt:?}: {e}", view.name));
    let _ = wait_for_widget(world, "Drawing View");
    world.drawing.active_dialog = Some("Drawing View".into());
}
