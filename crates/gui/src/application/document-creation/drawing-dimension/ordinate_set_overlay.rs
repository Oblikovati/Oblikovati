// SPDX-License-Identifier: GPL-2.0-only
//! Overlay helpers for Ordinate Dimension Set: origin hit-testing, group grips, and continuous running display.
use super::super::drawing_lines::screen_point;
use super::draw_primitives::{draw_arrowhead, draw_grip};
use crate::declarative::view_models::drawing::{
    GuiDrawingArrowheadStyle as DrawingArrowheadStyle, GuiDrawingDocument as DrawingDocument,
    GuiDrawingOrdinateAxis as DrawingOrdinateAxis,
    GuiDrawingOrdinateDimension as DrawingOrdinateDimension,
    GuiDrawingOrdinateOrigin as DrawingOrdinateOrigin,
};
use imgui::Ui;

const ORIGIN_HIT_RADIUS_PX: f32 = 24.0;
const RUNNING_ORIGIN_RADIUS_PX: f32 = 4.0;

/// Hit-test existing visible ordinate origin indicators on the active sheet.
pub(super) fn hit_test_ordinate_origin(
    pointer: [f32; 2],
    drawing: &DrawingDocument,
    minimum: [f32; 2],
    maximum: [f32; 2],
    dimensions: [f64; 2],
) -> Option<DrawingOrdinateOrigin> {
    let active = drawing.active_sheet();
    let mut best: Option<(f32, DrawingOrdinateOrigin)> = None;
    for origin in drawing.ordinate_origins_on_sheet(active) {
        if !origin.indicator_visible {
            continue;
        }
        let px = screen_point(origin.origin_mm, minimum, maximum, dimensions);
        let dist = (pointer[0] - px[0]).hypot(pointer[1] - px[1]);
        if dist <= ORIGIN_HIT_RADIUS_PX && best.as_ref().is_none_or(|(d, _)| dist < *d) {
            best = Some((dist, origin.clone()));
        }
    }
    best.map(|(_, origin)| origin)
}

/// Draw selection grips for a highlighted ordinate dimension set member.
pub(super) fn draw_ordinate_member_grips(
    list: &imgui::DrawListMut<'_>,
    ord: &DrawingOrdinateDimension,
    color: [f32; 4],
    minimum: [f32; 2],
    maximum: [f32; 2],
    dimensions: [f64; 2],
) {
    let target_px = screen_point(ord.target_mm, minimum, maximum, dimensions);
    let text_px = screen_point(ord.text_position_mm, minimum, maximum, dimensions);
    draw_grip(list, target_px, color);
    draw_grip(list, text_px, color);
}

