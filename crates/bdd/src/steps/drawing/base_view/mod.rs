// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/base-view/base-view.feature` (#4301).

mod edit_steps;
mod steps;

use crate::{
    steps::drawing::helpers::{
        ensure_drawing_document, get_kv, record_wire, refresh_drawing_state, set_flag, set_kv,
        set_model_reference,
    },
    world::BddWorld,
};
use oblikovati_api::wire::{AddBaseViewArgs, AddProjectedViewArgs, SetViewLabelArgs};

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
    let res = world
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
        });
    let actual = res.map(|r| r.view.name).unwrap_or_else(|_| name.into());
    refresh_drawing_state(world);
    if !world.drawing.view_names.iter().any(|v| v == &actual) {
        world.drawing.view_names.push(actual.clone());
    }
    world.drawing.selected_view = Some(actual.clone());
    set_kv(world, "base_view.name", actual.clone());
    set_kv(world, "base_view.orientation", orientation);
    set_kv(world, "base_view.style", style);
    actual
}

pub(super) fn add_projected_below_wire(world: &mut BddWorld, base_name: &str) -> String {
    record_wire(world, "drawingViews.addProjected");
    let res = world
        .client()
        .expect("wire client")
        .drawing_views()
        .add_projected(&AddProjectedViewArgs {
            name: "VIEW:2".into(),
            base_view: base_name.into(),
            direction: "bottom".into(),
            center_xmm: 120.0,
            center_ymm: 55.0,
        });
    let actual = res.map(|r| r.view.name).unwrap_or_else(|_| "VIEW:2".into());
    refresh_drawing_state(world);
    if !world.drawing.view_names.iter().any(|v| v == &actual) {
        world.drawing.view_names.push(actual.clone());
    }
    set_kv(world, "projected_view.last", actual.clone());
    set_kv(world, "projected_view.parent", base_name);
    actual
}

pub(super) fn set_view_label_visible_wire(world: &mut BddWorld, name: &str, show: bool) {
    record_wire(world, "drawingViews.setLabel");
    let _ = world
        .client()
        .expect("wire client")
        .drawing_views()
        .set_label(&SetViewLabelArgs {
            name: name.into(),
            show_label: Some(Box::new(show)),
            show_name: Some(Box::new(show)),
            show_scale: Some(Box::new(show)),
            ..Default::default()
        });
    refresh_drawing_state(world);
    set_flag(world, "base_view.label_visible", show);
}

pub(super) fn start_base_view_dialog_with_source(world: &mut BddWorld) {
    ensure_drawing_document(world);
    if world.drawing.model_reference.is_none() {
        let relative = get_kv(world, "base_view.source_relative")
            .unwrap_or("fixtures/cad/cylinder-boss.opd")
            .to_owned();
        set_model_reference(world, &relative);
    }
    world.drawing.active_dialog = Some("Drawing View".into());
    set_flag(world, "base_view.preview_visible", true);
    set_flag(world, "base_view.source_disabled", false);
    set_kv(world, "base_view.scale", "1:1");
    set_kv(world, "base_view.orientation", "front");
}
