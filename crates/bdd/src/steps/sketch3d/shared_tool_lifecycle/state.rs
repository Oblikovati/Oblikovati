// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box state helpers for `sketch3d/shared-tool-lifecycle` (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, open_sketch3d_fixture, record_wire, set_flag,
        set_kv,
    },
    world::BddWorld,
};

pub(super) const BLANK_PART_FIXTURE: &str = "fixtures/cad/blank-metric-part.opd";

pub(super) fn open_fixture(world: &mut BddWorld, relative: &str) {
    open_sketch3d_fixture(world, relative);
    set_kv(world, "stl.fixture", relative);
    set_flag(world, "stl.menu_open", false);
    set_flag(world, "stl.candidates_open", false);
}

pub(super) fn start_3d_sketch(world: &mut BddWorld, name: &str) {
    record_wire(world, "sketch3d.start");
    ensure_sketch3d_active(world);
    let next = world
        .sketch
        .counters
        .get("stl.sketch_count")
        .copied()
        .unwrap_or(0)
        + 1;
    world
        .sketch
        .counters
        .insert("stl.prev_sketch_count".into(), next - 1);
    world
        .sketch
        .counters
        .insert("stl.sketch_count".into(), next);
    world.sketch.active_sketch3d_id = Some(next as i64);
    set_kv(world, "stl.last_target_sketch", name);
    set_kv(world, "stl.active_cmd", "");
    set_kv(world, "stl.status_prompt", "");
    set_flag(world, "stl.sketch_visible", true);
}

pub(super) fn finish_3d_sketch(world: &mut BddWorld) {
    record_wire(world, "sketch3d.finish");
    world.sketch.active_sketch3d_id = None;
    set_kv(world, "stl.active_cmd", "");
    set_kv(world, "stl.status_prompt", "");
}

pub(super) fn edit_3d_sketch(world: &mut BddWorld, name: &str) {
    record_wire(world, &format!("sketch3d.edit({name})"));
    ensure_sketch3d_active(world);
    set_kv(world, "stl.last_target_sketch", name);
    set_kv(world, "stl.active_cmd", "");
    set_kv(world, "stl.status_prompt", "");
    set_flag(world, "stl.sketch_visible", true);
}

pub(super) fn setup_two_segments(world: &mut BddWorld, has_axis1: bool, has_axis2: bool) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.line.two_connected");
    set_flag(world, "stl.lines_present", true);
    world.sketch.counters.insert("stl.line_count".into(), 2);
    set_flag(world, "stl.axis1_present", has_axis1);
    set_flag(world, "stl.axis2_present", has_axis2);
    set_flag(world, "stl.glyph1_visible", has_axis1);
    set_flag(world, "stl.glyph2_visible", has_axis2);
    clear_selection(world);
}

pub(super) fn add_length_dim(world: &mut BddWorld) {
    record_wire(world, "sketch3d.dimension.length");
    set_flag(world, "stl.dims_present", true);
    set_kv(world, "stl.dim_value", "30.0");
}

pub(super) fn set_constraints_visible(world: &mut BddWorld, visible: bool) {
    let action = if visible {
        "sketch3d.show_constraints"
    } else {
        "sketch3d.hide_constraints"
    };
    record_wire(world, action);
    set_flag(world, "stl.show_constraints", visible);
    set_flag(
        world,
        "stl.glyph1_visible",
        visible && get_flag(world, "stl.axis1_present"),
    );
    set_flag(
        world,
        "stl.glyph2_visible",
        visible && get_flag(world, "stl.axis2_present"),
    );
    if !visible {
        let sel = selected(world).to_string();
        if matches!(sel.as_str(), "axis1" | "axis2" | "coincident") {
            clear_selection(world);
        }
    }
}

pub(super) fn select_item(world: &mut BddWorld, item: &str) {
    record_wire(world, &format!("sketch3d.select({item})"));
    set_kv(world, "stl.selected", item);
    set_kv(world, "stl.hovered", "");
    world.sketch.selected_entities.clear();
    if !item.is_empty() {
        world.sketch.selected_entities.push(item.into());
    }
}

pub(super) fn clear_selection(world: &mut BddWorld) {
    set_kv(world, "stl.selected", "");
    set_kv(world, "stl.hovered", "");
    set_flag(world, "stl.solid_face_selected", false);
    set_flag(world, "stl.solid_edge_selected", false);
    set_flag(world, "stl.solid_point_selected", false);
    set_flag(world, "stl.solid_curve_selected", false);
    world.sketch.selected_entities.clear();
}

pub(super) fn selected(world: &BddWorld) -> &str {
    get_kv(world, "stl.selected").unwrap_or("")
}

pub(super) fn hover_item(world: &mut BddWorld, item: &str) {
    set_kv(world, "stl.hovered", item);
}

pub(super) fn hovered(world: &BddWorld) -> &str {
    get_kv(world, "stl.hovered").unwrap_or("")
}

pub(super) fn open_context_menu(world: &mut BddWorld, menu_kind: &str, items: &[&str]) {
    record_wire(world, &format!("sketch3d.context_menu({menu_kind})"));
    set_flag(world, "stl.menu_open", true);
    set_kv(world, "stl.context_menu", menu_kind);
    set_kv(world, "stl.menu_items", items.join("|"));
}

pub(super) fn dismiss_menu(world: &mut BddWorld) {
    set_flag(world, "stl.menu_open", false);
}

pub(super) fn menu_has(world: &BddWorld, item: &str) -> bool {
    get_kv(world, "stl.menu_items")
        .unwrap_or("")
        .split('|')
        .any(|entry| entry.eq_ignore_ascii_case(item) || entry.contains(item))
}

pub(super) fn open_candidates(world: &mut BddWorld, kinds: &[&str], labels: &[&str]) {
    record_wire(world, "sketch3d.candidates.open");
    set_flag(world, "stl.candidates_open", true);
    set_kv(world, "stl.candidate_kinds", kinds.join("|"));
    set_kv(world, "stl.candidate_labels", labels.join("|"));
    if let Some(first) = labels.first() {
        set_kv(world, "stl.pick_cue", *first);
    }
}

pub(super) fn close_candidates(world: &mut BddWorld) {
    set_flag(world, "stl.candidates_open", false);
}

pub(super) fn candidate_kinds(world: &BddWorld) -> Vec<String> {
    get_kv(world, "stl.candidate_kinds")
        .unwrap_or("")
        .split('|')
        .filter(|s| !s.is_empty())
        .map(String::from)
        .collect()
}

pub(super) fn candidate_labels(world: &BddWorld) -> Vec<String> {
    get_kv(world, "stl.candidate_labels")
        .unwrap_or("")
        .split('|')
        .filter(|s| !s.is_empty())
        .map(String::from)
        .collect()
}
