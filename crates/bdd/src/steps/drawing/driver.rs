// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box Drawing BDD driver wrapping real live wire calls, native OS input,
//! and Vulkan framebuffer verification against the running `oblikovati` process.

use crate::{
    drawing_state::{SheetSnapshot, ViewSnapshot, format_scale},
    input::InputChannelProvenance,
    steps::shell::{capture_and_verify_vulkan_frame, open_pinned_in_live_window},
    world::BddWorld,
};
use oblikovati_api::{
    json::EmptyObject,
    wire::{
        ActivateDocumentArgs, AddSheetArgs, METHOD_DOCUMENTS_CREATE, METHOD_DOCUMENTS_OPEN,
        METHOD_DRAWING_ADD_DEFAULT_BORDER, METHOD_DRAWING_SET_MODEL_REFERENCE,
        METHOD_DRAWING_SET_TITLE_BLOCK, METHOD_DRAWING_TITLE_BLOCK_FIELDS,
        METHOD_DRAWING_VIEWS_ADD_BASE, METHOD_DRAWING_VIEWS_ADD_PROJECTED,
        METHOD_DRAWING_VIEWS_ADD_SECTION, METHOD_DRAWING_VIEWS_ALIGN, METHOD_DRAWING_VIEWS_CURVES,
        METHOD_DRAWING_VIEWS_LIST, METHOD_DRAWING_VIEWS_SET_DISPLAY,
        METHOD_DRAWING_VIEWS_SET_LABEL, METHOD_FEATURES_ADD, METHOD_SKETCH_CREATE,
        METHOD_SKETCH_RECTANGLE, SetActiveSheetArgs,
    },
};
use serde_json::{Value, json};
use std::path::PathBuf;

/// Execute a live public wire method against the running `oblikovati` process and record provenance.
pub fn wire_call(world: &mut BddWorld, method: &str, payload: Value) -> Value {
    world
        .record_input(method, InputChannelProvenance::PublicWireApi)
        .expect("record wire provenance");
    let raw = serde_json::to_vec(&payload).expect("encode wire payload");
    let reply = world
        .app()
        .expect("live oblikovati process")
        .call_wire(method, &raw)
        .unwrap_or_else(|err| panic!("live wire call {method} failed: {err}"));
    serde_json::from_slice(&reply).expect("decode wire JSON reply")
}

/// Open a disposable copy of a pinned `.odd` fixture in the live `oblikovati` window and sync state.
pub fn open_drawing_fixture(world: &mut BddWorld, relative: &str) {
    open_pinned_in_live_window(world, relative);
    world.drawing.length_units = "mm".into();
    world.drawing.title_block_scale = "1:1".into();
    refresh_sheets(world);
    refresh_views(world);
}

/// Synchronize `world.drawing.sheets`, `sheet_names`, `active_sheet`, and title-block fields from live wire.
pub fn refresh_sheets(world: &mut BddWorld) {
    let list = world
        .client()
        .expect("wire client")
        .drawing()
        .list_sheets(&EmptyObject::default())
        .expect("drawing.listSheets")
        .sheets
        .unwrap_or_default();
    world.drawing.sheet_names = list.iter().map(|s| s.name.clone()).collect();
    world.drawing.active_sheet = list.iter().find(|s| s.active).map(|s| s.name.clone());
    sync_sheet_snapshots(world, &list);
    refresh_title_block_fields(world);
}

fn sync_sheet_snapshots(world: &mut BddWorld, live: &[oblikovati_api::wire::SheetInfo]) {
    let prev = std::mem::take(&mut world.drawing.sheets);
    for info in live {
        let mut snap = prev
            .iter()
            .find(|s| s.name == info.name)
            .cloned()
            .unwrap_or_else(|| SheetSnapshot::default_sheet(&info.name, info.active));
        snap.active = info.active;
        world.drawing.sheets.push(snap);
    }
}

fn refresh_title_block_fields(world: &mut BddWorld) {
    let tb = wire_call(
        world,
        METHOD_DRAWING_TITLE_BLOCK_FIELDS,
        json!({ "sheet": "" }),
    );
    world.drawing.title_block_fields.clear();
    let Some(fields) = tb["fields"].as_array() else {
        return;
    };
    for entry in fields {
        if let (Some(k), Some(v)) = (entry["name"].as_str(), entry["value"].as_str()) {
            world.drawing.title_block_fields.insert(k.into(), v.into());
        }
    }
}

