// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/break-view/break-view.feature` (#4301).

mod create_steps;
mod manage_steps;

use crate::{
    steps::drawing::helpers::{
        add_projected_view_wire, click_widget_live, ensure_base_view, ensure_drawing_document,
        list_views, record_wire, refresh_drawing_state, set_model_reference, wait_for_widget,
    },
    world::BddWorld,
};
use oblikovati_api::wire::{AddBaseViewArgs, AddBreakViewArgs, DrawingViewInfo};

pub(super) fn parse_scale(text: &str) -> f64 {
    if let Some((num, den)) = text.split_once(':') {
        let n: f64 = num.trim().parse().unwrap_or(1.0);
        let d: f64 = den.trim().parse().unwrap_or(1.0);
        if d > 0.0 {
            return n / d;
        }
    }
    text.trim().parse().unwrap_or(1.0)
}

pub(super) fn place_base_at_scale(world: &mut BddWorld, relative: &str, scale_text: &str) {
    ensure_drawing_document(world);
    set_model_reference(world, relative);
    let scale = parse_scale(scale_text);
    record_wire(world, "drawingViews.addBase");
    let added = world
        .client()
        .expect("wire client")
        .drawing_views()
        .add_base(&AddBaseViewArgs {
            name: "VIEW1".into(),
            orientation: "front".into(),
            scale,
            center_xmm: 160.0,
            center_ymm: 100.0,
            ..Default::default()
        })
        .expect("drawingViews.addBase should succeed");
    refresh_drawing_state(world);
    world.drawing.selected_view = Some(added.view.name);
}

pub(super) fn ensure_break_base(world: &mut BddWorld) -> String {
    ensure_drawing_document(world);
    if let Some(base) = list_views(world).into_iter().find(|v| v.type_ == "base") {
        return base.name;
    }
    ensure_base_view(world, "VIEW1", 160.0, 100.0)
}

pub(super) fn ensure_break_projected(world: &mut BddWorld) -> String {
    if let Some(proj) = list_views(world)
        .into_iter()
        .find(|v| v.projected && v.name != "AUX1")
    {
        return proj.name;
    }
    let base = ensure_break_base(world);
    add_projected_view_wire(world, &base, "VIEW2", 160.0, 210.0)
}

pub(super) fn ensure_break_auxiliary(world: &mut BddWorld) -> String {
    if let Some(aux) = list_views(world)
        .into_iter()
        .find(|v| v.type_ == "auxiliary" || v.name == "AUX1")
    {
        return aux.name;
    }
    let base = ensure_break_base(world);
    add_projected_view_wire(world, &base, "AUX1", 260.0, 190.0)
}

pub(super) fn break_views(world: &BddWorld) -> Vec<DrawingViewInfo> {
    list_views(world)
        .into_iter()
        .filter(|v| v.type_ == "break")
        .collect()
}

pub(super) fn open_break_form(world: &mut BddWorld, target_view: &str) {
    let _ = click_widget_live(world, "Break");
    let _ = click_widget_live(world, target_view);
    let _ = wait_for_widget(world, "Break");
    world.drawing.selected_view = Some(target_view.into());
    world.drawing.active_dialog = Some("Break".into());
}

pub(super) fn commit_break_wire(
    world: &mut BddWorld,
    parent_view: &str,
    orientation: &str,
    name: &str,
) {
    record_wire(world, "drawingViews.addBreak");
    world
        .client()
        .expect("wire client")
        .drawing_views()
        .add_break(&AddBreakViewArgs {
            name: name.into(),
            parent_view: parent_view.into(),
            orientation: orientation.into(),
            gap_start_mm: -10.0,
            gap_end_mm: 10.0,
            center_xmm: 160.0,
            center_ymm: 210.0,
        })
        .expect("drawingViews.addBreak should succeed");
    refresh_drawing_state(world);
}
