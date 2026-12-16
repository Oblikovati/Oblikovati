// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box helpers for all 20 Drawing BDD suites (`oblikovati-api` + AccessKit + native input).

use crate::{
    a11y::A11yNode,
    input::InputChannelProvenance,
    steps::shell::{capture_and_verify_vulkan_frame, open_pinned_in_live_window},
    world::BddWorld,
};
use oblikovati_api::{
    json::EmptyObject,
    wire::{
        AddBaseViewArgs, AddProjectedViewArgs, AddSheetArgs, DrawingAnnotationInfo,
        DrawingDimensionInfo, DrawingViewInfo, SetActiveSheetArgs, SetModelReferenceArgs,
        SheetInfo,
    },
};
use std::time::{Duration, Instant};

const WIDGET_WAIT_TIMEOUT: Duration = Duration::from_secs(3);
const WIDGET_POLL_INTERVAL: Duration = Duration::from_millis(50);

pub(crate) fn record_wire(world: &mut BddWorld, action: &str) {
    world
        .record_input(action, InputChannelProvenance::PublicWireApi)
        .expect("record public wire provenance");
}

pub(crate) fn open_drawing_fixture(world: &mut BddWorld, relative: &str) {
    open_pinned_in_live_window(world, relative);
    refresh_drawing_state(world);
}

pub(crate) fn list_sheets(world: &BddWorld) -> Vec<SheetInfo> {
    world
        .client()
        .expect("wire client")
        .drawing()
        .list_sheets(&EmptyObject::default())
        .expect("drawing.listSheets")
        .sheets
        .unwrap_or_default()
}

pub(crate) fn list_views(world: &BddWorld) -> Vec<DrawingViewInfo> {
    world
        .client()
        .expect("wire client")
        .drawing_views()
        .list(&EmptyObject::default())
        .expect("drawingViews.list should succeed")
        .views
        .unwrap_or_default()
}

pub(crate) fn list_dimensions(world: &BddWorld) -> Vec<DrawingDimensionInfo> {
    world
        .client()
        .expect("wire client")
        .drawing_dimensions()
        .list(&EmptyObject::default())
        .expect("drawingDimensions.list should succeed")
        .dimensions
        .unwrap_or_default()
}

pub(crate) fn list_annotations(world: &BddWorld) -> Vec<DrawingAnnotationInfo> {
    world
        .client()
        .expect("wire client")
        .drawing_annotations()
        .list(&EmptyObject::default())
        .expect("drawingAnnotations.list should succeed")
        .annotations
        .unwrap_or_default()
}

pub(crate) fn refresh_drawing_state(world: &mut BddWorld) {
    let sheets = list_sheets(world);
    world.drawing.sheet_names = sheets.iter().map(|s| s.name.clone()).collect();
    world.drawing.active_sheet = sheets.iter().find(|s| s.active).map(|s| s.name.clone());
    let views = list_views(world);
    world.drawing.view_names = views.iter().map(|v| v.name.clone()).collect();
    let dims = list_dimensions(world);
    world.drawing.dimension_names = dims.iter().map(|d| d.name.clone()).collect();
    let anns = list_annotations(world);
    world.drawing.annotation_names = anns.iter().map(|a| a.name.clone()).collect();
}

pub(crate) fn ensure_drawing_document(world: &mut BddWorld) {
    if world.process.is_some() && !world.drawing.sheet_names.is_empty() {
        return;
    }
    open_drawing_fixture(world, "fixtures/cad/blank-drawing.odd");
}