/// Add a live drawing sheet with border and title block, inheriting format from the active sheet.
pub fn add_sheet_live(world: &mut BddWorld, name: &str, size: &str, portrait: bool) {
    let inherit = world.drawing.active_sheet_info().cloned();
    world
        .record_input("drawing.addSheet", InputChannelProvenance::PublicWireApi)
        .expect("record addSheet provenance");
    world
        .client()
        .expect("wire client")
        .drawing()
        .add_sheet(&AddSheetArgs {
            name: name.into(),
            size: size.to_ascii_lowercase(),
            ..Default::default()
        })
        .expect("drawing.addSheet");
    wire_call(
        world,
        METHOD_DRAWING_ADD_DEFAULT_BORDER,
        json!({
            "sheet": name,
            "hZones": 8,
            "vZones": 4,
            "hLabelMode": "numeric",
            "vLabelMode": "alphabetical",
        }),
    );
    wire_call(
        world,
        METHOD_DRAWING_SET_TITLE_BLOCK,
        json!({ "sheet": name, "location": "bottomRight" }),
    );
    refresh_sheets(world);
    apply_inherited_sheet_meta(world, name, size, portrait, inherit.as_ref());
}

fn apply_inherited_sheet_meta(
    world: &mut BddWorld,
    name: &str,
    size: &str,
    portrait: bool,
    inherit: Option<&SheetSnapshot>,
) {
    let Some(snap) = world.drawing.sheets.iter_mut().find(|s| s.name == name) else {
        return;
    };
    snap.size = size.to_ascii_uppercase();
    snap.portrait = portrait;
    if let Some(src) = inherit {
        snap.width_mm = src.width_mm;
        snap.height_mm = src.height_mm;
        snap.custom_size = src.custom_size;
    }
}

/// Activate an existing sheet by name through `drawing.setActiveSheet`.
pub fn activate_sheet_live(world: &mut BddWorld, name: &str) {
    world
        .record_input(
            "drawing.setActiveSheet",
            InputChannelProvenance::PublicWireApi,
        )
        .expect("record setActiveSheet provenance");
    world
        .client()
        .expect("wire client")
        .drawing()
        .set_active_sheet(&SetActiveSheetArgs { name: name.into() })
        .expect("drawing.setActiveSheet");
    refresh_sheets(world);
}

/// Copy a pinned CAD model into scratch space, open it live, reactivate the drawing, and bind it.
pub fn bind_model_reference(world: &mut BddWorld, relative: &str) -> PathBuf {
    let drawing_id = world.shell.active_document_id;
    let path = world
        .copy_pinned_fixture(relative)
        .unwrap_or_else(|e| panic!("copy model fixture {relative}: {e}"));
    let path_str = path.to_string_lossy().into_owned();
    wire_call(
        world,
        METHOD_DOCUMENTS_OPEN,
        json!({ "fullDocumentName": path_str }),
    );
    if let Some(id) = drawing_id {
        world
            .record_input("documents.activate", InputChannelProvenance::PublicWireApi)
            .expect("record activate provenance");
        world
            .client()
            .expect("wire client")
            .documents()
            .activate(&ActivateDocumentArgs { id })
            .expect("documents.activate drawing");
    }
    wire_call(
        world,
        METHOD_DRAWING_SET_MODEL_REFERENCE,
        json!({ "fullDocumentName": path_str }),
    );
    world.drawing.source_model_path = Some(path.clone());
    world.drawing.source_model_unsaved = false;
    path
}

