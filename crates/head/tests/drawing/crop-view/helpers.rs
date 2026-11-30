// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland helpers for drawing crop-view BDD scenarios.
use super::super::drawing_base_view::helpers::*;
use super::super::*;
use oblikovati_api::types::{DRAWING_VIEW_BASE, DRAWING_VIEW_PROJECTED};
use oblikovati_model::drawing::DrawingBaseViewDefinition;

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

pub(super) fn place_projected_beside_base(world: &mut ApplicationWorld) {
    let base = base_view(world);
    let base_bounds = view_bounds_mm(world, &base.name);
    click_text_wayland(world, "Projected");
    world.pump(Vec::new());
    let base_px = view_center_px(world, &base.name);
    click_wayland(world, base_px);
    world.pump(Vec::new());
    let target_mm = [
        (base_bounds[1][0] + 65.0).min(365.0),
        (base_bounds[0][1] + base_bounds[1][1]) * 0.5,
    ];
    let target_px = sheet_mm_to_pixels(world, target_mm);
    click_wayland(world, target_px);
    world.pump(Vec::new());
    right_click_wayland(world, target_px);
    world.pump(Vec::new());
    click_text_wayland(world, "Create");
    world.pump(Vec::new());
}

pub(super) fn browser_entry_pixels(world: &ApplicationWorld, label: &str) -> [i32; 2] {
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
    pointer_pixels(run.center())
}

pub(super) fn click_browser_entry(world: &mut ApplicationWorld, label: &str) {
    let px = browser_entry_pixels(world, label);
    click_wayland(world, px);
    world.pump(Vec::new());
}

pub(super) fn right_click_browser_entry(world: &mut ApplicationWorld, label: &str) {
    let px = browser_entry_pixels(world, label);
    right_click_wayland(world, px);
    world.pump(Vec::new());
}

pub(super) fn place_rectangular_crop_on_projected(world: &mut ApplicationWorld) {
    let proj = projected_view(world);
    let [bmin, bmax] = view_bounds_mm(world, &proj.name);
    world
        .observed_counts
        .push(((bmax[0] - bmin[0]) * 1000.0) as usize);
    click_text_wayland(world, "Crop");
    world.pump(Vec::new());
    let center = view_center_px(world, &proj.name);
    click_wayland(world, center);
    world.pump(Vec::new());
    let first_mm = [bmin[0] - 4.0, bmax[1] + 4.0];
    let second_mm = [bmin[0] + (bmax[0] - bmin[0]) * 0.55, bmin[1] - 4.0];
    let first_px = sheet_mm_to_pixels(world, first_mm);
    click_wayland(world, first_px);
    world.pump(Vec::new());
    let second_px = sheet_mm_to_pixels(world, second_mm);
    click_wayland(world, second_px);
    world.pump(Vec::new());
}

pub(super) fn create_projected_view_sketch_with_line(world: &mut ApplicationWorld) {
    let proj = projected_view(world);
    let [bmin, bmax] = view_bounds_mm(world, &proj.name);
    click_text_wayland(world, "Start Sketch");
    world.pump(Vec::new());
    let center = view_center_px(world, &proj.name);
    click_wayland(world, center);
    world.pump(Vec::new());
    click_label_in_window(world, "Drawing Sketch", "Line");
    world.pump(Vec::new());
    let p0 = sheet_mm_to_pixels(world, [bmin[0], (bmin[1] + bmax[1]) * 0.5]);
    let p1 = sheet_mm_to_pixels(world, [bmax[0], (bmin[1] + bmax[1]) * 0.5]);
    click_wayland(world, p0);
    world.pump(Vec::new());
    click_wayland(world, p1);
    world.pump(Vec::new());
    click_label_in_window(world, "Drawing Sketch", "Finish Sketch");
    world.pump(Vec::new());
}

pub(super) fn create_projected_view_sketch_with_circle(world: &mut ApplicationWorld) {
    let proj = projected_view(world);
    let [bmin, bmax] = view_bounds_mm(world, &proj.name);
    world
        .observed_counts
        .push(((bmax[0] - bmin[0]) * 1000.0) as usize);
    click_text_wayland(world, "Start Sketch");
    world.pump(Vec::new());
    let center_px = view_center_px(world, &proj.name);
    click_wayland(world, center_px);
    world.pump(Vec::new());
    click_label_in_window(world, "Drawing Sketch", "Circle");
    world.pump(Vec::new());
    let w = bmax[0] - bmin[0];
    let h = bmax[1] - bmin[1];
    let cx = bmin[0] + w * 0.25;
    let cy = (bmin[1] + bmax[1]) * 0.5;
    let radius = (w * 0.38).max(h * 0.42).max(10.0);
    let c_px = sheet_mm_to_pixels(world, [cx, cy]);
    let r_px = sheet_mm_to_pixels(world, [cx + radius, cy]);
    click_wayland(world, c_px);
    world.pump(Vec::new());
    click_wayland(world, r_px);
    world.pump(Vec::new());
    click_label_in_window(world, "Drawing Sketch", "Finish Sketch");
    world.pump(Vec::new());
}

pub(super) fn has_green_highlight_near_crop(world: &mut ApplicationWorld, view_name: &str) -> bool {
    let proj = active_projection(world);
    let Some(boundary) = proj
        .crop_boundaries
        .iter()
        .find(|b| b.view_name == view_name)
    else {
        return false;
    };
    let capture = capture_framebuffer(&mut world.app().window.native);
    let width = capture.extent[0] as usize;
    let height = capture.extent[1] as usize;
    let mut green_hits = 0usize;
    for pt in &boundary.polyline {
        let [px, py] = sheet_mm_to_pixels(world, *pt);
        for dy in -4..=4 {
            for dx in -4..=4 {
                let x = px + dx;
                let y = py + dy;
                if x < 0 || y < 0 || x as usize >= width || y as usize >= height {
                    continue;
                }
                let idx = (y as usize * width + x as usize) * 4;
                let r = capture.rgba[idx];
                let g = capture.rgba[idx + 1];
                let b = capture.rgba[idx + 2];
                if g > 120 && g > r.saturating_add(45) && g > b.saturating_add(45) {
                    green_hits += 1;
                }
            }
        }
    }
    green_hits >= 4
}
