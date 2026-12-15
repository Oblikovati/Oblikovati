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
            orientation: "front".into(),
            scale: 1.0,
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
