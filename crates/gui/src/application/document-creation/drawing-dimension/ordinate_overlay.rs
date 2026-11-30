// SPDX-License-Identifier: GPL-2.0-only
//! Sheet-space input handling and overlay rendering for drawing Ordinate Dimension.
use super::super::drawing_lines::screen_point;
use super::super::drawing_sheet_hit_test::{hit_test_view, screen_to_sheet_mm};
use super::ordinate_geometry::snap_origin_corner_mm;
use super::ordinate_set_overlay::{
    draw_continuous_running_set, draw_ordinate_member_grips, hit_test_ordinate_origin,
};
use super::ordinate_tool::{OrdinateDimensionStage, OrdinateDimensionTool};
use super::pick::hit_test_drawing_edge;
use crate::{GuiCommandState, GuiDrawingProjection, GuiShellAction};
use imgui::{MouseButton, Ui};
use oblikovati_model::drawing::{
    DrawingDimensionStyle, DrawingDocument, DrawingOrdinateAxis, DrawingOrdinateDimension,
};
use std::f32::consts::{FRAC_PI_2, PI};

const EDGE_HIGHLIGHT: [f32; 4] = [0.10, 0.45, 0.95, 1.0];
const ORIGIN_COLOR: [f32; 4] = [0.12, 0.42, 0.85, 1.0];
const ORIGIN_PLACED_COLOR: [f32; 4] = [0.10, 0.12, 0.16, 1.0];
const ORD_INK: [f32; 4] = [0.10, 0.12, 0.16, 1.0];
const ORD_HOVERED: [f32; 4] = [0.85, 0.16, 0.16, 1.0];
const ORD_SELECTED: [f32; 4] = [0.10, 0.62, 0.24, 1.0];
const ORD_PREVIEW: [f32; 4] = [0.12, 0.42, 0.85, 1.0];

