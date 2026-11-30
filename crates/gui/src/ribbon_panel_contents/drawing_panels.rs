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

pub(super) fn drawing_sheets(
    ui: &Ui,
    state: &GuiCommandState,
    owners: &mut crate::ribbon_panels::RibbonPanelOwners<'_>,
    actions: &mut Vec<GuiShellAction>,
) {
    let size = owners.icons.appearance.single_cell();
    let can_add = state.document.is_some() && !state.transaction_open;
    let disabled = ui.begin_disabled(!can_add);
    if owners
        .icons
        .button(ui, "New Sheet", Glyph::DrawingSheet, size)
        && let Some(drawing) = state.document
    {
        actions.push(GuiShellAction::DrawingSheet(
            crate::GuiDrawingSheetAction::NewSheet { drawing },
        ));
    }
    drop(disabled);
}

pub(super) fn annotate_dimension(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    owners: &mut crate::ribbon_panels::RibbonPanelOwners<'_>,
    actions: &mut Vec<GuiShellAction>,
) {
    let icons = owners.icons;
    let (position, size) = icons.appearance.cell(0);
    icons.cursor(ui, origin, position);
    let can_dim = state.document.is_some() && !state.drawing_updates_deferred;
    let active = owners.workspaces.crop_tools.general_dimension.is_active();
    let disabled = ui.begin_disabled(!can_dim);
    let _active_color =
        active.then(|| ui.push_style_color(imgui::StyleColor::Button, [0.16, 0.45, 0.78, 1.0]));
    if icons.button(ui, "General Dimension", Glyph::Dimension, size) {
        owners.workspaces.crop_tools.general_dimension.start(state);
    }
    drop(_active_color);
    drop(disabled);

    let (pos_baseline, size_baseline) = icons.appearance.cell(1);
    icons.cursor(ui, origin, pos_baseline);
    let baseline_active = owners
        .workspaces
        .crop_tools
        .general_dimension
        .baseline
        .is_individual_active();
    let disabled = ui.begin_disabled(!can_dim);
    if icons.button(ui, "Baseline", Glyph::DrawingBaseline, size_baseline) {
        owners
            .workspaces
            .crop_tools
            .general_dimension
            .start_baseline(state);
    }
    if baseline_active {
        draw_active_ribbon_highlight(ui);
    }
    drop(disabled);

    let (pos_set, size_set) = icons.appearance.cell(2);
    icons.cursor(ui, origin, pos_set);
    let baseline_set_active = owners
        .workspaces
        .crop_tools
        .general_dimension
        .baseline
        .is_set_active();
    let disabled = ui.begin_disabled(!can_dim);
    if icons.button(ui, "Baseline Set", Glyph::DrawingBaseline, size_set) {
        owners
            .workspaces
            .crop_tools
            .general_dimension
            .start_baseline_set(state);
    }
    if baseline_set_active {
        draw_active_ribbon_highlight(ui);
    }
    drop(disabled);

    let (pos_ord, size_ord) = icons.appearance.cell(3);
    icons.cursor(ui, origin, pos_ord);
    let ordinate_active = owners
        .workspaces
        .crop_tools
        .general_dimension
        .ordinate
        .is_individual_active();
    let disabled = ui.begin_disabled(!can_dim);
    if icons.button(ui, "Ordinate", Glyph::DrawingOrdinate, size_ord) {
        owners
            .workspaces
            .crop_tools
            .general_dimension
            .start_ordinate(state);
    }
    if ordinate_active {
        draw_active_ribbon_highlight(ui);
    }
    drop(disabled);

    let (pos_ord_set, size_ord_set) = icons.appearance.cell(4);
    icons.cursor(ui, origin, pos_ord_set);
    let ordinate_set_active = owners
        .workspaces
        .crop_tools
        .general_dimension
        .ordinate
        .is_set_active();
    let disabled = ui.begin_disabled(!can_dim);
    if icons.button(ui, "Ordinate Set", Glyph::DrawingOrdinateSet, size_ord_set) {
        owners
            .workspaces
            .crop_tools
            .general_dimension
            .start_ordinate_set(state);
    }
    if ordinate_set_active {
        draw_active_ribbon_highlight(ui);
    }
    drop(disabled);

    let (pos_style, _) = icons.appearance.cell(5);
    icons.cursor(ui, origin, [pos_style[0], pos_style[1] + 10.0]);
    let selected_dim = owners
        .workspaces
        .crop_tools
        .general_dimension
        .selected_dimension
        .clone();
    let Some(doc_id) = state.document else {
        return;
    };
    let Some(drawing) = state.drawing_documents.get(&doc_id) else {
        return;
    };
    let styles = drawing.dimension_styles();
    let current_dim = selected_dim.as_deref().and_then(|name| {
        drawing
            .dimensions_on_sheet(drawing.active_sheet())
            .into_iter()
            .find(|d| d.name == name)
            .cloned()
    });
    let preview_label = current_dim
        .as_ref()
        .and_then(|d| d.style_name.as_deref())
        .unwrap_or("By Standard");
    ui.set_next_item_width(156.0);
    if let Some(_combo) = ui.begin_combo("##drawing-dimension-style-selector", preview_label) {
        let is_standard = current_dim.as_ref().is_none_or(|d| d.style_name.is_none());
        if ui
            .selectable_config("By Standard")
            .selected(is_standard)
            .build()
            && let Some(mut dim) = current_dim.clone()
        {
            dim.style_name = None;
            actions.push(GuiShellAction::DrawingDimension(
                crate::GuiDrawingDimensionAction::Update {
                    drawing: doc_id,
                    dimension: Box::new(dim),
                },
            ));
        }
        for style in &styles {
            let sel = current_dim.as_ref().and_then(|d| d.style_name.as_deref())
                == Some(style.name.as_str());
            if ui.selectable_config(&style.name).selected(sel).build()
                && let Some(mut dim) = current_dim.clone()
            {
                dim.style_name = Some(style.name.clone());
                actions.push(GuiShellAction::DrawingDimension(
                    crate::GuiDrawingDimensionAction::Update {
                        drawing: doc_id,
                        dimension: Box::new(dim),
                    },
                ));
            }
        }
    }
}

