// SPDX-License-Identifier: GPL-2.0-only
//! Sheet-space input handling and drawing renderer for General Dimension overlays and annotations.
use super::super::drawing_lines::screen_point;
use super::super::drawing_sheet_hit_test::{hit_test_view, screen_to_sheet_mm};
use super::draw_primitives::{
    draw_arrowhead, draw_formatted_text, draw_grip, resolve_arrow, unit_dir,
};
use super::pick::{build_dimension_from_edges, hit_test_drawing_edge, hit_test_placed_dimension};
use super::tool::{GeneralDimensionStage, GeneralDimensionTool};
use crate::{GuiCommandState, GuiDrawingProjection, GuiShellAction};
use imgui::{MouseButton, Ui};
use oblikovati_model::drawing::{
    DrawingDimensionDefinition, DrawingDimensionKind, DrawingDimensionStyle, DrawingDocument,
};

const EDGE_HIGHLIGHT: [f32; 4] = [0.10, 0.45, 0.95, 1.0];
const DIM_INK: [f32; 4] = [0.10, 0.12, 0.16, 1.0];
const DIM_HOVERED: [f32; 4] = [0.85, 0.16, 0.16, 1.0];
const DIM_SELECTED: [f32; 4] = [0.10, 0.62, 0.24, 1.0];
const DIM_PREVIEW: [f32; 4] = [0.12, 0.42, 0.85, 1.0];

#[allow(clippy::too_many_arguments)]
pub(crate) fn handle_sheet_input(
    ui: &Ui,
    state: &GuiCommandState,
    drawing: &DrawingDocument,
    projection: Option<&GuiDrawingProjection>,
    geom: ([f32; 2], [f32; 2], [f32; 2], [f64; 2]),
    tool: &mut GeneralDimensionTool,
    actions: &mut Vec<GuiShellAction>,
) -> bool {
    let (pointer, minimum, maximum, dimensions) = geom;
    if super::baseline_overlay::handle_baseline_sheet_input(
        ui,
        state,
        projection,
        geom,
        &mut tool.baseline,
        actions,
    ) {
        return true;
    }
    if super::ordinate_overlay::handle_ordinate_sheet_input(
        ui,
        state,
        drawing,
        projection,
        geom,
        &mut tool.ordinate,
        actions,
    ) {
        return true;
    }
    if super::text_note::handle_sheet_input(ui, state, drawing, geom, &mut tool.text_note, actions)
    {
        return true;
    }
    if super::leader_text::handle_sheet_input(
        ui,
        state,
        drawing,
        projection,
        geom,
        &mut tool.leader_text,
        actions,
    ) {
        return true;
    }
    if super::general_table::handle_sheet_input(
        ui,
        state,
        drawing,
        &mut tool.general_table,
        [minimum, maximum],
        dimensions,
        true,
        actions,
    ) {
        return true;
    }
    if !ui.io().want_capture_keyboard
        && !tool.is_active()
        && ui.is_key_pressed(imgui::Key::D)
        && !ui.io().key_ctrl
        && !ui.io().key_alt
    {
        tool.start(state);
        return true;
    }

    if tool.is_active() {
        let sheet_mm = screen_to_sheet_mm(pointer, minimum, maximum, dimensions);
        tool.hover_sheet_mm = Some(sheet_mm);
        if ui.is_mouse_released(MouseButton::Right) {
            tool.request_active_menu();
            return true;
        }
        if ui.is_mouse_clicked(MouseButton::Left) {
            match tool.stage.clone() {
                GeneralDimensionStage::SelectGeometry
                | GeneralDimensionStage::RotatedSelectReference => {
                    if let Some(proj) = projection
                        && let Some(edge) =
                            hit_test_drawing_edge(pointer, proj, minimum, maximum, dimensions, None)
                    {
                        tool.handle_edge_pick(edge);
                    }
                }
                GeneralDimensionStage::RotatedReferenceSelected { reference } => {
                    if let Some(proj) = projection
                        && let Some(edge) = hit_test_drawing_edge(
                            pointer,
                            proj,
                            minimum,
                            maximum,
                            dimensions,
                            Some(&reference.view_name),
                        )
                    {
                        tool.handle_edge_pick(edge);
                    }
                }
                GeneralDimensionStage::GeometrySelected => {
                    if tool.selected_edges.len() == 1
                        && tool.forced_type.is_none()
                        && let Some(proj) = projection
                        && let Some(edge) = hit_test_drawing_edge(
                            pointer,
                            proj,
                            minimum,
                            maximum,
                            dimensions,
                            Some(&tool.selected_edges[0].view_name),
                        )
                        && edge.line_index != tool.selected_edges[0].line_index
                    {
                        tool.handle_edge_pick(edge);
                    } else {
                        tool.place_dimension_at(state, sheet_mm, actions);
                    }
                }
                GeneralDimensionStage::MoveSelectTarget { .. } => {
                    if let Some(proj) = projection
                        && let Some(view_name) = hit_test_view(
                            pointer, drawing, proj, minimum, maximum, dimensions, false,
                        )
                    {
                        tool.handle_move_target_view(state, &view_name, actions);
                    }
                }
                GeneralDimensionStage::LinearSumSelectSpacing | GeneralDimensionStage::Idle => {}
            }
            return true;
        }
        return true;
    }

    let hovered = hit_test_placed_dimension(pointer, drawing, minimum, maximum, dimensions);
    tool.hovered_dimension = hovered.clone();
    if ui.is_mouse_double_clicked(MouseButton::Left)
        && let Some(name) = hovered.clone()
    {
        tool.open_edit_dimension(state, &name, None);
        return true;
    }
    if ui.is_mouse_clicked(MouseButton::Left)
        && let Some(name) = hovered.clone()
    {
        tool.selected_dimension = Some(name);
        return true;
    }
    if ui.is_mouse_released(MouseButton::Right)
        && let Some(name) = hovered
    {
        tool.request_placed_menu(name);
        return true;
    }
    false
}