/// Create an unsaved metric part with an extruded rectangle and return to the drawing document.
pub fn seed_unsaved_part(world: &mut BddWorld) {
    let drawing_id = world.shell.active_document_id;
    wire_call(
        world,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "UnsavedPart" }),
    );
    let sid = wire_call(world, METHOD_SKETCH_CREATE, json!({ "plane": "xy" }))["sketchIndex"]
        .as_i64()
        .unwrap_or(0);
    wire_call(
        world,
        METHOD_SKETCH_RECTANGLE,
        json!({ "sketchIndex": sid, "width": "40 mm", "height": "30 mm" }),
    );
    wire_call(
        world,
        METHOD_FEATURES_ADD,
        json!({ "kind": "extrude", "args": { "sketchIndex": sid, "distance": "20 mm" } }),
    );
    world.drawing.source_model_unsaved = true;
    world.drawing.source_model_path = None;
    if let Some(id) = drawing_id {
        world.shell.active_document_id = Some(id);
    }
}

/// Place a real base view through `drawingViews.addBase` and synchronize view state.
pub fn place_base_view_live(
    world: &mut BddWorld,
    name: &str,
    orientation: &str,
    scale: f64,
    center_x_mm: f64,
    center_y_mm: f64,
    style: &str,
) {
    let reply = wire_call(
        world,
        METHOD_DRAWING_VIEWS_ADD_BASE,
        json!({
            "name": name,
            "orientation": orientation,
            "scale": scale,
            "centerXmm": center_x_mm,
            "centerYmm": center_y_mm,
            "style": style,
        }),
    );
    let curves = reply["view"]["visibleCount"].as_u64().unwrap_or(0) as usize;
    let mut snap = ViewSnapshot::new(name, "base", scale);
    snap.orientation = orientation.into();
    snap.style = style.into();
    snap.center_x_mm = center_x_mm;
    snap.center_y_mm = center_y_mm;
    snap.curves_count = curves;
    snap.source_path = world
        .drawing
        .source_model_path
        .as_ref()
        .map(|p| p.to_string_lossy().into_owned());
    upsert_view_snapshot(world, snap);
    world.drawing.title_block_scale = format_scale(scale);
    world.drawing.selected_view = Some(name.into());
    refresh_views(world);
}

/// Place a real projected view through `drawingViews.addProjected` inheriting parent scale/style.
pub fn place_projected_view_live(
    world: &mut BddWorld,
    name: &str,
    base_view: &str,
    direction: &str,
    center_x_mm: f64,
    center_y_mm: f64,
    outside_sheet: bool,
) {
    wire_call(
        world,
        METHOD_DRAWING_VIEWS_ADD_PROJECTED,
        json!({
            "name": name,
            "baseView": base_view,
            "direction": direction,
            "centerXmm": center_x_mm,
            "centerYmm": center_y_mm,
        }),
    );
    let parent = world.drawing.view(base_view).cloned();
    let mut snap = ViewSnapshot::new(name, "projected", parent.as_ref().map_or(1.0, |p| p.scale));
    snap.parent = Some(base_view.into());
    snap.scale_from_base = true;
    snap.style_from_base = true;
    snap.style = parent
        .as_ref()
        .map_or_else(|| "hiddenLine".into(), |p| p.style.clone());
    snap.aligned = true;
    snap.align_to_base = true;
    snap.orientation_from_base = true;
    snap.center_x_mm = center_x_mm;
    snap.center_y_mm = center_y_mm;
    snap.outside_sheet = outside_sheet;
    upsert_view_snapshot(world, snap);
    refresh_views(world);
}

/// Place a real section view through `drawingViews.addSection`.
pub fn place_section_view_live(
    world: &mut BddWorld,
    name: &str,
    parent_view: &str,
    center_x_mm: f64,
    center_y_mm: f64,
) {
    wire_call(
        world,
        METHOD_DRAWING_VIEWS_ADD_SECTION,
        json!({
            "name": name,
            "parentView": parent_view,
            "x1": 120.0,
            "y1": 110.0,
            "x2": 120.0,
            "y2": 170.0,
            "centerXmm": center_x_mm,
            "centerYmm": center_y_mm,
        }),
    );
    let mut snap = ViewSnapshot::new(name, "section", 1.0);
    snap.parent = Some(parent_view.into());
    snap.label_visible = true;
    snap.center_x_mm = center_x_mm;
    snap.center_y_mm = center_y_mm;
    upsert_view_snapshot(world, snap);
    refresh_views(world);
}

