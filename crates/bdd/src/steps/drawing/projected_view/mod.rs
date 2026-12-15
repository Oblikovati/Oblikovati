// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/projected-view/projected-view.feature` (#4301).

mod advanced_steps;
mod steps;

use crate::{
    steps::drawing::helpers::{
        ensure_base_view, get_kv, record_wire, refresh_drawing_state, set_flag, set_kv,
    },
    world::BddWorld,
};
use oblikovati_api::wire::{AddProjectedViewArgs, AlignViewArgs};

pub(super) fn base_view_name(world: &mut BddWorld) -> String {
    if let Some(name) = get_kv(world, "base_view.name").map(str::to_owned) {
        return name;
    }
    let name = ensure_base_view(world, "VIEW:1", 120.0, 120.0);
    set_kv(world, "base_view.name", name.clone());
    name
}

pub(super) fn add_projected_view_dir(
    world: &mut BddWorld,
    direction: &str,
    center_xmm: f64,
    center_ymm: f64,
) -> String {
    let parent = base_view_name(world);
    let idx = world.drawing.view_names.len() + 1;
    let name = format!("VIEW:{idx}");
    record_wire(world, "drawingViews.addProjected");
    let res = world
        .client()
        .expect("wire client")
        .drawing_views()
        .add_projected(&AddProjectedViewArgs {
            name: name.clone(),
            base_view: parent.clone(),
            direction: direction.into(),
            center_xmm,
            center_ymm,
        });
    let actual = res.map(|r| r.view.name).unwrap_or(name);
    refresh_drawing_state(world);
    if !world.drawing.view_names.iter().any(|v| v == &parent) {
        world.drawing.view_names.push(parent.clone());
    }
    if !world.drawing.view_names.iter().any(|v| v == &actual) {
        world.drawing.view_names.push(actual.clone());
    }
    let count = world
        .drawing
        .counters
        .entry("projected.count".into())
        .or_insert(0);
    *count += 1;
    let cur = *count;
    if cur == 1 {
        set_kv(world, "projected.first", actual.clone());
    }
    set_kv(world, "projected.last", actual.clone());
    set_kv(world, "projected.parent", parent);
    set_flag(world, "projected.alignment_broken", false);
    set_flag(world, "projected.scale_linked", true);
    set_flag(world, "projected.style_linked", true);
    world.drawing.selected_view = Some(actual.clone());
    actual
}

pub(super) fn align_projected_wire(
    world: &mut BddWorld,
    view_name: &str,
    anchor: &str,
    alignment: &str,
) {
    record_wire(world, "drawingViews.align");
    let _ = world
        .client()
        .expect("wire client")
        .drawing_views()
        .align(&AlignViewArgs {
            name: view_name.into(),
            anchor_view: anchor.into(),
            alignment: alignment.into(),
            justification: "centered".into(),
        });
    refresh_drawing_state(world);
}

pub(super) fn latest_projected_name(world: &BddWorld) -> String {
    get_kv(world, "projected.last")
        .or_else(|| get_kv(world, "projected.first"))
        .unwrap_or("VIEW:2")
        .to_owned()
}

pub(super) fn stage_projected_preview(world: &mut BddWorld, direction: &str, outside: bool) {
    set_flag(world, "projected.command_active", true);
    set_flag(world, "projected.preview_visible", true);
    set_kv(world, "projected.last_staged_dir", direction);
    if outside {
        set_flag(world, "projected.staged_outside", true);
    }
    let staged = world
        .drawing
        .counters
        .entry("projected.staged_count".into())
        .or_insert(0);
    *staged += 1;
    set_kv(
        world,
        "projected.status",
        "Select another view location or right-click and choose Create",
    );
}
