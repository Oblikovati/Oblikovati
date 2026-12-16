// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/projected-view/projected-view.feature` (#4301).

mod advanced_steps;
mod steps;

use crate::{
    steps::drawing::{
        drawing_view_shared::{sheet_mm_to_screen, view_center_screen},
        helpers::{
            ensure_base_view, list_views, record_wire, refresh_drawing_state, wait_for_widget,
        },
    },
    world::BddWorld,
};
use oblikovati_api::wire::{AddProjectedViewArgs, DrawingViewInfo};

pub(super) fn active_base_view(world: &mut BddWorld) -> DrawingViewInfo {
    let views = list_views(world);
    if let Some(sel) = world.drawing.selected_view.as_deref()
        && let Some(v) = views.iter().find(|v| v.name == sel && v.type_ == "base")
    {
        return v.clone();
    }
    if let Some(v) = views.into_iter().rev().find(|v| v.type_ == "base") {
        return v;
    }
    let name = ensure_base_view(world, "VIEW:1", 120.0, 120.0);
    list_views(world)
        .into_iter()
        .find(|v| v.name == name)
        .expect("created base view")
}

pub(super) fn base_view_name(world: &mut BddWorld) -> String {
    active_base_view(world).name
}

pub(super) fn projected_views(world: &BddWorld) -> Vec<DrawingViewInfo> {
    list_views(world)
        .into_iter()
        .filter(|v| v.type_ == "projected")
        .collect()
}

pub(super) fn first_projected_view(world: &BddWorld) -> DrawingViewInfo {
    projected_views(world)
        .into_iter()
        .next()
        .expect("expected at least one projected view on active sheet")
}

pub(super) fn latest_projected_view(world: &BddWorld) -> DrawingViewInfo {
    projected_views(world)
        .into_iter()
        .last()
        .expect("expected at least one projected view on active sheet")
}

pub(super) fn sheet_point(world: &BddWorld, x_mm: f64, y_mm: f64) -> [i16; 2] {
    sheet_mm_to_screen(world, x_mm, y_mm)
}

pub(super) fn add_projected_view_dir(
    world: &mut BddWorld,
    direction: &str,
    center_xmm: f64,
    center_ymm: f64,
) -> String {
    let parent = base_view_name(world);
    let idx = list_views(world).len() + 1;
    let name = format!("VIEW:{idx}");
    record_wire(world, "drawingViews.addProjected");
    let added = world
        .client()
        .expect("wire client")
        .drawing_views()
        .add_projected(&AddProjectedViewArgs {
            name,
            base_view: parent,
            direction: direction.into(),
            center_xmm,
            center_ymm,
        })
        .expect("drawingViews.addProjected should succeed");
    refresh_drawing_state(world);
    added.view.name
}

pub(super) fn click_drawing_view_tab(world: &mut BddWorld, dx: i16) {
    let dlg = wait_for_widget(world, "Drawing View");
    let b = dlg.bounds.expect("Drawing View bounds");
    let pt = [b[0].saturating_add(dx), b[1].saturating_add(34)];
    world
        .click_at(pt)
        .unwrap_or_else(|e| panic!("click Drawing View tab at {pt:?}: {e}"));
}

pub(super) fn open_projected_editor(world: &mut BddWorld, view: &DrawingViewInfo) {
    world.drawing.selected_view = Some(view.name.clone());
    let pt = view_center_screen(world, view);
    world
        .double_click_at(pt)
        .unwrap_or_else(|e| panic!("double-click projected view {} at {pt:?}: {e}", view.name));
    let _ = wait_for_widget(world, "Drawing View");
    if world.find_widget("File").is_err() {
        click_drawing_view_tab(world, 45);
    }
    world.drawing.active_dialog = Some("Drawing View".into());
}