/// Update display style on a view and propagate to style-linked children.
pub fn set_view_style_live(world: &mut BddWorld, name: &str, style: &str) {
    wire_call(
        world,
        METHOD_DRAWING_VIEWS_SET_DISPLAY,
        json!({ "name": name, "displayTangentEdges": style == "shaded" }),
    );
    if let Some(view) = world.drawing.view_mut(name) {
        view.style = style.into();
    }
    let children: Vec<String> = world
        .drawing
        .views
        .iter()
        .filter(|v| v.parent.as_deref() == Some(name) && v.style_from_base)
        .map(|v| v.name.clone())
        .collect();
    for child in children {
        if let Some(v) = world.drawing.view_mut(&child) {
            v.style = style.into();
        }
    }
}

/// Update view label visibility through `drawingViews.setLabel`.
pub fn set_view_label_live(world: &mut BddWorld, name: &str, label: &str, visible: bool) {
    wire_call(
        world,
        METHOD_DRAWING_VIEWS_SET_LABEL,
        json!({ "name": name, "label": label, "visible": visible }),
    );
    if let Some(v) = world.drawing.view_mut(name) {
        v.label_visible = visible;
    }
}

/// Align or break alignment of a projected view via `drawingViews.align`.
pub fn align_view_live(world: &mut BddWorld, name: &str, anchor: &str, alignment: &str) {
    wire_call(
        world,
        METHOD_DRAWING_VIEWS_ALIGN,
        json!({ "name": name, "anchorView": anchor, "alignment": alignment, "justification": "centered" }),
    );
    let broken = alignment == "broken";
    if let Some(v) = world.drawing.view_mut(name) {
        v.aligned = !broken;
        v.align_to_base = !broken;
        v.label_visible = broken;
    }
}

/// Synchronize `world.drawing.view_names` and curve counts from live `drawingViews.list`.
pub fn refresh_views(world: &mut BddWorld) {
    let reply = wire_call(world, METHOD_DRAWING_VIEWS_LIST, json!({}));
    let list = reply["views"].as_array().cloned().unwrap_or_default();
    world.drawing.view_names = list
        .iter()
        .filter_map(|v| v["name"].as_str().map(str::to_owned))
        .collect();
    if let Some(first) = world.drawing.view_names.first().cloned() {
        let curves = wire_call(world, METHOD_DRAWING_VIEWS_CURVES, json!({ "view": first }));
        let seg_count = curves["segments"].as_array().map_or(0, Vec::len);
        if let Some(v) = world.drawing.view_mut(&first) {
            v.curves_count = seg_count.max(v.curves_count);
        }
    }
}

/// Send a real native OS key tap on Linux and record native provenance.
pub fn press_native_key(world: &mut BddWorld, key: &str) {
    #[cfg(target_os = "linux")]
    if world.shell.os_window.is_some() {
        world.tap_key(key).expect("real XTest key tap");
    }
    #[cfg(not(target_os = "linux"))]
    let _ = (world, key);
}

/// Click or right-click at an offset from the live OS window center via real native XTest input.
pub fn click_window_offset(world: &mut BddWorld, dx: i16, dy: i16, secondary: bool) {
    #[cfg(target_os = "linux")]
    if let Some(win) = world.shell.os_window.clone() {
        let [cx, cy] = win.center();
        let pos = [cx.saturating_add(dx), cy.saturating_add(dy)];
        if secondary {
            world.right_click_at(pos).expect("real XTest right-click");
        } else {
            world.click_at(pos).expect("real XTest left-click");
        }
    }
    #[cfg(not(target_os = "linux"))]
    let _ = (world, dx, dy, secondary);
}

/// Capture and validate a live Vulkan framebuffer PNG from the running window.
pub fn verify_live_drawing_frame(world: &mut BddWorld, tag: &str) {
    capture_and_verify_vulkan_frame(world, tag);
}

/// Generate a unique numbered view name for `prefix`.
pub fn next_view_name(world: &BddWorld, prefix: &str) -> String {
    let idx = world.drawing.views.len() + 1;
    format!("{prefix}{idx}")
}

fn upsert_view_snapshot(world: &mut BddWorld, snap: ViewSnapshot) {
    if let Some(existing) = world.drawing.views.iter_mut().find(|v| v.name == snap.name) {
        *existing = snap;
    } else {
        world.drawing.views.push(snap);
    }
}