pub(crate) fn set_model_reference(world: &mut BddWorld, relative: &str) -> String {
    let staged = world
        .copy_pinned_fixture(relative)
        .unwrap_or_else(|e| panic!("stage fixture {relative}: {e}"));
    let full = staged.to_string_lossy().into_owned();
    let drawing_id = world.shell.active_document_id;
    record_wire(world, "documents.open");
    world
        .client()
        .expect("wire client")
        .documents()
        .open(&oblikovati_api::wire::OpenDocumentArgs {
            full_document_name: full.clone(),
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("documents.open({full}): {e}"));
    if let Some(id) = drawing_id {
        record_wire(world, "documents.activate");
        world
            .client()
            .expect("wire client")
            .documents()
            .activate(&oblikovati_api::wire::ActivateDocumentArgs { id })
            .unwrap_or_else(|e| panic!("documents.activate({id}): {e}"));
    }
    record_wire(world, "drawing.setModelReference");
    world
        .client()
        .expect("wire client")
        .drawing()
        .set_model_reference(&SetModelReferenceArgs {
            full_document_name: full.clone(),
        })
        .expect("drawing.setModelReference should succeed");
    world.drawing.model_reference = Some(full.clone());
    full
}

pub(crate) fn ensure_base_view(world: &mut BddWorld, name: &str, x: f64, y: f64) -> String {
    ensure_oriented_base_view(world, name, "front", 1.0, x, y)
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
    add_base_view_wire(world, name, orientation, scale, x, y)
}

fn add_base_view_wire(
    world: &mut BddWorld,
    name: &str,
    orientation: &str,
    scale: f64,
    x: f64,
    y: f64,
) -> String {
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

pub(crate) fn add_sheet_wire(world: &mut BddWorld, name: &str, size: &str) {
    ensure_drawing_document(world);
    record_wire(world, "drawing.addSheet");
    world
        .client()
        .expect("wire client")
        .drawing()
        .add_sheet(&AddSheetArgs {
            name: name.into(),
            size: size.into(),
            ..Default::default()
        })
        .expect("drawing.addSheet should succeed");
    refresh_drawing_state(world);
}

pub(crate) fn activate_sheet_wire(world: &mut BddWorld, name: &str) {
    record_wire(world, "drawing.setActiveSheet");
    world
        .client()
        .expect("wire client")
        .drawing()
        .set_active_sheet(&SetActiveSheetArgs { name: name.into() })
        .expect("drawing.setActiveSheet should succeed");
    refresh_drawing_state(world);
}

pub(crate) fn add_projected_view_wire(
    world: &mut BddWorld,
    parent: &str,
    name: &str,
    x: f64,
    y: f64,
) -> String {
    record_wire(world, "drawingViews.addProjected");
    let added = world
        .client()
        .expect("wire client")
        .drawing_views()
        .add_projected(&AddProjectedViewArgs {
            base_view: parent.into(),
            name: name.into(),
            direction: "right".into(),
            center_xmm: x,
            center_ymm: y,
        })
        .expect("drawingViews.addProjected should succeed");
    refresh_drawing_state(world);
    world.drawing.selected_view = Some(added.view.name.clone());
    added.view.name
}

pub(crate) fn wait_for_widget(world: &BddWorld, query: &str) -> A11yNode {
    let deadline = Instant::now() + WIDGET_WAIT_TIMEOUT;
    loop {
        let last_err = match world.find_widget(query) {
            Ok(node) => return node,
            Err(err) => err,
        };
        assert!(
            Instant::now() < deadline,
            "accessible widget {query:?} did not appear within {WIDGET_WAIT_TIMEOUT:?} (last error: {last_err}; nodes: {:?})",
            world.query_widgets().map(|v| v
                .into_iter()
                .take(25)
                .map(|n| format!("{}:{}", n.role, n.name))
                .collect::<Vec<_>>())
        );
        std::thread::sleep(WIDGET_POLL_INTERVAL);
    }
}

pub(crate) fn click_widget_live(world: &mut BddWorld, query: &str) -> A11yNode {
    let _ = wait_for_widget(world, query);
    world
        .click_widget(query)
        .unwrap_or_else(|e| panic!("click accessible widget {query:?}: {e}"))
}

pub(crate) fn right_click_widget_live(world: &mut BddWorld, query: &str) -> A11yNode {
    let _ = wait_for_widget(world, query);
    world
        .right_click_widget(query)
        .unwrap_or_else(|e| panic!("right-click accessible widget {query:?}: {e}"))
}

pub(crate) fn double_click_widget_live(world: &mut BddWorld, query: &str) -> A11yNode {
    let _ = wait_for_widget(world, query);
    world
        .double_click_widget(query)
        .unwrap_or_else(|e| panic!("double-click accessible widget {query:?}: {e}"))
}

pub(crate) fn assert_widget_absent(world: &BddWorld, query: &str) {
    let deadline = Instant::now() + WIDGET_WAIT_TIMEOUT;
    while Instant::now() < deadline {
        if world.find_widget(query).is_err() {
            return;
        }
        std::thread::sleep(WIDGET_POLL_INTERVAL);
    }
    panic!("expected accessible widget {query:?} to be absent");
}

pub(crate) fn open_ribbon_tab(world: &mut BddWorld, tab: &str) {
    let _ = click_widget_live(world, tab);
}

pub(crate) fn expand_sheet_browser(world: &mut BddWorld) {
    let sheet = world
        .drawing
        .active_sheet
        .clone()
        .unwrap_or_else(|| "Sheet:1".into());
    let _ = right_click_widget_live(world, &sheet);
    let _ = click_widget_live(world, "Expand All Children");
}

pub(crate) fn capture_drawing_frame(world: &mut BddWorld, tag: &str) {
    capture_and_verify_vulkan_frame(world, tag);
}

const SHEET_MARGIN_PX: f32 = 12.0;
const DEFAULT_RIBBON_H: f32 = 120.0;
const DEFAULT_STATUS_TAB_H: f32 = 48.0;

pub(crate) fn active_sheet_dims_mm(world: &BddWorld) -> [f64; 2] {
    let sheets = list_sheets(world);
    let active = sheets.iter().find(|s| s.active).or_else(|| sheets.first());
    active.map_or([420.0, 297.0], |s| {
        [s.width_mm.max(1.0), s.height_mm.max(1.0)]
    })
}

fn find_bounds(nodes: &[A11yNode], pred: impl Fn(&A11yNode) -> bool) -> Option<[i16; 4]> {
    nodes.iter().find(|n| pred(n)).and_then(|n| n.bounds)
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
    let model_w = (f32::from(ww) * 0.25)
        .clamp(260.0, 480.0)
        .min(f32::from(ww) * 0.45);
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

/// Convert sheet coordinates `[x_mm, y_mm]` to live OS screen coordinates `[x_px, y_px]`.
pub(crate) fn sheet_mm_to_screen(world: &BddWorld, mm: [f64; 2]) -> [i16; 2] {
    let (min_px, max_px, dims) = sheet_screen_rect(world);
    let x = min_px[0] + (mm[0] / dims[0]) as f32 * (max_px[0] - min_px[0]);
    let y = max_px[1] - (mm[1] / dims[1]) as f32 * (max_px[1] - min_px[1]);
    [x.round() as i16, y.round() as i16]
}

fn poll_widget_briefly(world: &BddWorld, expected_widget: &str) -> bool {
    let deadline = Instant::now() + Duration::from_millis(600);
    while Instant::now() < deadline {
        if world.find_widget(expected_widget).is_ok() {
            return true;
        }
        std::thread::sleep(WIDGET_POLL_INTERVAL);
    }
    false
}

/// Left-click screen point `pos` until `expected_widget` appears (retries on slow llvmpipe frames).
pub(crate) fn click_until_widget(world: &mut BddWorld, pos: [i16; 2], expected_widget: &str) {
    for _ in 0..4 {
        world.click_at(pos).expect("left-click drawing canvas");
        if poll_widget_briefly(world, expected_widget) {
            return;
        }
    }
}

/// Right-click screen point `pos` until `expected_widget` appears (retries on slow llvmpipe frames).
pub(crate) fn right_click_until_widget(world: &mut BddWorld, pos: [i16; 2], expected_widget: &str) {
    for _ in 0..4 {
        world
            .right_click_at(pos)
            .expect("right-click drawing canvas");
        if poll_widget_briefly(world, expected_widget) {
            return;
        }
    }
}

/// Click a popup menu item (`role == "list item"`) so it never collides with ribbon buttons.
pub(crate) fn click_menu_item_live(world: &mut BddWorld, label: &str) {
    let deadline = Instant::now() + WIDGET_WAIT_TIMEOUT;
    while Instant::now() < deadline {
        if let Some(pos) = find_menu_item_center(world, label) {
            world.click_at(pos).expect("click menu item");
            return;
        }
        std::thread::sleep(WIDGET_POLL_INTERVAL);
    }
    panic_missing_menu_item(world, label);
}

fn find_menu_item_center(world: &BddWorld, label: &str) -> Option<[i16; 2]> {
    world
        .query_widgets()
        .ok()?
        .into_iter()
        .find(|n| n.role == "list item" && n.name == label)
        .and_then(|n| n.center())
}

fn panic_missing_menu_item(world: &BddWorld, label: &str) -> ! {
    let items: Vec<String> = world
        .query_widgets()
        .unwrap_or_default()
        .into_iter()
        .filter(|n| matches!(n.role.as_str(), "list item" | "menu item" | "dialog"))
        .map(|n| format!("{}:{}", n.role, n.name))
        .collect();
    panic!("menu list item {label:?} did not appear within 3s; visible: {items:?}");
}
