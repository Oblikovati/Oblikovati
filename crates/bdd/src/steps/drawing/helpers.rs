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
    open_model_document_wire(world, &full);
    if let Some(id) = drawing_id {
        reactivate_drawing_wire(world, id);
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

fn open_model_document_wire(world: &mut BddWorld, full: &str) {
    record_wire(world, "documents.open");
    world
        .client()
        .expect("wire client")
        .documents()
        .open(&oblikovati_api::wire::OpenDocumentArgs {
            full_document_name: full.to_owned(),
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("documents.open({full}): {e}"));
}

// Opening the model makes it the active document; the drawing must be active again
// before drawing.setModelReference, which acts on the active drawing.
fn reactivate_drawing_wire(world: &mut BddWorld, id: u64) {
    record_wire(world, "documents.activate");
    world
        .client()
        .expect("wire client")
        .documents()
        .activate(&oblikovati_api::wire::ActivateDocumentArgs { id })
        .unwrap_or_else(|e| panic!("documents.activate({id}): {e}"));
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
    let args = AddBaseViewArgs {
        name: name.into(),
        orientation: orientation.into(),
        scale,
        center_xmm: x,
        center_ymm: y,
        ..Default::default()
    };
    let added = super::view_wire::add_base_view(world, &args);
    super::view_wire::select_added_view(world, added)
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
            observed_widgets_preview(world)
        );
        std::thread::sleep(WIDGET_POLL_INTERVAL);
    }
}

fn find_matching_dialog(world: &BddWorld, titles: &[&str]) -> Option<A11yNode> {
    let nodes = world.query_widgets().ok()?;
    nodes
        .into_iter()
        .find(|n| n.role == "dialog" && titles.iter().any(|t| n.name.eq_ignore_ascii_case(t)))
}

fn observed_widgets_preview(world: &BddWorld) -> Result<Vec<String>, String> {
    let nodes = world.query_widgets()?;
    Ok(nodes
        .into_iter()
        .take(25)
        .map(|n| format!("{}:{}", n.role, n.name))
        .collect())
}

/// Wait until a dialog (`role == "dialog"`) whose name matches one of `titles` is exposed;
/// panics naming every title when none appears, so a shared step accepts only a real dialog.
pub(crate) fn wait_for_any_dialog(world: &BddWorld, titles: &[&str]) -> A11yNode {
    let deadline = Instant::now() + WIDGET_WAIT_TIMEOUT;
    loop {
        if let Some(node) = find_matching_dialog(world, titles) {
            return node;
        }
        assert!(
            Instant::now() < deadline,
            "none of the accessible dialogs {titles:?} appeared within {WIDGET_WAIT_TIMEOUT:?} (nodes: {:?})",
            observed_widgets_preview(world)
        );
        std::thread::sleep(WIDGET_POLL_INTERVAL);
    }
}

