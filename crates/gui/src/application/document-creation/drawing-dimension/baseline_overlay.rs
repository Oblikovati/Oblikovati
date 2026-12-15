// SPDX-License-Identifier: GPL-2.0-only
//! Sheet-space input handling and preview overlay rendering for drawing Baseline Dimension.
use super::super::drawing_lines::screen_point;
use super::super::drawing_sheet_hit_test::screen_to_sheet_mm;
use super::baseline_tool::{BaselineDimensionStage, BaselineDimensionTool};
use super::overlay::draw_dimension;
use super::pick::hit_test_drawing_edge;
use crate::declarative::view_models::drawing::GuiDrawingDocument as DrawingDocument;
use crate::{GuiCommandState, GuiDrawingProjection, GuiShellAction};
use imgui::{MouseButton, Ui};

const EDGE_HIGHLIGHT: [f32; 4] = [0.10, 0.45, 0.95, 1.0];
const DIM_PREVIEW: [f32; 4] = [0.12, 0.42, 0.85, 1.0];

#[allow(clippy::too_many_arguments)]
pub(super) fn handle_baseline_sheet_input(
    ui: &Ui,
    state: &GuiCommandState,
    projection: Option<&GuiDrawingProjection>,
    geom: ([f32; 2], [f32; 2], [f32; 2], [f64; 2]),
    tool: &mut BaselineDimensionTool,
    actions: &mut Vec<GuiShellAction>,
) -> bool {
    if !tool.is_active() {
        return false;
    }
    let (pointer, minimum, maximum, dimensions) = geom;
    let sheet_mm = screen_to_sheet_mm(pointer, minimum, maximum, dimensions);
    tool.hover_sheet_mm = Some(sheet_mm);
    if ui.is_mouse_released(MouseButton::Right) {
        tool.request_context_menu();
        return true;
    }
    if ui.is_mouse_clicked(MouseButton::Left) {
        match tool.stage {
            BaselineDimensionStage::SelectGeometry => {
                let view_filter = tool.selected_edges.first().map(|e| e.view_name.as_str());
                if let Some(proj) = projection
                    && let Some(edge) = hit_test_drawing_edge(
                        pointer,
                        proj,
                        minimum,
                        maximum,
                        dimensions,
                        view_filter,
                    )
                {
                    tool.handle_edge_pick(state, edge, actions);
                }
            }
            BaselineDimensionStage::PickLocation => {
                tool.place_initial_at(state, sheet_mm, actions);
            }
            BaselineDimensionStage::AddGeometry => {
                let view_filter = tool.placement.as_ref().map(|p| p.view_name.as_str());
                if let Some(proj) = projection
                    && let Some(edge) = hit_test_drawing_edge(
                        pointer,
                        proj,
                        minimum,
                        maximum,
                        dimensions,
                        view_filter,
                    )
                {
                    tool.handle_edge_pick(state, edge, actions);
                }
            }
            BaselineDimensionStage::AddMemberToSet { ref view_name, .. } => {
                let view_name = view_name.clone();
                let edge = projection.and_then(|proj| {
                    hit_test_drawing_edge(
                        pointer,
                        proj,
                        minimum,
                        maximum,
                        dimensions,
                        Some(view_name.as_str()),
                    )
                });
                tool.handle_add_member_pick(state, edge.as_ref(), sheet_mm, actions);
            }
            BaselineDimensionStage::Idle => {}
        }
        return true;
    }
    true
}

pub(super) fn draw_baseline_overlay(
    ui: &Ui,
    list: &imgui::DrawListMut<'_>,
    drawing: &DrawingDocument,
    tool: &BaselineDimensionTool,
    minimum: [f32; 2],
    maximum: [f32; 2],
    dimensions: [f64; 2],
) {
    if !tool.is_active() {
        return;
    }
    for edge in &tool.selected_edges {
        for pair in edge.points_mm.windows(2) {
            let a = screen_point(pair[0], minimum, maximum, dimensions);
            let b = screen_point(pair[1], minimum, maximum, dimensions);
            list.add_line(a, b, EDGE_HIGHLIGHT).thickness(3.0).build();
        }
    }
    let style = drawing.resolve_dimension_style(None);
    for temp in tool.preview_dimensions(drawing) {
        draw_dimension(
            ui,
            list,
            &temp,
            &style,
            DIM_PREVIEW,
            false,
            minimum,
            maximum,
            dimensions,
        );
    }
}