/// Draw placed drawing dimensions, active edge highlights, selection badges, and live previews.
pub(crate) fn draw_overlay(
    ui: &Ui,
    list: &imgui::DrawListMut<'_>,
    drawing: &DrawingDocument,
    tool: &GeneralDimensionTool,
    [minimum, maximum]: [[f32; 2]; 2],
    dimensions: [f64; 2],
) {
    let active = drawing.active_sheet();
    let preview = tool.preview_dimension();
    list.with_clip_rect_intersect(minimum, maximum, || {
        super::baseline_overlay::draw_baseline_overlay(
            ui,
            list,
            drawing,
            &tool.baseline,
            minimum,
            maximum,
            dimensions,
        );
        super::ordinate_overlay::draw_ordinate_overlay(
            ui,
            list,
            drawing,
            &tool.ordinate,
            minimum,
            maximum,
            dimensions,
        );
        for edge in &tool.selected_edges {
            for pair in edge.points_mm.windows(2) {
                let a = screen_point(pair[0], minimum, maximum, dimensions);
                let b = screen_point(pair[1], minimum, maximum, dimensions);
                list.add_line(a, b, EDGE_HIGHLIGHT).thickness(3.0).build();
            }
        }
        if tool.selected_edges.len() == 1
            && let Some(mid) = tool.selected_edges[0]
                .points_mm
                .get(tool.selected_edges[0].points_mm.len() / 2)
        {
            let pos = screen_point(*mid, minimum, maximum, dimensions);
            let badge_min = [pos[0] + 6.0, pos[1] - 18.0];
            let badge_max = [badge_min[0] + 54.0, badge_min[1] + 16.0];
            list.add_rect(badge_min, badge_max, [0.96, 0.98, 1.0, 0.94])
                .filled(true)
                .build();
            list.add_rect(badge_min, badge_max, EDGE_HIGHLIGHT)
                .thickness(1.0)
                .build();
            list.add_text(
                [badge_min[0] + 4.0, badge_min[1] + 1.0],
                EDGE_HIGHLIGHT,
                "1. Edge",
            );
        }

        if tool.selected_edges.len() >= 2
            && tool.forced_type.is_some()
            && preview.is_none()
            && let Some(hover) = tool.hover_sheet_mm
        {
            let scale = drawing.sheets()[active]
                .views
                .iter()
                .find(|v| v.name == tool.selected_edges[0].view_name)
                .map_or(1.0, |v| v.scale);
            if let Some(temp) = build_dimension_from_edges(
                "Preview".into(),
                &tool.selected_edges,
                tool.forced_type,
                hover,
                scale,
                tool.arrowheads_inside,
            ) {
                let style = drawing.resolve_dimension_style(None);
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

        let sheet_dims = drawing.dimensions_on_sheet(active);
        let selected_set_id = tool.selected_dimension.as_deref().and_then(|sel| {
            sheet_dims
                .iter()
                .find(|d| d.name == sel)
                .and_then(|d| d.baseline_set_id.as_deref())
        });
        let hovered_set_id = tool.hovered_dimension.as_deref().and_then(|hov| {
            sheet_dims
                .iter()
                .find(|d| d.name == hov)
                .and_then(|d| d.baseline_set_id.as_deref())
        });
        let mut preview_drawn = false;
        for placed in sheet_dims {
            let dim = if let Some(p) = preview
                && p.name == placed.name
            {
                preview_drawn = true;
                p
            } else {
                placed
            };
            let selected = tool.selected_dimension.as_deref() == Some(dim.name.as_str())
                || (selected_set_id.is_some() && dim.baseline_set_id.as_deref() == selected_set_id);
            let hovered = !selected
                && (tool.hovered_dimension.as_deref() == Some(dim.name.as_str())
                    || (hovered_set_id.is_some()
                        && dim.baseline_set_id.as_deref() == hovered_set_id));
            let color = if selected {
                DIM_SELECTED
            } else if hovered {
                DIM_HOVERED
            } else {
                DIM_INK
            };
            let style = drawing.resolve_dimension_style(dim.style_name.as_deref());
            draw_dimension(
                ui,
                list,
                dim,
                &style,
                color,
                selected || hovered,
                minimum,
                maximum,
                dimensions,
            );
        }
        if let Some(p) = preview
            && !preview_drawn
        {
            let style = drawing.resolve_dimension_style(p.style_name.as_deref());
            draw_dimension(
                ui,
                list,
                p,
                &style,
                DIM_PREVIEW,
                true,
                minimum,
                maximum,
                dimensions,
            );
        }
        super::leader_text::draw_overlay(
            ui,
            list,
            drawing,
            &tool.leader_text,
            [minimum, maximum],
            dimensions,
        );
        super::general_table::draw_overlay(
            ui,
            list,
            drawing,
            &tool.general_table,
            [minimum, maximum],
            dimensions,
        );
        super::text_note::draw_overlay(
            ui,
            list,
            drawing,
            &tool.text_note,
            [minimum, maximum],
            dimensions,
        );
    });
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_dimension(
    ui: &Ui,
    list: &imgui::DrawListMut<'_>,
    dim: &DrawingDimensionDefinition,
    style: &DrawingDimensionStyle,
    color: [f32; 4],
    selected: bool,
    minimum: [f32; 2],
    maximum: [f32; 2],
    dimensions: [f64; 2],
) {
    let a = screen_point(dim.anchor_start_mm, minimum, maximum, dimensions);
    let b = screen_point(dim.anchor_end_mm, minimum, maximum, dimensions);
    let t = screen_point(dim.text_position_mm, minimum, maximum, dimensions);

    match dim.kind {
        DrawingDimensionKind::Radius => {
            list.add_line(b, t, color).thickness(1.25).build();
            let dir = unit_dir(t, b);
            draw_arrowhead(
                list,
                b,
                dir,
                resolve_arrow(dim.first_arrowhead_style, style),
                color,
            );
        }
        DrawingDimensionKind::LinearHorizontal => {
            let p1 = [a[0], t[1]];
            let p2 = [b[0], t[1]];
            list.add_line(a, p1, color).thickness(1.0).build();
            list.add_line(b, p2, color).thickness(1.0).build();
            list.add_line(p1, p2, color).thickness(1.25).build();
            let d1 = if dim.first_arrowhead_inside {
                unit_dir(p2, p1)
            } else {
                unit_dir(p1, p2)
            };
            let d2 = if dim.second_arrowhead_inside {
                unit_dir(p1, p2)
            } else {
                unit_dir(p2, p1)
            };
            draw_arrowhead(
                list,
                p1,
                d1,
                resolve_arrow(dim.first_arrowhead_style, style),
                color,
            );
            draw_arrowhead(
                list,
                p2,
                d2,
                resolve_arrow(dim.second_arrowhead_style, style),
                color,
            );
            if selected {
                draw_grip(list, a, DIM_SELECTED);
                draw_grip(list, b, DIM_SELECTED);
                draw_grip(list, p1, DIM_SELECTED);
                draw_grip(list, p2, DIM_SELECTED);
            }
        }
        DrawingDimensionKind::LinearVertical => {
            let p1 = [t[0], a[1]];
            let p2 = [t[0], b[1]];
            list.add_line(a, p1, color).thickness(1.0).build();
            list.add_line(b, p2, color).thickness(1.0).build();
            list.add_line(p1, p2, color).thickness(1.25).build();
            let d1 = if dim.first_arrowhead_inside {
                unit_dir(p2, p1)
            } else {
                unit_dir(p1, p2)
            };
            let d2 = if dim.second_arrowhead_inside {
                unit_dir(p1, p2)
            } else {
                unit_dir(p2, p1)
            };
            draw_arrowhead(
                list,
                p1,
                d1,
                resolve_arrow(dim.first_arrowhead_style, style),
                color,
            );
            draw_arrowhead(
                list,
                p2,
                d2,
                resolve_arrow(dim.second_arrowhead_style, style),
                color,
            );
            if selected {
                draw_grip(list, a, DIM_SELECTED);
                draw_grip(list, b, DIM_SELECTED);
                draw_grip(list, p1, DIM_SELECTED);
                draw_grip(list, p2, DIM_SELECTED);
            }
        }
        DrawingDimensionKind::LinearAligned | DrawingDimensionKind::LinearRotated => {
            list.add_line(a, b, color).thickness(1.25).build();
            draw_arrowhead(
                list,
                a,
                unit_dir(b, a),
                resolve_arrow(dim.first_arrowhead_style, style),
                color,
            );
            draw_arrowhead(
                list,
                b,
                unit_dir(a, b),
                resolve_arrow(dim.second_arrowhead_style, style),
                color,
            );
        }
    }

    let formatted = dim.format(style);
    draw_formatted_text(ui, list, t, &formatted, color);
    if selected {
        draw_grip(list, t, DIM_SELECTED);
    }
}
