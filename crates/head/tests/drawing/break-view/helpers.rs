// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland helpers for drawing break-view BDD scenarios.
use super::super::drawing_base_view::helpers::*;
use super::super::*;
use oblikovati_api::types::{DRAWING_VIEW_AUXILIARY, DRAWING_VIEW_BASE, DRAWING_VIEW_PROJECTED};
use oblikovati_model::drawing::{DrawingBaseViewDefinition, DrawingBreakOrientation};

pub(super) fn view_by_kind(
    world: &mut ApplicationWorld,
    kind: oblikovati_api::types::DrawingViewType,
) -> DrawingBaseViewDefinition {
    let (_, drawing) = active_drawing(world);
    drawing.sheets()[drawing.active_sheet()]
        .views
        .iter()
        .rev()
        .find(|v| v.kind == kind)
        .cloned()
        .unwrap_or_else(|| panic!("drawing view kind {kind:?}: expected placed"))
}

pub(super) fn base_view(world: &mut ApplicationWorld) -> DrawingBaseViewDefinition {
    view_by_kind(world, DRAWING_VIEW_BASE)
}

pub(super) fn projected_view(world: &mut ApplicationWorld) -> DrawingBaseViewDefinition {
    view_by_kind(world, DRAWING_VIEW_PROJECTED)
}

pub(super) fn auxiliary_view(world: &mut ApplicationWorld) -> DrawingBaseViewDefinition {
    view_by_kind(world, DRAWING_VIEW_AUXILIARY)
}

pub(super) fn view_bounds_mm(world: &mut ApplicationWorld, name: &str) -> [[f64; 2]; 2] {
    let proj = active_projection(world);
    proj.view_bounds_mm
        .get(name)
        .copied()
        .unwrap_or_else(|| panic!("view {name:?}: expected projected bounds"))
}

pub(super) fn view_center_px(world: &mut ApplicationWorld, name: &str) -> [i32; 2] {
    let [a, b] = view_bounds_mm(world, name);
    sheet_mm_to_pixels(world, [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5])
}

pub(super) fn place_base_view_at_scale(
    world: &mut ApplicationWorld,
    relative: &str,
    scale_text: &str,
) {
    let copy = copy_fixture(world, relative);
    world.saved_path = Some(copy);
    start_base_view_and_browse(world);
    select_combo_item(world, "Drawing View", "1:1", scale_text);
    click_label_in_window(world, "Drawing View", "OK");
    world.pump(Vec::new());
}

pub(super) fn place_projected_above_base(world: &mut ApplicationWorld) {
    let base = base_view(world);
    let base_bounds = view_bounds_mm(world, &base.name);
    click_text_wayland(world, "Projected");
    world.pump(Vec::new());
    let base_px = view_center_px(world, &base.name);
    click_wayland(world, base_px);
    world.pump(Vec::new());
    let target_mm = [
        (base_bounds[0][0] + base_bounds[1][0]) * 0.5,
        (base_bounds[1][1] + 55.0).min(265.0),
    ];
    let target_px = sheet_mm_to_pixels(world, target_mm);
    click_wayland(world, target_px);
    world.pump(Vec::new());
    right_click_wayland(world, target_px);
    world.pump(Vec::new());
    click_text_wayland(world, "Create");
    world.pump(Vec::new());
}

pub(super) fn place_auxiliary_from_base(world: &mut ApplicationWorld) {
    let base = base_view(world);
    click_text_wayland(world, "Auxiliary");
    world.pump(Vec::new());
    let base_px = view_center_px(world, &base.name);
    click_wayland(world, base_px);
    world.pump(Vec::new());
    let edge_px = pick_vertical_edge_px(world, &base.name);
    click_wayland(world, edge_px);
    world.pump(Vec::new());
    let base_bounds = view_bounds_mm(world, &base.name);
    let loc_mm = [
        (base_bounds[1][0] + 60.0).min(385.0),
        (base_bounds[0][1] + base_bounds[1][1]) * 0.5,
    ];
    let loc_px = sheet_mm_to_pixels(world, loc_mm);
    click_wayland(world, loc_px);
    world.pump(Vec::new());
}

fn pick_vertical_edge_px(world: &mut ApplicationWorld, parent: &str) -> [i32; 2] {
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
    let (_, mid) = best_vertical
        .or(best_any)
        .unwrap_or_else(|| panic!("parent view {parent:?}: expected straight edge"));
    sheet_mm_to_pixels(world, mid)
}

pub(super) fn start_break_on_view(world: &mut ApplicationWorld, view_name: &str) {
    click_text_wayland(world, "Break");
    world.pump(Vec::new());
    let center = view_center_px(world, view_name);
    click_wayland(world, center);
    world.pump(Vec::new());
}

pub(super) fn pick_break_point_fraction(
    world: &mut ApplicationWorld,
    view_name: &str,
    orientation: DrawingBreakOrientation,
    fraction: f64,
) {
    let [bmin, bmax] = view_bounds_mm(world, view_name);
    let pt = match orientation {
        DrawingBreakOrientation::Horizontal => [
            bmin[0] + (bmax[0] - bmin[0]) * fraction,
            (bmin[1] + bmax[1]) * 0.5,
        ],
        DrawingBreakOrientation::Vertical => [
            (bmin[0] + bmax[0]) * 0.5,
            bmin[1] + (bmax[1] - bmin[1]) * fraction,
        ],
    };
    let pt_px = sheet_mm_to_pixels(world, pt);
    click_wayland(world, pt_px);
    world.pump(Vec::new());
}

pub(super) fn right_click_browser_entry(world: &mut ApplicationWorld, label: &str) {
    let (pos, size) =
        window_geometry("Model").unwrap_or_else(|| panic!("Model browser: expected open"));
    let max = [pos[0] + size[0], pos[1] + size[1]];
    let wanted: String = label.chars().filter(|ch| !ch.is_whitespace()).collect();
    let run = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|run| {
            let text: String = run.text.chars().filter(|ch| !ch.is_whitespace()).collect();
            text == wanted
                && (0..2)
                    .all(|axis| run.center()[axis] >= pos[axis] && run.center()[axis] < max[axis])
        })
        .unwrap_or_else(|| {
            panic!(
                "browser entry {label:?}: expected in Model browser; rendered: {:?}",
                world.text()
            )
        });
    right_click_wayland(world, pointer_pixels(run.center()));
    world.pump(Vec::new());
}
