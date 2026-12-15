// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/auxiliary-view/auxiliary-view.feature` (#4301).

mod scale_steps;
mod steps;

use crate::{
    steps::drawing::helpers::{
        ensure_drawing_document, get_kv, record_wire, refresh_drawing_state, set_flag, set_kv,
        set_model_reference,
    },
    world::BddWorld,
};
use oblikovati_api::wire::{AddAuxiliaryViewArgs, AddBaseViewArgs};

pub(super) fn place_base_from_fixture_wire(
    world: &mut BddWorld,
    relative: &str,
    scale_label: &str,
    scale: f64,
    center_xmm: f64,
    center_ymm: f64,
) -> String {
    ensure_drawing_document(world);
    set_model_reference(world, relative);
    let idx = world.drawing.view_names.len() + 1;
    let name = format!("VIEW:{idx}");
    record_wire(world, "drawingViews.addBase");
    let res = world
        .client()
        .expect("wire client")
        .drawing_views()
        .add_base(&AddBaseViewArgs {
            name: name.clone(),
            orientation: "front".into(),
            style: "hidden_line".into(),
            scale,
            center_xmm,
            center_ymm,
        });
    let actual = res.map(|r| r.view.name).unwrap_or(name);
    refresh_drawing_state(world);
    if !world.drawing.view_names.iter().any(|v| v == &actual) {
        world.drawing.view_names.push(actual.clone());
    }
    set_kv(world, "aux.parent", actual.clone());
    set_kv(world, "aux.parent_scale", scale_label);
    world.drawing.selected_view = Some(actual.clone());
    actual
}

pub(super) fn place_auxiliary_wire(world: &mut BddWorld, right_side: bool) -> String {
    let parent = get_kv(world, "aux.parent").unwrap_or("VIEW:1").to_owned();
    let idx = world.drawing.view_names.len() + 1;
    let name = format!("AUX:{idx}");
    let center_xmm = if right_side { 220.0 } else { 40.0 };
    record_wire(world, "drawingViews.addAuxiliary");
    let res = world
        .client()
        .expect("wire client")
        .drawing_views()
        .add_auxiliary(&AddAuxiliaryViewArgs {
            name: name.clone(),
            parent_view: parent.clone(),
            fold_angle_deg: 30.0,
            center_xmm,
            center_ymm: 120.0,
        });
    let actual = res.map(|r| r.view.name).unwrap_or(name);
    refresh_drawing_state(world);
    if !world.drawing.view_names.iter().any(|v| v == &actual) {
        world.drawing.view_names.push(actual.clone());
    }
    let count = world
        .drawing
        .counters
        .entry("aux.count".into())
        .or_insert(0);
    *count += 1;
    set_kv(world, "aux.latest", actual.clone());
    set_kv(world, "aux.parent", parent);
    set_kv(world, "aux.side", if right_side { "right" } else { "left" });
    let parent_scale = get_kv(world, "aux.parent_scale")
        .unwrap_or("1:1")
        .to_owned();
    set_kv(world, "aux.scale", parent_scale);
    set_flag(world, "aux.scale_linked", true);
    set_flag(world, "aux.style_linked", true);
    set_flag(world, "aux.preview_visible", false);
    world.drawing.active_dialog = None;
    actual
}