/// Draw the continuous running line, circular origin marker, member arrowheads, and labels for a set.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_continuous_running_set(
    ui: &Ui,
    list: &imgui::DrawListMut<'_>,
    drawing: &DrawingDocument,
    members: &[&DrawingOrdinateDimension],
    color: [f32; 4],
    selected: bool,
    minimum: [f32; 2],
    maximum: [f32; 2],
    dimensions: [f64; 2],
) {
    let Some(first) = members.first() else {
        return;
    };
    let axis = first.axis;
    let first_target = screen_point(first.target_mm, minimum, maximum, dimensions);
    let first_text = screen_point(first.text_position_mm, minimum, maximum, dimensions);

    match axis {
        DrawingOrdinateAxis::Vertical => {
            let sign = if first_text[0] >= first_target[0] {
                1.0
            } else {
                -1.0
            };
            let run_x = first_text[0] - sign * 10.0;
            let mut min_y = f32::INFINITY;
            let mut max_y = f32::NEG_INFINITY;
            let mut origin_y = first_text[1];
            for ord in members {
                let tpx = screen_point(ord.text_position_mm, minimum, maximum, dimensions);
                min_y = min_y.min(tpx[1]);
                max_y = max_y.max(tpx[1]);
                if ord.model_value_mm.abs() < 1e-6 {
                    origin_y = tpx[1];
                }
            }
            if min_y.is_finite() && max_y.is_finite() {
                list.add_line([run_x, min_y], [run_x, max_y], color)
                    .thickness(1.25)
                    .build();
            }
            // Circular origin marker on the running line.
            list.add_circle([run_x, origin_y], RUNNING_ORIGIN_RADIUS_PX, color)
                .num_segments(16)
                .thickness(1.5)
                .build();

            for ord in members {
                let target_px = screen_point(ord.target_mm, minimum, maximum, dimensions);
                let text_px = screen_point(ord.text_position_mm, minimum, maximum, dimensions);
                list.add_line(target_px, [run_x, target_px[1]], color)
                    .thickness(1.0)
                    .build();
                if ord.model_value_mm.abs() >= 1e-6 {
                    let dy = text_px[1] - origin_y;
                    let dir = if dy >= 0.0 { [0.0, 1.0] } else { [0.0, -1.0] };
                    draw_arrowhead(
                        list,
                        [run_x, text_px[1]],
                        dir,
                        DrawingArrowheadStyle::Filled,
                        color,
                    );
                }
                let style = drawing.resolve_dimension_style(ord.style_name.as_deref());
                let label = ord.format(&style);
                let text_size = ui.calc_text_size(&label);
                let draw_x = if sign > 0.0 {
                    text_px[0]
                } else {
                    text_px[0] - text_size[0]
                };
                list.add_text([draw_x, text_px[1] - 0.5 * text_size[1]], color, &label);
                if selected {
                    draw_ordinate_member_grips(list, ord, color, minimum, maximum, dimensions);
                }
            }
        }
        DrawingOrdinateAxis::Horizontal => {
            let sign = if first_text[1] >= first_target[1] {
                1.0
            } else {
                -1.0
            };
            let run_y = first_text[1] - sign * 10.0;
            let mut min_x = f32::INFINITY;
            let mut max_x = f32::NEG_INFINITY;
            let mut origin_x = first_text[0];
            for ord in members {
                let tpx = screen_point(ord.text_position_mm, minimum, maximum, dimensions);
                min_x = min_x.min(tpx[0]);
                max_x = max_x.max(tpx[0]);
                if ord.model_value_mm.abs() < 1e-6 {
                    origin_x = tpx[0];
                }
            }
            if min_x.is_finite() && max_x.is_finite() {
                list.add_line([min_x, run_y], [max_x, run_y], color)
                    .thickness(1.25)
                    .build();
            }
            list.add_circle([origin_x, run_y], RUNNING_ORIGIN_RADIUS_PX, color)
                .num_segments(16)
                .thickness(1.5)
                .build();

            for ord in members {
                let target_px = screen_point(ord.target_mm, minimum, maximum, dimensions);
                let text_px = screen_point(ord.text_position_mm, minimum, maximum, dimensions);
                list.add_line(target_px, [target_px[0], run_y], color)
                    .thickness(1.0)
                    .build();
                if ord.model_value_mm.abs() >= 1e-6 {
                    let dx = text_px[0] - origin_x;
                    let dir = if dx >= 0.0 { [1.0, 0.0] } else { [-1.0, 0.0] };
                    draw_arrowhead(
                        list,
                        [text_px[0], run_y],
                        dir,
                        DrawingArrowheadStyle::Filled,
                        color,
                    );
                }
                let style = drawing.resolve_dimension_style(ord.style_name.as_deref());
                let label = ord.format(&style);
                let text_size = ui.calc_text_size(&label);
                list.add_text(
                    [
                        text_px[0] - 0.5 * text_size[0],
                        text_px[1] - 0.5 * text_size[1],
                    ],
                    color,
                    &label,
                );
                if selected {
                    draw_ordinate_member_grips(list, ord, color, minimum, maximum, dimensions);
                }
            }
        }
    }
}
