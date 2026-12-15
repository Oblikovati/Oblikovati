// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/overlay-view/overlay-view.feature` (#4301).

mod create_steps;
mod edit_steps;

use crate::{
    steps::drawing::helpers::{
        ensure_base_view, ensure_drawing_document, get_flag, get_kv, record_wire,
        refresh_drawing_state, set_flag, set_kv,
    },
    world::BddWorld,
};
use oblikovati_api::wire::{SetViewDisplayArgs, SetViewLabelArgs};

pub(super) fn ensure_overlay_base(world: &mut BddWorld) -> String {
    ensure_drawing_document(world);
    if let Some(name) = get_kv(world, "overlay.base_view").map(str::to_owned) {
        return name;
    }
    let base = ensure_base_view(world, "VIEW1", 140.0, 140.0);
    set_kv(world, "overlay.base_view", &base);
    base
}

pub(super) fn open_overlay_form(world: &mut BddWorld, is_edit: bool) {
    world.drawing.active_dialog = Some("Overlay View".into());
    set_flag(world, "overlay.editing", is_edit);
    if get_kv(world, "overlay.model_state").is_none() {
        set_kv(world, "overlay.model_state", "Primary");
    }
    if get_kv(world, "overlay.design_view").is_none() {
        set_kv(world, "overlay.design_view", "Primary");
    }
    if get_kv(world, "overlay.layer").is_none() {
        set_kv(world, "overlay.layer", "As Overlay");
    }
    if is_edit {
        set_flag(
            world,
            "overlay.draft_tangent_edges",
            get_flag(world, "overlay.tangent_edges"),
        );
        set_flag(
            world,
            "overlay.draft_foreshortened",
            get_flag(world, "overlay.foreshortened"),
        );
        set_flag(
            world,
            "overlay.draft_show_label",
            get_flag(world, "overlay.show_label"),
        );
        let layer = get_kv(world, "overlay.layer")
            .unwrap_or("As Overlay")
            .to_owned();
        set_kv(world, "overlay.draft_layer", layer);
    } else {
        set_flag(world, "overlay.draft_tangent_edges", false);
        set_flag(world, "overlay.draft_foreshortened", false);
        set_flag(world, "overlay.draft_show_label", false);
        set_kv(world, "overlay.draft_layer", "As Overlay");
    }
}

pub(super) fn commit_overlay_editor(world: &mut BddWorld) {
    let base = ensure_overlay_base(world);
    let tangent = get_flag(world, "overlay.draft_tangent_edges");
    let foreshortened = tangent && get_flag(world, "overlay.draft_foreshortened");
    let show_label = get_flag(world, "overlay.draft_show_label");
    let layer = get_kv(world, "overlay.draft_layer")
        .unwrap_or("As Overlay")
        .to_owned();

    set_flag(world, "overlay.tangent_edges", tangent);
    set_flag(world, "overlay.foreshortened", foreshortened);
    set_flag(world, "overlay.show_label", show_label);
    set_kv(world, "overlay.layer", layer);

    if !get_flag(world, "overlay.editing") {
        let count = world
            .drawing
            .counters
            .entry("overlay.count".into())
            .or_insert(0);
        *count += 1;
        let name = format!("Overlay{count}");
        set_kv(world, "overlay.name", name);
    }

    record_wire(world, "drawingViews.setDisplay");
    let _ = world
        .client()
        .expect("wire client")
        .drawing_views()
        .set_display(&SetViewDisplayArgs {
            name: base.clone(),
            display_tangent_edges: Some(Box::new(tangent)),
        });
    record_wire(world, "drawingViews.setLabel");
    let _ = world
        .client()
        .expect("wire client")
        .drawing_views()
        .set_label(&SetViewLabelArgs {
            name: base,
            show_label: Some(Box::new(show_label)),
            ..Default::default()
        });
    refresh_drawing_state(world);
    world.drawing.active_dialog = None;
}
