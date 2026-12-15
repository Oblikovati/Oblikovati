// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/break-view/break-view.feature` (#4301).

mod create_steps;
mod manage_steps;

use crate::{
    steps::drawing::helpers::{
        add_projected_view_wire, ensure_base_view, ensure_drawing_document, get_kv, record_wire,
        refresh_drawing_state, set_flag, set_kv, set_model_reference,
    },
    world::BddWorld,
};
use oblikovati_api::wire::{AddBaseViewArgs, AddBreakViewArgs};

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
    let res = world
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
        });
    if let Ok(added) = res {
        refresh_drawing_state(world);
        world.drawing.selected_view = Some(added.view.name.clone());
        set_kv(world, "break.base_view", added.view.name);
        return;
    }
    ensure_base_view(world, "VIEW1", 160.0, 100.0);
    set_kv(world, "break.base_view", "VIEW1");
}

pub(super) fn ensure_break_base(world: &mut BddWorld) -> String {
    if let Some(name) = get_kv(world, "break.base_view").map(str::to_owned) {
        return name;
    }
    let base = ensure_base_view(world, "VIEW1", 160.0, 100.0);
    set_kv(world, "break.base_view", &base);
    base
}

pub(super) fn ensure_break_projected(world: &mut BddWorld) -> String {
    if let Some(name) = get_kv(world, "break.projected_view").map(str::to_owned) {
        return name;
    }
    let base = ensure_break_base(world);
    let proj = add_projected_view_wire(world, &base, "VIEW2", 160.0, 210.0);
    set_kv(world, "break.projected_view", &proj);
    proj
}

pub(super) fn ensure_break_auxiliary(world: &mut BddWorld) -> String {
    if let Some(name) = get_kv(world, "break.auxiliary_view").map(str::to_owned) {
        return name;
    }
    let base = ensure_break_base(world);
    let aux = add_projected_view_wire(world, &base, "AUX1", 260.0, 190.0);
    set_kv(world, "break.auxiliary_view", &aux);
    aux
}

pub(super) fn open_break_form(world: &mut BddWorld, target_view: &str) {
    world.drawing.selected_view = Some(target_view.into());
    world.drawing.active_dialog = Some("Break".into());
    set_kv(world, "break.target_view", target_view);
    set_kv(
        world,
        "break.prompt",
        "Select start point of material to be removed",
    );
    set_kv(world, "break.style", "Structural");
    set_kv(world, "break.orientation", "Horizontal");
    set_flag(world, "break.propagate", false);
    set_flag(world, "break.ok_enabled", false);
    set_flag(world, "break.symbols_enabled", true);
    set_flag(world, "break.first_point_picked", false);
    set_flag(world, "break.guide_visible", false);
}

pub(super) fn commit_break_wire(
    world: &mut BddWorld,
    parent_view: &str,
    orientation: &str,
    name: &str,
) {
    record_wire(world, "drawingViews.addBreak");
    let _ = world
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
        });
    refresh_drawing_state(world);
}