fn draw_active_ribbon_highlight(ui: &Ui) {
    let min = ui.item_rect_min();
    let max = ui.item_rect_max();
    let list = ui.get_window_draw_list();
    list.add_rect(min, max, [0.16, 0.45, 0.78, 0.28])
        .filled(true)
        .rounding(3.0)
        .build();
    list.add_rect(min, max, [0.16, 0.45, 0.78, 1.0])
        .thickness(2.0)
        .rounding(3.0)
        .build();
}

pub(super) fn annotate_text(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    owners: &mut crate::ribbon_panels::RibbonPanelOwners<'_>,
) {
    let icons = owners.icons;
    let can_annotate = state.document.is_some() && !state.drawing_updates_deferred;

    let (pos_text, size_text) = icons.appearance.cell(0);
    icons.cursor(ui, origin, pos_text);
    let text_active = owners
        .workspaces
        .crop_tools
        .general_dimension
        .text_note
        .is_active();
    let disabled = ui.begin_disabled(!can_annotate);
    if icons.button(ui, "Text", Glyph::DrawingTextNote, size_text) {
        owners
            .workspaces
            .crop_tools
            .general_dimension
            .start_text_note(state);
    }
    if text_active {
        draw_active_ribbon_highlight(ui);
    }
    drop(disabled);

    let (position, size) = icons.appearance.cell(1);
    icons.cursor(ui, origin, position);
    let leader_active = owners
        .workspaces
        .crop_tools
        .general_dimension
        .leader_text
        .is_active();
    let disabled = ui.begin_disabled(!can_annotate);
    if icons.button(ui, "Leader Text", Glyph::DrawingLeaderText, size) {
        owners
            .workspaces
            .crop_tools
            .general_dimension
            .start_leader_text(state);
    }
    if leader_active {
        draw_active_ribbon_highlight(ui);
    }
    drop(disabled);
}

pub(super) fn annotate_table(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    owners: &mut crate::ribbon_panels::RibbonPanelOwners<'_>,
) {
    let icons = owners.icons;
    let (position, size) = icons.appearance.cell(0);
    icons.cursor(ui, origin, position);
    let can_annotate = state.document.is_some() && !state.drawing_updates_deferred;
    let table_active = owners
        .workspaces
        .crop_tools
        .general_dimension
        .general_table
        .is_active();
    let disabled = ui.begin_disabled(!can_annotate);
    if icons.button(ui, "General Table", Glyph::DrawingGeneralTable, size) {
        owners
            .workspaces
            .crop_tools
            .general_dimension
            .start_general_table(state);
    }
    if table_active {
        draw_active_ribbon_highlight(ui);
    }
    drop(disabled);
}
