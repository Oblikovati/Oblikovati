// SPDX-License-Identifier: GPL-2.0-only
//! Place Views ribbon panel contents for drawing views, modify tools, and view sketches.
use super::*;
use crate::icons::IconGlyph as Glyph;

pub(super) fn drawing_views(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    owners: &mut crate::ribbon_panels::RibbonPanelOwners<'_>,
) {
    let icons = owners.icons;
    let (position, size) = icons.appearance.cell(0);
    icons.cursor(ui, origin, position);
    let disabled = ui.begin_disabled(state.transaction_open || state.drawing_updates_deferred);
    if icons.button(ui, "Base View", Glyph::DrawingBase, size) {
        owners.workspaces.request_base_view();
    }
    drop(disabled);
    let (position, size) = icons.appearance.cell(1);
    icons.cursor(ui, origin, position);
    let disabled = ui.begin_disabled(state.transaction_open || state.drawing_updates_deferred);
    if icons.button(ui, "Projected View", Glyph::DrawingProjected, size) {
        let selected = owners.workspaces.selected_drawing_view().map(str::to_owned);
        owners
            .workspaces
            .request_projected_view(state, selected.as_deref());
    }
    drop(disabled);
    let (position, size) = icons.appearance.cell(2);
    icons.cursor(ui, origin, position);
    let disabled = ui.begin_disabled(state.transaction_open || state.drawing_updates_deferred);
    if icons.button(ui, "Auxiliary", Glyph::DrawingAuxiliary, size) {
        owners.workspaces.request_auxiliary_view(state);
    }
    let (position, size) = icons.appearance.cell(3);
    icons.cursor(ui, origin, position);
    if icons.button(ui, "Detail", Glyph::DrawingDetail, size) {
        owners.workspaces.request_detail_view();
    }
    let (position, size) = icons.appearance.cell(4);
    icons.cursor(ui, origin, position);
    if icons.button(ui, "Section", Glyph::DrawingSection, size) {
        owners.workspaces.request_section_view(state);
    }
    let (position, size) = icons.appearance.cell(5);
    icons.cursor(ui, origin, position);
    if icons.button(ui, "Overlay", Glyph::DrawingOverlay, size) {
        owners.workspaces.request_overlay_view(state);
    }
    drop(disabled);
}

pub(super) fn drawing_modify(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    owners: &mut crate::ribbon_panels::RibbonPanelOwners<'_>,
    actions: &mut Vec<GuiShellAction>,
) {
    let icons = owners.icons;
    let (position, size) = icons.appearance.cell(0);
    icons.cursor(ui, origin, position);
    let disabled = ui.begin_disabled(state.transaction_open || state.drawing_updates_deferred);
    if icons.button(ui, "Align", Glyph::DrawingProjected, size) {
        ui.open_popup("##ribbon-drawing-alignment-menu");
    }
    drop(disabled);
    let selected = owners.workspaces.selected_drawing_view().map(str::to_owned);
    let align_state = selected.as_deref().and_then(|name| {
        let doc = state.drawing_documents.get(&state.document?)?;
        doc.sheets()[doc.active_sheet()]
            .views
            .iter()
            .find(|v| v.name == name && v.kind == oblikovati_api::types::DRAWING_VIEW_PROJECTED)
            .map(|v| v.alignment_broken)
    });
    if let Some(_popup) = ui.begin_popup("##ribbon-drawing-alignment-menu") {
        let can_align = align_state == Some(true);
        let can_break = align_state == Some(false);
        for (label, mode, enabled) in [
            (
                "Horizontal",
                crate::GuiDrawingViewAlignmentMode::Horizontal,
                can_align,
            ),
            (
                "Vertical",
                crate::GuiDrawingViewAlignmentMode::Vertical,
                can_align,
            ),
            (
                "In Position",
                crate::GuiDrawingViewAlignmentMode::InPosition,
                can_align,
            ),
            (
                "Break Alignment",
                crate::GuiDrawingViewAlignmentMode::Break,
                can_break,
            ),
        ] {
            if ui.menu_item_config(label).enabled(enabled).build()
                && let Some(name) = selected.as_deref()
            {
                owners
                    .workspaces
                    .request_view_alignment(state, name, mode, actions);
            }
        }
    }
    let (position, size) = icons.appearance.cell(1);
    icons.cursor(ui, origin, position);
    let can_modify = state.document.is_some() && !state.drawing_updates_deferred;
    let disabled = ui.begin_disabled(!can_modify);
    if icons.button(ui, "Break", Glyph::DrawingBreak, size) {
        owners.workspaces.request_break_view(state);
    }
    drop(disabled);
    let (position, size) = icons.appearance.cell(2);
    icons.cursor(ui, origin, position);
    let disabled = ui.begin_disabled(!can_modify);
    if icons.button(ui, "Break Out", Glyph::DrawingBreakOut, size) {
        owners.workspaces.request_break_out(state);
    }
    drop(disabled);
    let (position, size) = icons.appearance.cell(3);
    icons.cursor(ui, origin, position);
    let disabled = ui.begin_disabled(!can_modify);
    if icons.button(ui, "Crop", Glyph::DrawingCrop, size) {
        owners.workspaces.request_crop_view(state, actions);
    }
    drop(disabled);
    let (position, size) = icons.appearance.cell(4);
    icons.cursor(ui, origin, position);
    let disabled = ui.begin_disabled(!can_modify);
    if icons.button(ui, "Slice", Glyph::SliceGraphics, size) {
        owners.workspaces.request_slice_view(state);
    }
    drop(disabled);
}

pub(super) fn drawing_sketch(
    ui: &Ui,
    state: &GuiCommandState,
    owners: &mut crate::ribbon_panels::RibbonPanelOwners<'_>,
) {
    let size = owners.icons.appearance.single_cell();
    let can_sketch = state.document.is_some() && !state.drawing_updates_deferred;
    let disabled = ui.begin_disabled(!can_sketch);
    if owners
        .icons
        .button(ui, "Start Sketch", Glyph::CreateSketch, size)
    {
        owners.workspaces.request_drawing_sketch(state);
    }
    drop(disabled);
}
