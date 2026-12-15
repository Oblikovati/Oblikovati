// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/base-view/base-view.feature` (#4301).

mod edit_steps;
mod steps;

use crate::{
    steps::drawing::{
        drawing_view_shared::{sheet_mm_to_screen, view_center_screen},
        helpers::{
            click_widget_live, ensure_drawing_document, list_views, record_wire,
            refresh_drawing_state, set_model_reference, wait_for_widget,
        },
    },
    world::BddWorld,
};
use oblikovati_api::wire::{
    AddBaseViewArgs, AddProjectedViewArgs, DrawingViewInfo, SetViewLabelArgs,
};

pub(super) fn find_base_view(world: &BddWorld) -> DrawingViewInfo {
    list_views(world)
        .into_iter()
        .find(|v| v.type_ == "base")
        .expect("expected placed base view on active sheet")
}

pub(super) fn find_projected_views(world: &BddWorld) -> Vec<DrawingViewInfo> {
    list_views(world)
        .into_iter()
        .filter(|v| v.type_ == "projected")
        .collect()
}

pub(super) fn sheet_point(world: &BddWorld, x_mm: f64, y_mm: f64) -> [i16; 2] {
    sheet_mm_to_screen(world, x_mm, y_mm)
}

pub(super) fn add_base_view_wire(
    world: &mut BddWorld,
    name: &str,
    orientation: &str,
    style: &str,
    scale: f64,
    center_xmm: f64,
    center_ymm: f64,
) -> String {
    ensure_drawing_document(world);
    if world.drawing.model_reference.is_none() {
        set_model_reference(world, "fixtures/cad/cylinder-boss.opd");
    }
    record_wire(world, "drawingViews.addBase");
    let added = world
        .client()
        .expect("wire client")
        .drawing_views()
        .add_base(&AddBaseViewArgs {
            name: name.into(),
            orientation: orientation.into(),
            style: style.into(),
            scale,
            center_xmm,
            center_ymm,
        })
        .expect("drawingViews.addBase should succeed");
    refresh_drawing_state(world);
    world.drawing.selected_view = Some(added.view.name.clone());
    added.view.name
}

pub(super) fn add_projected_below_wire(world: &mut BddWorld, base_name: &str) -> String {
    record_wire(world, "drawingViews.addProjected");
    let added = world
        .client()
        .expect("wire client")
        .drawing_views()
        .add_projected(&AddProjectedViewArgs {
            name: "VIEW:2".into(),
            base_view: base_name.into(),
            direction: "bottom".into(),
            center_xmm: 120.0,
            center_ymm: 55.0,
        })
        .expect("drawingViews.addProjected should succeed");
    refresh_drawing_state(world);
    added.view.name
}

pub(super) fn set_view_label_visible_wire(world: &mut BddWorld, name: &str, show: bool) {
    record_wire(world, "drawingViews.setLabel");
    world
        .client()
        .expect("wire client")
        .drawing_views()
        .set_label(&SetViewLabelArgs {
            name: name.into(),
            show_label: Some(Box::new(show)),
            show_name: Some(Box::new(show)),
            show_scale: Some(Box::new(show)),
            ..Default::default()
        })
        .expect("drawingViews.setLabel should succeed");
    refresh_drawing_state(world);
}

pub(super) fn dismiss_stale_base_modals(world: &mut BddWorld) {
    for title in [
        "Format Text",
        "Dependent Views",
        "Save Source Document",
        "Drawing View",
    ] {
        if world.find_widget(title).is_ok() {
            click_last_widget(world, "Cancel");
        }
    }
    world.drawing.active_dialog = None;
}

pub(in crate::steps::drawing) fn click_last_widget(world: &mut BddWorld, query: &str) {
    let _ = wait_for_widget(world, query);
    let nodes = world.query_widgets().expect("query widgets");
    let target = nodes
        .into_iter()
        .rev()
        .find(|n| n.name == query && n.enabled)
        .unwrap_or_else(|| panic!("expected enabled widget {query:?}"));
    let center = target
        .center()
        .unwrap_or_else(|| panic!("widget {query:?} missing bounds"));
    world
        .click_at(center)
        .unwrap_or_else(|e| panic!("click {query:?} at {center:?}: {e}"));
}

pub(super) fn click_drawing_view_tab(world: &mut BddWorld, dx: i16) {
    let dlg = wait_for_widget(world, "Drawing View");
    let b = dlg.bounds.expect("Drawing View bounds");
    let pt = [b[0].saturating_add(dx), b[1].saturating_add(34)];
    world
        .click_at(pt)
        .unwrap_or_else(|e| panic!("click Drawing View tab at {pt:?}: {e}"));
}

pub(super) fn open_base_view_dialog_with_source(world: &mut BddWorld) {
    dismiss_stale_base_modals(world);
    ensure_drawing_document(world);
    if world.drawing.model_reference.is_none() {
        set_model_reference(world, "fixtures/cad/cylinder-boss.opd");
    }
    let _ = click_widget_live(world, "Base View");
    let _ = wait_for_widget(world, "Drawing View");
    if world.find_widget("File").is_err() {
        click_drawing_view_tab(world, 45);
    }
    world.drawing.active_dialog = Some("Drawing View".into());
}

pub(super) fn open_base_view_for_edit(world: &mut BddWorld) {
    let base = find_base_view(world);
    world.drawing.selected_view = Some(base.name.clone());
    let pt = view_center_screen(world, &base);
    world
        .double_click_at(pt)
        .unwrap_or_else(|e| panic!("double-click base view {} at {pt:?}: {e}", base.name));
    let _ = wait_for_widget(world, "Drawing View");
    if world.find_widget("File").is_err() {
        click_drawing_view_tab(world, 45);
    }
    world.drawing.active_dialog = Some("Drawing View".into());
}