pub(crate) fn wait_for_widget_enabled(world: &BddWorld, query: &str, expected: bool) -> A11yNode {
    let deadline = Instant::now() + WIDGET_WAIT_TIMEOUT;
    loop {
        if let Ok(node) = world.find_widget(query)
            && node.enabled == expected
        {
            return node;
        }
        assert!(
            Instant::now() < deadline,
            "accessible widget {query:?} did not reach enabled={expected} within {WIDGET_WAIT_TIMEOUT:?} (current: {:?})",
            world.find_widget(query)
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

pub(crate) use super::canvas_coords::{
    click_until_any_widget, click_until_widget, click_widget_until_any_widget,
    double_click_until_widget, right_click_until_widget, sheet_mm_to_screen,
};

pub(crate) fn find_bounds(
    nodes: &[A11yNode],
    pred: impl Fn(&A11yNode) -> bool,
) -> Option<[i16; 4]> {
    nodes.iter().find(|n| pred(n)).and_then(|n| n.bounds)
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
    let nodes = world.query_widgets().ok()?;
    let min_y = below_ribbon_y(world, &nodes);
    nodes
        .iter()
        .find(|n| n.role == "list item" && n.name == label)
        .or_else(|| {
            nodes.iter().rfind(|n| {
                n.role == "button" && n.name == label && n.bounds.is_some_and(|b| b[1] >= min_y)
            })
        })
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

/// Click a dialog button or tab below the Ribbon (`role == "button" | "tab"`), polling up to 3s.
pub(crate) fn click_dialog_button_live(world: &mut BddWorld, name: &str) {
    let deadline = Instant::now() + WIDGET_WAIT_TIMEOUT;
    while Instant::now() < deadline {
        if let Some(pos) = find_dialog_button_center(world, name) {
            world.click_at(pos).expect("click dialog button");
            std::thread::sleep(Duration::from_millis(80));
            return;
        }
        std::thread::sleep(WIDGET_POLL_INTERVAL);
    }
    panic!("dialog button {name:?} not found");
}

fn below_ribbon_y(world: &BddWorld, nodes: &[A11yNode]) -> i16 {
    find_bounds(nodes, |n| n.name == "Ribbon")
        .map(|r| r[1].saturating_add(r[3]))
        .or_else(|| find_bounds(nodes, |n| n.name == "Drawing Sheet Canvas").map(|r| r[1]))
        .unwrap_or_else(|| {
            world
                .shell
                .os_window
                .as_ref()
                .map_or(140, |w| w.bounds[1].saturating_add(160))
        })
}

pub(crate) fn wait_for_dialog_button_enabled(
    world: &BddWorld,
    name: &str,
    expected: bool,
) -> A11yNode {
    let deadline = Instant::now() + WIDGET_WAIT_TIMEOUT;
    loop {
        if let Some(node) = find_dialog_button_node(world, name)
            && node.enabled == expected
        {
            return node;
        }
        assert!(
            Instant::now() < deadline,
            "dialog button {name:?} did not reach enabled={expected} within {WIDGET_WAIT_TIMEOUT:?} (current: {:?})",
            find_dialog_button_node(world, name)
        );
        std::thread::sleep(WIDGET_POLL_INTERVAL);
    }
}

fn find_dialog_button_center(world: &BddWorld, name: &str) -> Option<[i16; 2]> {
    find_dialog_button_node(world, name).and_then(|n| n.center())
}

fn find_dialog_button_node(world: &BddWorld, name: &str) -> Option<A11yNode> {
    let nodes = world.query_widgets().ok()?;
    let is_target =
        |n: &A11yNode| matches!(n.role.as_str(), "button" | "tab" | "list item") && n.name == name;
    if let Some(dlg_idx) = nodes.iter().position(|n| n.role == "dialog")
        && let Some(hit) = nodes[dlg_idx + 1..].iter().rfind(|n| is_target(n))
    {
        return Some(hit.clone());
    }
    let min_y = below_ribbon_y(world, &nodes);
    nodes
        .into_iter()
        .rfind(|n| is_target(n) && n.bounds.is_some_and(|b| b[1] >= min_y))
}

/// Click a dialog checkbox matching `name`, polling up to 3s.
pub(crate) fn click_dialog_checkbox_live(world: &mut BddWorld, name: &str) {
    let deadline = Instant::now() + WIDGET_WAIT_TIMEOUT;
    while Instant::now() < deadline {
        if let Some(pos) = find_checkbox_center(world, name) {
            world.click_at(pos).expect("click checkbox");
            std::thread::sleep(Duration::from_millis(80));
            return;
        }
        std::thread::sleep(WIDGET_POLL_INTERVAL);
    }
    panic!("checkbox {name:?} not found");
}

fn find_checkbox_center(world: &BddWorld, name: &str) -> Option<[i16; 2]> {
    world
        .query_widgets()
        .ok()?
        .into_iter()
        .find(|n| n.role == "check box" && n.name.contains(name))
        .and_then(|n| n.center())
}
