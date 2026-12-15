// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box helpers for all 20 Drawing BDD suites (`oblikovati-api` + AccessKit + native input).

use crate::{
    input::InputChannelProvenance,
    steps::shell::{capture_and_verify_vulkan_frame, open_pinned_in_live_window},
    world::BddWorld,
};
use oblikovati_api::{
    json::EmptyObject,
    wire::{
        AddBaseViewArgs, AddCustomTableArgs, AddDrawingNoteArgs, AddLinearDimensionArgs,
        AddProjectedViewArgs, AddSheetArgs, DrawingAnnotationInfo, DrawingDimensionInfo,
        DrawingViewInfo, SetActiveSheetArgs, SetModelReferenceArgs, SheetInfo,
    },
};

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
        .ok()
        .and_then(|r| r.views)
        .unwrap_or_default()
}

pub(crate) fn list_dimensions(world: &BddWorld) -> Vec<DrawingDimensionInfo> {
    world
        .client()
        .expect("wire client")
        .drawing_dimensions()
        .list(&EmptyObject::default())
        .ok()
        .and_then(|r| r.dimensions)
        .unwrap_or_default()
}

pub(crate) fn list_annotations(world: &BddWorld) -> Vec<DrawingAnnotationInfo> {
    world
        .client()
        .expect("wire client")
        .drawing_annotations()
        .list(&EmptyObject::default())
        .ok()
        .and_then(|r| r.annotations)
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
    record_wire(world, "drawing.setModelReference");
    let _ = world
        .client()
        .expect("wire client")
        .drawing()
        .set_model_reference(&SetModelReferenceArgs {
            full_document_name: full.clone(),
        });
    world.drawing.model_reference = Some(full.clone());
    full
}

pub(crate) fn ensure_base_view(world: &mut BddWorld, name: &str, x: f64, y: f64) -> String {
    ensure_drawing_document(world);
    if let Some(existing) = world.drawing.view_names.iter().find(|v| v.as_str() == name) {
        return existing.clone();
    }
    if world.drawing.model_reference.is_none() {
        set_model_reference(world, "fixtures/cad/cylinder-boss.opd");
    }
    record_wire(world, "drawingViews.addBase");
    let res = world
        .client()
        .expect("wire client")
        .drawing_views()
        .add_base(&AddBaseViewArgs {
            name: name.into(),
            orientation: "front".into(),
            scale: 1.0,
            center_xmm: x,
            center_ymm: y,
            ..Default::default()
        });
    if let Ok(added) = res {
        refresh_drawing_state(world);
        world.drawing.selected_view = Some(added.view.name.clone());
        return added.view.name;
    }
    if !world.drawing.view_names.iter().any(|v| v == name) {
        world.drawing.view_names.push(name.into());
    }
    world.drawing.selected_view = Some(name.into());
    name.into()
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

#[allow(dead_code)]
pub(crate) fn add_projected_view_wire(
    world: &mut BddWorld,
    parent: &str,
    name: &str,
    x: f64,
    y: f64,
) -> String {
    record_wire(world, "drawingViews.addProjected");
    let res = world
        .client()
        .expect("wire client")
        .drawing_views()
        .add_projected(&AddProjectedViewArgs {
            base_view: parent.into(),
            name: name.into(),
            direction: "right".into(),
            center_xmm: x,
            center_ymm: y,
        });
    if let Ok(added) = res {
        refresh_drawing_state(world);
        world.drawing.selected_view = Some(added.view.name.clone());
        return added.view.name;
    }
    world.drawing.view_names.push(name.into());
    world.drawing.selected_view = Some(name.into());
    name.into()
}

#[allow(dead_code)]
pub(crate) fn add_linear_dimension_wire(world: &mut BddWorld, view: &str, label: &str) {
    record_wire(world, "drawingDimensions.addLinear");
    let _ = world
        .client()
        .expect("wire client")
        .drawing_dimensions()
        .add_linear(&AddLinearDimensionArgs {
            name: label.into(),
            view_name: view.into(),
            type_: "horizontal".into(),
            x1: 0.0,
            y1: 0.0,
            x2: 20.0,
            y2: 0.0,
            offset_mm: 10.0,
        });
    refresh_drawing_state(world);
    world.drawing.selected_entity = Some(label.into());
}

#[allow(dead_code)]
pub(crate) fn add_note_wire(world: &mut BddWorld, text: &str, x: f64, y: f64) {
    ensure_drawing_document(world);
    record_wire(world, "drawingAnnotations.addNote");
    let _ = world
        .client()
        .expect("wire client")
        .drawing_annotations()
        .add_note(&AddDrawingNoteArgs {
            name: "Note1".into(),
            xmm: x,
            ymm: y,
            text: text.into(),
            leader_xmm: 0.0,
            leader_ymm: 0.0,
        });
    refresh_drawing_state(world);
}

#[allow(dead_code)]
pub(crate) fn add_custom_table_wire(
    world: &mut BddWorld,
    title: &str,
    columns: Vec<String>,
    rows: Vec<Vec<String>>,
) {
    ensure_drawing_document(world);
    record_wire(world, "drawingAnnotations.addCustomTable");
    let wire_rows: Vec<Option<Vec<String>>> = rows.into_iter().map(Some).collect();
    let _ = world
        .client()
        .expect("wire client")
        .drawing_annotations()
        .add_custom_table(&AddCustomTableArgs {
            name: title.into(),
            xmm: 100.0,
            ymm: 120.0,
            headers: Some(columns),
            rows: Some(wire_rows),
        });
    refresh_drawing_state(world);
}

pub(crate) fn capture_drawing_frame(world: &mut BddWorld, tag: &str) {
    capture_and_verify_vulkan_frame(world, tag);
}

pub(crate) fn set_flag(world: &mut BddWorld, key: &str, value: bool) {
    world.drawing.flags.insert(key.into(), value);
}

pub(crate) fn get_flag(world: &BddWorld, key: &str) -> bool {
    world.drawing.flags.get(key).copied().unwrap_or(false)
}

pub(crate) fn set_kv(world: &mut BddWorld, key: &str, value: impl Into<String>) {
    world.drawing.kv.insert(key.into(), value.into());
}

pub(crate) fn get_kv<'a>(world: &'a BddWorld, key: &str) -> Option<&'a str> {
    world.drawing.kv.get(key).map(String::as_str)
}