#[allow(clippy::too_many_arguments)]
pub(super) fn handle_ordinate_sheet_input(
    ui: &Ui,
    state: &GuiCommandState,
    drawing: &DrawingDocument,
    projection: Option<&GuiDrawingProjection>,
    geom: ([f32; 2], [f32; 2], [f32; 2], [f64; 2]),
    tool: &mut OrdinateDimensionTool,
    actions: &mut Vec<GuiShellAction>,
) -> bool {
    let (pointer, minimum, maximum, dimensions) = geom;
    if tool.is_active() {
        let sheet_mm = screen_to_sheet_mm(pointer, minimum, maximum, dimensions);
        tool.hover_sheet_mm = Some(sheet_mm);
        if ui.is_mouse_released(MouseButton::Right) {
            tool.request_active_menu();
            return true;
        }
        if ui.is_mouse_clicked(MouseButton::Left) {
            match tool.stage.clone() {
                OrdinateDimensionStage::SelectView => {
                    if let Some(proj) = projection
                        && let Some(view_name) = hit_test_view(
                            pointer, drawing, proj, minimum, maximum, dimensions, false,
                        )
                    {
                        tool.handle_view_pick(view_name);
                    }
                }
                OrdinateDimensionStage::SelectOrigin { view_name } => {
                    if tool.set_mode
                        && let Some(origin) =
                            hit_test_ordinate_origin(pointer, drawing, minimum, maximum, dimensions)
                    {
                        tool.handle_existing_origin_pick(&origin);
                    } else if !view_name.is_empty() {
                        let snapped = snap_origin_corner_mm(sheet_mm, projection, &view_name);
                        tool.handle_origin_pick(snapped);
                    } else if let Some(proj) = projection
                        && let Some(hit_view) = hit_test_view(
                            pointer, drawing, proj, minimum, maximum, dimensions, false,
                        )
                    {
                        let snapped = snap_origin_corner_mm(sheet_mm, projection, &hit_view);
                        tool.stage = OrdinateDimensionStage::SelectGeometry {
                            view_name: hit_view,
                            origin_mm: snapped,
                        };
                        tool.selected_edges.clear();
                        tool.mark_redraw();
                    }
                }
                OrdinateDimensionStage::SelectGeometry { view_name, .. } => {
                    if let Some(proj) = projection
                        && let Some(edge) = hit_test_drawing_edge(
                            pointer,
                            proj,
                            minimum,
                            maximum,
                            dimensions,
                            Some(&view_name),
                        )
                    {
                        tool.handle_edge_pick(state, edge, actions);
                    }
                }
                OrdinateDimensionStage::PickLocation { .. } => {
                    tool.place_initial_at(state, sheet_mm, actions);
                }
                OrdinateDimensionStage::AddGeometry { placement } => {
                    if let Some(proj) = projection
                        && let Some(edge) = hit_test_drawing_edge(
                            pointer,
                            proj,
                            minimum,
                            maximum,
                            dimensions,
                            Some(&placement.view_name),
                        )
                    {
                        tool.handle_edge_pick(state, edge, actions);
                    }
                }
                OrdinateDimensionStage::Idle => {}
            }
            return true;
        }
        return true;
    }

    let hovered = hit_test_placed_ordinate(pointer, drawing, minimum, maximum, dimensions);
    tool.hovered_ordinate = hovered.clone();
    if ui.is_mouse_clicked(MouseButton::Left)
        && let Some(name) = hovered.clone()
    {
        tool.selected_ordinate = Some(name);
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

pub(super) fn draw_ordinate_overlay(
    ui: &Ui,
    list: &imgui::DrawListMut<'_>,
    drawing: &DrawingDocument,
    tool: &OrdinateDimensionTool,
    minimum: [f32; 2],
    maximum: [f32; 2],
    dimensions: [f64; 2],
) {
    let active = drawing.active_sheet();
    let style = drawing.resolve_dimension_style(None);

    // Draw persisted visible origin indicators.
    for origin in drawing.ordinate_origins_on_sheet(active) {
        if origin.indicator_visible {
            let center = screen_point(origin.origin_mm, minimum, maximum, dimensions);
            draw_origin_indicator(list, center, ORIGIN_PLACED_COLOR);
        }
    }

    // Draw persisted ordinate dimensions, grouping ordinate sets for highlight/grips/continuous-running.
    let sheet_ords = drawing.ordinate_dimensions_on_sheet(active);
    let selected_set_id = tool.selected_ordinate.as_deref().and_then(|sel| {
        sheet_ords
            .iter()
            .find(|d| d.name == sel)
            .and_then(|d| d.ordinate_set_id.as_deref())
    });
    let hovered_set_id = tool.hovered_ordinate.as_deref().and_then(|hov| {
        sheet_ords
            .iter()
            .find(|d| d.name == hov)
            .and_then(|d| d.ordinate_set_id.as_deref())
    });
    let mut drawn_running_sets: Vec<&str> = Vec::new();
    for ord in &sheet_ords {
        if let Some(set_id) = ord.ordinate_set_id.as_deref()
            && ord.set_options.continuous_running
        {
            if drawn_running_sets.contains(&set_id) {
                continue;
            }
            drawn_running_sets.push(set_id);
            let members: Vec<&DrawingOrdinateDimension> = sheet_ords
                .iter()
                .copied()
                .filter(|d| d.ordinate_set_id.as_deref() == Some(set_id))
                .collect();
            let selected = selected_set_id == Some(set_id);
            let hovered = !selected && hovered_set_id == Some(set_id);
            let color = ordinate_color(selected, hovered);
            draw_continuous_running_set(
                ui, list, drawing, &members, color, selected, minimum, maximum, dimensions,
            );
            continue;
        }
        let selected = tool.selected_ordinate.as_deref() == Some(ord.name.as_str())
            || (selected_set_id.is_some() && ord.ordinate_set_id.as_deref() == selected_set_id);
        let hovered = !selected
            && (tool.hovered_ordinate.as_deref() == Some(ord.name.as_str())
                || (hovered_set_id.is_some() && ord.ordinate_set_id.as_deref() == hovered_set_id));
        let color = ordinate_color(selected, hovered);
        let ord_style = drawing.resolve_dimension_style(ord.style_name.as_deref());
        draw_ordinate_dimension(
            ui, list, ord, &ord_style, color, minimum, maximum, dimensions,
        );
        if selected && ord.ordinate_set_id.is_some() {
            draw_ordinate_member_grips(list, ord, ORD_SELECTED, minimum, maximum, dimensions);
        }
    }

    if !tool.is_active() {
        return;
    }

    // Draw active-command origin indicator (cursor-following or corner-fixed).
    match tool.stage {
        OrdinateDimensionStage::SelectOrigin { .. } => {
            if let Some(hover) = tool.hover_sheet_mm {
                let center = screen_point(hover, minimum, maximum, dimensions);
                draw_origin_indicator(list, center, ORIGIN_COLOR);
            }
        }
        OrdinateDimensionStage::SelectGeometry { origin_mm, .. }
        | OrdinateDimensionStage::PickLocation { origin_mm, .. } => {
            let center = screen_point(origin_mm, minimum, maximum, dimensions);
            draw_origin_indicator(list, center, ORIGIN_COLOR);
        }
        OrdinateDimensionStage::Idle
        | OrdinateDimensionStage::SelectView
        | OrdinateDimensionStage::AddGeometry { .. } => {}
    }

    // Highlight selected edges and show the single-edge selection badge.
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

    // Draw live coordinate label previews during PickLocation.
    for preview in tool.preview_dimensions(drawing) {
        draw_ordinate_dimension(
            ui,
            list,
            &preview,
            &style,
            ORD_PREVIEW,
            minimum,
            maximum,
            dimensions,
        );
    }
}

/// Draw a quartered circular origin indicator (circle + crosshairs + two alternating filled quadrants).
pub(super) fn draw_origin_indicator(
    list: &imgui::DrawListMut<'_>,
    center: [f32; 2],
    color: [f32; 4],
) {
    let radius = 7.0f32;
    let cross = radius + 3.0;
    list.add_circle(center, radius, color)
        .num_segments(24)
        .thickness(1.5)
        .build();
    list.add_line(
        [center[0] - cross, center[1]],
        [center[0] + cross, center[1]],
        color,
    )
    .thickness(1.25)
    .build();
    list.add_line(
        [center[0], center[1] - cross],
        [center[0], center[1] + cross],
        color,
    )
    .thickness(1.25)
    .build();
    fill_quadrant(list, center, radius, -FRAC_PI_2, 0.0, color);
    fill_quadrant(list, center, radius, FRAC_PI_2, PI, color);
}

fn fill_quadrant(
    list: &imgui::DrawListMut<'_>,
    center: [f32; 2],
    radius: f32,
    start_angle: f32,
    end_angle: f32,
    color: [f32; 4],
) {
    let steps = 6usize;
    let step = (end_angle - start_angle) / steps as f32;
    for i in 0..steps {
        let a0 = start_angle + i as f32 * step;
        let a1 = start_angle + (i + 1) as f32 * step;
        let p0 = [center[0] + radius * a0.cos(), center[1] + radius * a0.sin()];
        let p1 = [center[0] + radius * a1.cos(), center[1] + radius * a1.sin()];
        list.add_triangle(center, p0, p1, color)
            .filled(true)
            .build();
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_ordinate_dimension(
    ui: &Ui,
    list: &imgui::DrawListMut<'_>,
    ord: &DrawingOrdinateDimension,
    style: &DrawingDimensionStyle,
    color: [f32; 4],
    minimum: [f32; 2],
    maximum: [f32; 2],
    dimensions: [f64; 2],
) {
    let target_px = screen_point(ord.target_mm, minimum, maximum, dimensions);
    let text_px = screen_point(ord.text_position_mm, minimum, maximum, dimensions);
    let label = ord.format(style);
    let text_size = ui.calc_text_size(&label);
    match ord.axis {
        DrawingOrdinateAxis::Vertical => {
            let sign = if text_px[0] >= target_px[0] {
                1.0
            } else {
                -1.0
            };
            let elbow_x = text_px[0] - sign * 8.0;
            let text_anchor = [text_px[0] - sign * 4.0, text_px[1]];
            list.add_line(target_px, [elbow_x, target_px[1]], color)
                .thickness(1.1)
                .build();
            list.add_line([elbow_x, target_px[1]], text_anchor, color)
                .thickness(1.1)
                .build();
            let draw_x = if sign > 0.0 {
                text_px[0]
            } else {
                text_px[0] - text_size[0]
            };
            list.add_text([draw_x, text_px[1] - 0.5 * text_size[1]], color, &label);
        }
        DrawingOrdinateAxis::Horizontal => {
            let sign = if text_px[1] >= target_px[1] {
                1.0
            } else {
                -1.0
            };
            let elbow_y = text_px[1] - sign * 8.0;
            let text_anchor = [text_px[0], text_px[1] - sign * 4.0];
            list.add_line(target_px, [target_px[0], elbow_y], color)
                .thickness(1.1)
                .build();
            list.add_line([target_px[0], elbow_y], text_anchor, color)
                .thickness(1.1)
                .build();
            list.add_text(
                [
                    text_px[0] - 0.5 * text_size[0],
                    text_px[1] - 0.5 * text_size[1],
                ],
                color,
                &label,
            );
        }
    }
}

fn ordinate_color(selected: bool, hovered: bool) -> [f32; 4] {
    if selected {
        ORD_SELECTED
    } else if hovered {
        ORD_HOVERED
    } else {
        ORD_INK
    }
}

fn hit_test_placed_ordinate(
    pointer: [f32; 2],
    drawing: &DrawingDocument,
    minimum: [f32; 2],
    maximum: [f32; 2],
    dimensions: [f64; 2],
) -> Option<String> {
    let active = drawing.active_sheet();
    let mut best: Option<(f32, String)> = None;
    for ord in drawing
        .ordinate_dimensions_on_sheet(active)
        .into_iter()
        .rev()
    {
        let target_px = screen_point(ord.target_mm, minimum, maximum, dimensions);
        let text_px = screen_point(ord.text_position_mm, minimum, maximum, dimensions);
        let d_text = (pointer[0] - text_px[0]).hypot(pointer[1] - text_px[1]);
        let d_line = point_to_segment_dist(pointer, target_px, text_px);
        let dist = d_text.min(d_line);
        if dist <= 28.0 && best.as_ref().is_none_or(|(d, _)| dist < *d) {
            best = Some((dist, ord.name.clone()));
        }
    }
    best.map(|(_, name)| name)
}

fn point_to_segment_dist(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let len_sq = dx * dx + dy * dy;
    if len_sq <= 1e-6 {
        return (p[0] - a[0]).hypot(p[1] - a[1]);
    }
    let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / len_sq).clamp(0.0, 1.0);
    (p[0] - (a[0] + t * dx)).hypot(p[1] - (a[1] + t * dy))
}
