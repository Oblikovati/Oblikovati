// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland helpers for drawing Break Out BDD scenarios.
use super::super::drawing_base_view::helpers::*;
use super::super::*;
use oblikovati_api::types::DRAWING_VIEW_BASE;
use oblikovati_model::drawing::{DrawingBaseViewDefinition, DrawingCropBoundary};

pub(super) fn base_view(world: &mut ApplicationWorld) -> DrawingBaseViewDefinition {
    let (_, drawing) = active_drawing(world);
    drawing.sheets()[drawing.active_sheet()]
        .views
        .iter()
        .rev()
        .find(|v| v.kind == DRAWING_VIEW_BASE)
        .cloned()
        .unwrap_or_else(|| panic!("base view: expected placed on active sheet"))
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

pub(super) fn draw_circle_and_finish_sketch(world: &mut ApplicationWorld) {
    let base = base_view(world);
    let [bmin, bmax] = view_bounds_mm(world, &base.name);
    click_label_in_window(world, "Drawing Sketch", "Circle");
    world.pump(Vec::new());
    let w = bmax[0] - bmin[0];
    let h = bmax[1] - bmin[1];
    let cx = (bmin[0] + bmax[0]) * 0.5;
    let cy = (bmin[1] + bmax[1]) * 0.5;
    let radius = (w.min(h) * 0.28).max(8.0);
    let c_px = sheet_mm_to_pixels(world, [cx, cy]);
    let r_px = sheet_mm_to_pixels(world, [cx + radius, cy]);
    click_wayland(world, c_px);
    world.pump(Vec::new());
    click_wayland(world, r_px);
    world.pump(Vec::new());
    click_label_in_window(world, "Drawing Sketch", "Finish Sketch");
    world.pump(Vec::new());
}

pub(super) fn create_base_view_circular_sketch(world: &mut ApplicationWorld) {
    let base = base_view(world);
    click_text_wayland(world, "Start Sketch");
    world.pump(Vec::new());
    let center_px = view_center_px(world, &base.name);
    click_wayland(world, center_px);
    world.pump(Vec::new());
    draw_circle_and_finish_sketch(world);
}

pub(super) fn select_depth_mode(world: &mut ApplicationWorld, current: &str, target: &str) {
    click_label_in_window(world, "Break Out", current);
    world.pump(Vec::new());
    click_text_wayland(world, target);
    world.pump(Vec::new());
}

pub(super) fn select_projected_part_edge(world: &mut ApplicationWorld) {
    let base = base_view(world);
    let [bmin, bmax] = view_bounds_mm(world, &base.name);
    let edge_mm = [(bmin[0] + bmax[0]) * 0.5, bmax[1]];
    let px = sheet_mm_to_pixels(world, edge_mm);
    click_wayland(world, px);
    world.pump(Vec::new());
}

pub(super) fn has_blue_highlight_on_circle(world: &mut ApplicationWorld) -> bool {
    let base = base_view(world);
    let Some(DrawingCropBoundary::Circular {
        center_mm,
        radius_mm,
    }) = base.sketches.last().and_then(|s| s.closed_crop_boundary())
    else {
        return false;
    };
    let cx = base.center_x_mm + center_mm[0];
    let cy = base.center_y_mm + center_mm[1];
    let points: Vec<[f64; 2]> = (0..16)
        .map(|i| {
            let angle = std::f64::consts::TAU * (i as f64) / 16.0;
            [cx + radius_mm * angle.cos(), cy + radius_mm * angle.sin()]
        })
        .collect();
    count_blue_pixels_near_points(world, &points) >= 4
}

pub(super) fn has_blue_highlight_on_base_view(world: &mut ApplicationWorld) -> bool {
    let base = base_view(world);
    let [bmin, bmax] = view_bounds_mm(world, &base.name);
    let points = [
        [bmin[0], bmin[1]],
        [bmax[0], bmin[1]],
        [bmax[0], bmax[1]],
        [bmin[0], bmax[1]],
        [(bmin[0] + bmax[0]) * 0.5, bmin[1]],
        [(bmin[0] + bmax[0]) * 0.5, bmax[1]],
    ];
    count_blue_pixels_near_points(world, &points) >= 4
}

fn count_blue_pixels_near_points(world: &mut ApplicationWorld, points: &[[f64; 2]]) -> usize {
    let capture = capture_framebuffer(&mut world.app().window.native);
    let width = capture.extent[0] as usize;
    let height = capture.extent[1] as usize;
    let mut hits = 0usize;
    for pt in points {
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
                if b > 150 && b > r.saturating_add(50) && b > g.saturating_add(20) {
                    hits += 1;
                }
            }
        }
    }
    hits
}
