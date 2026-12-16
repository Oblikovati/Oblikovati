// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/overlay-view/overlay-view.feature` (#4301).

mod create_steps;
mod edit_steps;

use crate::{
    steps::drawing::{
        break_out::sheet_mm_to_screen_live,
        helpers::{
            click_widget_live, double_click_widget_live, ensure_base_view, ensure_drawing_document,
            expand_sheet_browser, list_views, open_ribbon_tab, record_wire, refresh_drawing_state,
            wait_for_widget,
        },
    },
    world::BddWorld,
};
use oblikovati_api::wire::{DrawingViewInfo, SetViewDisplayArgs, SetViewLabelArgs};

pub(super) const OVERLAY_ENTRY_NAME: &str = "VIEW:2";

pub(super) fn ensure_overlay_base(world: &mut BddWorld) -> String {
    ensure_drawing_document(world);
    if let Some(base) = list_views(world).into_iter().find(|v| v.type_ == "base") {
        return base.name;
    }
    ensure_base_view(world, "VIEW:1", 140.0, 140.0)
}

pub(super) fn base_view_info(world: &BddWorld) -> DrawingViewInfo {
    list_views(world)
        .into_iter()
        .find(|v| v.type_ == "base")
        .expect("expected a base view on the active sheet")
}

pub(super) fn click_overlay_base_on_sheet(world: &mut BddWorld) {
    let base = base_view_info(world);
    let pt = sheet_mm_to_screen_live(world, [base.center_xmm, base.center_ymm]);
    world
        .click_at(pt)
        .expect("click base view on sheet for Overlay");
}

pub(super) fn open_overlay_form(world: &mut BddWorld, is_edit: bool) {
    if is_edit {
        expand_sheet_browser(world);
        let _ = double_click_widget_live(world, OVERLAY_ENTRY_NAME);
    } else {
        let _ = ensure_overlay_base(world);
        open_ribbon_tab(world, "Place Views");
        let _ = click_widget_live(world, "Overlay");
        click_overlay_base_on_sheet(world);
    }
    let _ = wait_for_widget(world, "Overlay View");
    world.drawing.active_dialog = Some("Overlay View".into());
}

pub(super) fn set_overlay_display_wire(world: &mut BddWorld, tangent: bool) {
    let base = ensure_overlay_base(world);
    record_wire(world, "drawingViews.setDisplay");
    world
        .client()
        .expect("wire client")
        .drawing_views()
        .set_display(&SetViewDisplayArgs {
            name: base,
            display_tangent_edges: Some(Box::new(tangent)),
        })
        .expect("drawingViews.setDisplay should succeed");
    refresh_drawing_state(world);
}

pub(super) fn set_overlay_label_wire(world: &mut BddWorld, show_label: bool) {
    let base = ensure_overlay_base(world);
    record_wire(world, "drawingViews.setLabel");
    world
        .client()
        .expect("wire client")
        .drawing_views()
        .set_label(&SetViewLabelArgs {
            name: base,
            show_label: Some(Box::new(show_label)),
            ..Default::default()
        })
        .expect("drawingViews.setLabel should succeed");
    refresh_drawing_state(world);
}

pub(super) fn confirm_overlay_editor(world: &mut BddWorld) {
    let _ = click_widget_live(world, "OK");
    refresh_drawing_state(world);
    world.drawing.active_dialog = None;
}
