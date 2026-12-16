// SPDX-License-Identifier: GPL-2.0-only
//! Exact sheet-mm to screen-pixel coordinate mapping for live drawing BDD steps.

use crate::{
    a11y::A11yNode,
    steps::drawing::helpers::{
        ensure_drawing_document, list_sheets, record_wire, refresh_drawing_state,
        set_model_reference,
    },
    world::BddWorld,
};
use oblikovati_api::wire::AddBaseViewArgs;

const SHEET_MARGIN_PX: f32 = 12.0;
const DEFAULT_RIBBON_H: f32 = 120.0;
const DEFAULT_STATUS_TAB_H: f32 = 48.0;

fn active_sheet_dims_mm(world: &BddWorld) -> [f64; 2] {
    let sheets = list_sheets(world);
    let active = sheets.iter().find(|s| s.active).or_else(|| sheets.first());
    active.map_or([420.0, 297.0], |s| {
        [s.width_mm.max(1.0), s.height_mm.max(1.0)]
    })
}

fn find_bounds(nodes: &[A11yNode], pred: impl Fn(&A11yNode) -> bool) -> Option<[i16; 4]> {
    nodes.iter().find(|n| pred(n)).and_then(|n| n.bounds)
}

fn default_model_browser_width(window_width: f32) -> f32 {
    (window_width * 0.25)
        .clamp(260.0, 480.0)
        .min(window_width * 0.45)
}

fn workspace_bounds(world: &BddWorld) -> [f32; 4] {
    let nodes = world.query_widgets().unwrap_or_default();
    let [wx, wy, ww, wh] = find_bounds(&nodes, |n| n.role == "frame").unwrap_or_else(|| {
        world
            .shell
            .os_window
            .as_ref()
            .expect("live OS window bounds")
            .bounds
    });
    let top = find_bounds(&nodes, |n| n.name == "Ribbon")
        .map_or(f32::from(wy) + DEFAULT_RIBBON_H, |b| f32::from(b[1] + b[3]));
    let model_w = default_model_browser_width(f32::from(ww));
    let left = find_bounds(&nodes, |n| n.name == "Model" && n.role.contains("panel"))
        .map_or(f32::from(wx) + model_w, |b| f32::from(b[0] + b[2]));
    let bottom = find_bounds(&nodes, |n| n.role == "status bar")
        .map_or(f32::from(wy + wh) - DEFAULT_STATUS_TAB_H, |b| {
            f32::from(b[1]) - 24.0
        });
    [left, top, f32::from(wx + ww), bottom]
}

/// Compute `(min_px, max_px, dims_mm)` matching `workspaces::sheet_rectangle`.
pub(crate) fn sheet_screen_rect(world: &BddWorld) -> ([f32; 2], [f32; 2], [f64; 2]) {
    let dims = active_sheet_dims_mm(world);
    let [left, top, right, bottom] = workspace_bounds(world);
    let ratio = dims[0] / dims[1];
    let avail_w = (right - left - 2.0 * SHEET_MARGIN_PX).max(1.0);
    let avail_h = (bottom - top - 2.0 * SHEET_MARGIN_PX).max(1.0);
    let width = f64::from(avail_w).min(f64::from(avail_h) * ratio) as f32;
    let height = (f64::from(width) / ratio) as f32;
    let min_x = left + (right - left - width) * 0.5;
    let min_y = top + (bottom - top - height) * 0.5;
    ([min_x, min_y], [min_x + width, min_y + height], dims)
}

/// Convert sheet coordinates `[x_mm, y_mm]` to live X11 screen coordinates `[x_px, y_px]`.
pub(crate) fn sheet_mm_to_screen(world: &BddWorld, mm: [f64; 2]) -> [i16; 2] {
    let (min_px, max_px, dims) = sheet_screen_rect(world);
    let x = min_px[0] + (mm[0] / dims[0]) as f32 * (max_px[0] - min_px[0]);
    let y = max_px[1] - (mm[1] / dims[1]) as f32 * (max_px[1] - min_px[1]);
    [x.round() as i16, y.round() as i16]
}

/// Left-click screen point `pos` until `expected_widget` appears (retries on slow llvmpipe frames).
pub(crate) fn click_until_widget(world: &mut BddWorld, pos: [i16; 2], expected_widget: &str) {
    for _ in 0..4 {
        world.click_at(pos).expect("left-click drawing canvas");
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(600);
        while std::time::Instant::now() < deadline {
            if world.find_widget(expected_widget).is_ok() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    }
}

/// Right-click screen point `pos` until `expected_widget` appears (retries on slow llvmpipe frames).
pub(crate) fn right_click_until_widget(world: &mut BddWorld, pos: [i16; 2], expected_widget: &str) {
    for _ in 0..4 {
        world
            .right_click_at(pos)
            .expect("right-click drawing canvas");
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(600);
        while std::time::Instant::now() < deadline {
            if world.find_widget(expected_widget).is_ok() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    }
}

/// Click a popup menu item (`role == "list item"`) so it never collides with ribbon buttons.
pub(crate) fn click_menu_item_live(world: &mut BddWorld, label: &str) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
    loop {
        if let Ok(nodes) = world.query_widgets()
            && let Some(pos) = nodes
                .iter()
                .find(|n| n.role == "list item" && n.name == label)
                .and_then(|n| n.center())
        {
            world.click_at(pos).expect("click menu item");
            return;
        }
        if std::time::Instant::now() >= deadline {
            let items: Vec<String> = world
                .query_widgets()
                .unwrap_or_default()
                .into_iter()
                .filter(|n| n.role == "list item" || n.role == "menu item" || n.role == "dialog")
                .map(|n| format!("{}:{}", n.role, n.name))
                .collect();
            panic!("menu list item {label:?} did not appear within 3s; visible: {items:?}");
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

/// Ensure a base view exists with the requested orientation and scale.
pub(crate) fn ensure_oriented_base_view(
    world: &mut BddWorld,
    name: &str,
    orientation: &str,
    scale: f64,
    x: f64,
    y: f64,
) -> String {
    ensure_drawing_document(world);
    if let Some(existing) = world.drawing.view_names.iter().find(|v| v.as_str() == name) {
        return existing.clone();
    }
    if world.drawing.model_reference.is_none() {
        set_model_reference(world, "fixtures/cad/cylinder-boss.opd");
    }
    record_wire(world, "drawingViews.addBase");
    let added = world
        .client()
        .expect("wire client")
        .drawing_views()
        .add_base(&AddBaseViewArgs {
            name: name.into(),
            orientation: orientation.into(),
            scale,
            center_xmm: x,
            center_ymm: y,
            ..Default::default()
        })
        .expect("drawingViews.addBase should succeed");
    refresh_drawing_state(world);
    world.drawing.selected_view = Some(added.view.name.clone());
    added.view.name
}
