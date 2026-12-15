// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/section-view/section-view.feature` (#4301).

mod edit_steps;
mod steps;

use crate::{
    steps::drawing::helpers::{
        ensure_base_view, ensure_drawing_document, get_flag, get_kv, record_wire,
        refresh_drawing_state, set_flag, set_kv,
    },
    world::BddWorld,
};
use oblikovati_api::wire::AddSectionViewArgs;

pub(super) fn ensure_section_base(world: &mut BddWorld) -> String {
    ensure_drawing_document(world);
    if let Some(name) = get_kv(world, "section.base_view").map(str::to_owned) {
        return name;
    }
    let base = ensure_base_view(world, "VIEW:1", 120.0, 140.0);
    set_kv(world, "section.base_view", &base);
    base
}

pub(super) fn open_section_form(world: &mut BddWorld) {
    ensure_section_base(world);
    world.drawing.active_dialog = Some("Section View".into());
    set_flag(world, "section.preview_visible", true);
    set_kv(world, "section.identifier", "A");
    set_kv(world, "section.depth_mode", "Full");
    set_kv(world, "section.depth_distance", "10.0");
    set_flag(world, "section.distance_enabled", false);
    set_flag(world, "section.include_slice", false);
    set_flag(world, "section.slice_whole_part_enabled", false);
    set_flag(world, "section.show_entire_line", true);
    set_flag(world, "section.reversed", false);
    set_kv(world, "section.first_arrowhead", "By Style");
}

pub(super) fn place_section_view_wire(world: &mut BddWorld) {
    let base = ensure_section_base(world);
    let full_depth = get_kv(world, "section.depth_mode") != Some("Distance");
    let depth_mm = if full_depth { 0.0 } else { 10.0 };
    let reverse = get_flag(world, "section.reversed");
    record_wire(world, "drawingViews.addSection");
    let _ = world
        .client()
        .expect("wire client")
        .drawing_views()
        .add_section(&AddSectionViewArgs {
            name: "SECTION A-A".into(),
            parent_view: base,
            x1: 0.0,
            y1: -28.0,
            x2: 0.0,
            y2: 28.0,
            center_xmm: 240.0,
            center_ymm: 140.0,
            full_depth,
            section_depth_mm: depth_mm,
            reverse,
            section_type: String::new(),
        });
    refresh_drawing_state(world);
    world.drawing.active_dialog = None;
    set_flag(world, "section.preview_visible", false);
    set_flag(world, "section.placed", true);
    set_kv(world, "section.view_name", "SECTION A-A");
    set_kv(world, "section.sketch_name", "Sketch1");
    set_kv(world, "section.label", "SECTION A-A SCALE 1:1");
}
