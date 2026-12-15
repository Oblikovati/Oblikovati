// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/projected-view/projected-view.feature` (#4301).

mod advanced_steps;
mod steps;

use crate::{
    steps::drawing::helpers::{
        double_click_widget_live, ensure_base_view, list_views, record_wire, refresh_drawing_state,
        wait_for_widget,
    },
    world::BddWorld,
};
use oblikovati_api::wire::{AddProjectedViewArgs, DrawingViewInfo};

pub(super) fn base_view_name(world: &mut BddWorld) -> String {
    if let Some(base) = list_views(world).into_iter().find(|v| v.type_ == "base") {
        return base.name;
    }
    ensure_base_view(world, "VIEW:1", 120.0, 120.0)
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

pub(super) fn sheet_point(world: &BddWorld, dx: i16, dy: i16) -> [i16; 2] {
    let [cx, cy] = world
        .shell
        .os_window
        .as_ref()
        .map_or([640, 420], |win| win.center());
    [cx.saturating_add(dx), cy.saturating_add(dy)]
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
    world.drawing.selected_view = Some(added.view.name.clone());
    added.view.name
}

pub(super) fn open_projected_editor(world: &mut BddWorld, view_name: &str) {
    world.drawing.selected_view = Some(view_name.to_owned());
    let _ = double_click_widget_live(world, view_name);
    let _ = wait_for_widget(world, "Drawing View");
    world.drawing.active_dialog = Some("Drawing View".into());
}
