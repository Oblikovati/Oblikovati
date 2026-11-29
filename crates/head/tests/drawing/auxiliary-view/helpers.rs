// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland helpers for drawing auxiliary-view BDD scenarios.
use super::super::drawing_base_view::helpers::*;
use super::super::*;
use oblikovati_api::types::{DRAWING_VIEW_AUXILIARY, DRAWING_VIEW_BASE};

/// Return the currently targeted parent base view (the most recently placed base view).
pub(super) fn target_parent_name(world: &mut ApplicationWorld) -> String {
    let (_, drawing) = active_drawing(world);
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    sheet
        .views
        .iter()
        .rev()
        .find(|v| v.kind == DRAWING_VIEW_BASE)
        .expect("placed parent base view")
        .name
        .clone()
}

/// Return the most recently placed auxiliary view name on the active sheet.
pub(super) fn latest_auxiliary_name(world: &mut ApplicationWorld) -> String {
    let (_, drawing) = active_drawing(world);
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    sheet
        .views
        .iter()
        .rev()
        .find(|v| v.kind == DRAWING_VIEW_AUXILIARY)
        .expect("placed auxiliary view")
        .name
        .clone()
}

pub(super) fn count_auxiliary_views(world: &mut ApplicationWorld) -> usize {
    let (_, drawing) = active_drawing(world);
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    sheet
        .views
        .iter()
        .filter(|v| v.kind == DRAWING_VIEW_AUXILIARY)
        .count()
}

pub(super) fn view_center_mm(world: &mut ApplicationWorld, name: &str) -> [f64; 2] {
    let proj = active_projection(world);
    if let Some([a, b]) = proj.view_bounds_mm.get(name) {
        return [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
    }
    let (_, drawing) = active_drawing(world);
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    let view = sheet
        .views
        .iter()
        .find(|v| v.name == name)
        .unwrap_or_else(|| panic!("view {name:?}: expected on active sheet"));
    [view.center_x_mm, view.center_y_mm]
}

pub(super) fn view_center_pixels(world: &mut ApplicationWorld, name: &str) -> [i32; 2] {
    let center = view_center_mm(world, name);
    sheet_mm_to_pixels(world, center)
}

/// Pick the midpoint of the longest visible vertical (or near-vertical) straight edge of `parent`.
pub(super) fn parent_straight_edge_pixels(world: &mut ApplicationWorld, parent: &str) -> [i32; 2] {
    let proj = active_projection(world);
    let mut best_vertical: Option<(f64, [f64; 2])> = None;
    let mut best_any: Option<(f64, [f64; 2])> = None;
    for line in &proj.lines {
        if line.hidden || line.preview || line.view_name.as_deref() != Some(parent) {
            continue;
        }
        for seg in line.points.windows(2) {
            let dx = seg[1][0] - seg[0][0];
            let dy = seg[1][1] - seg[0][1];
            let len = dx.hypot(dy);
            if len < 0.5 {
                continue;
            }
            let mid = [0.5 * (seg[0][0] + seg[1][0]), 0.5 * (seg[0][1] + seg[1][1])];
            if dy.abs() >= dx.abs() && best_vertical.as_ref().is_none_or(|(l, _)| len > *l) {
                best_vertical = Some((len, mid));
            }
            if best_any.as_ref().is_none_or(|(l, _)| len > *l) {
                best_any = Some((len, mid));
            }
        }
    }
    let (_, mid) = best_vertical.or(best_any).unwrap_or_else(|| {
        panic!("parent view {parent:?}: expected a visible straight model edge")
    });
    sheet_mm_to_pixels(world, mid)
}

pub(super) fn start_auxiliary(world: &mut ApplicationWorld) {
    click_text_wayland(world, "Auxiliary");
    world.pump(Vec::new());
}

pub(super) fn select_parent_view(world: &mut ApplicationWorld) {
    let parent = target_parent_name(world);
    let center = view_center_pixels(world, &parent);
    click_wayland(world, center);
    world.pump(Vec::new());
}

pub(super) fn select_parent_straight_edge(world: &mut ApplicationWorld) {
    let parent = target_parent_name(world);
    let edge_px = parent_straight_edge_pixels(world, &parent);
    click_wayland(world, edge_px);
    world.pump(Vec::new());
}

pub(super) fn click_auxiliary_location_side(world: &mut ApplicationWorld, right_side: bool) {
    let parent = target_parent_name(world);
    let parent_center = view_center_mm(world, &parent);
    let offset = if right_side { 95. } else { -95. };
    let target_mm = [
        (parent_center[0] + offset).clamp(45., 375.),
        parent_center[1],
    ];
    let target_px = sheet_mm_to_pixels(world, target_mm);
    click_wayland(world, target_px);
    world.pump(Vec::new());
}

pub(super) fn place_auxiliary_to_side(world: &mut ApplicationWorld, right_side: bool) {
    start_auxiliary(world);
    select_parent_view(world);
    select_parent_straight_edge(world);
    click_auxiliary_location_side(world, right_side);
}

pub(super) fn place_base_view_from_fixture(
    world: &mut ApplicationWorld,
    relative: &str,
    scale_label: Option<&str>,
) {
    let path = copy_fixture(world, relative);
    world.saved_path = Some(path);
    start_base_view_and_browse(world);
    if let Some(scale) = scale_label {
        select_combo_item(world, "Drawing View", "1:1", scale);
    }
    click_label_in_window(world, "Drawing View", "OK");
    world.pump(Vec::new());
}
