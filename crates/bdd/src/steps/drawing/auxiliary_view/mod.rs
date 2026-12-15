// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/auxiliary-view/auxiliary-view.feature` (#4301).

mod scale_steps;
mod steps;

use crate::{
    steps::drawing::helpers::{
        double_click_widget_live, ensure_drawing_document, list_views, record_wire,
        refresh_drawing_state, set_model_reference, wait_for_widget,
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

pub(super) fn sheet_point(world: &BddWorld, dx: i16, dy: i16) -> [i16; 2] {
    let [cx, cy] = world
        .shell
        .os_window
        .as_ref()
        .map_or([640, 420], |win| win.center());
    [cx.saturating_add(dx), cy.saturating_add(dy)]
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
    let parent = latest_base_view(world).name;
    let idx = list_views(world).len() + 1;
    let name = format!("AUX:{idx}");
    let center_xmm = if right_side { 220.0 } else { 40.0 };
    record_wire(world, "drawingViews.addAuxiliary");
    let added = world
        .client()
        .expect("wire client")
        .drawing_views()
        .add_auxiliary(&AddAuxiliaryViewArgs {
            name,
            parent_view: parent,
            fold_angle_deg: 30.0,
            center_xmm,
            center_ymm: 120.0,
        })
        .expect("drawingViews.addAuxiliary should succeed");
    refresh_drawing_state(world);
    world.drawing.selected_view = Some(added.view.name.clone());
    world.drawing.active_dialog = None;
    added.view.name
}

pub(super) fn open_view_editor(world: &mut BddWorld, view_name: &str) {
    world.drawing.selected_view = Some(view_name.to_owned());
    let _ = double_click_widget_live(world, view_name);
    let _ = wait_for_widget(world, "Drawing View");
    world.drawing.active_dialog = Some("Drawing View".into());
}
