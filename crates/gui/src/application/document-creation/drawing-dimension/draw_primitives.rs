// SPDX-License-Identifier: GPL-2.0-only
//! Primitive draw helpers (text, stacked tolerances, frames, arrowheads, grips) for drawing dimensions.
use imgui::Ui;
use oblikovati_model::drawing::{
    DrawingArrowheadStyle, DrawingDimensionStyle, DrawingInspectionShape, FormattedDrawingDimension,
};

pub(super) fn draw_formatted_text(
    ui: &Ui,
    list: &imgui::DrawListMut<'_>,
    center: [f32; 2],
    formatted: &FormattedDrawingDimension,
    color: [f32; 4],
) {
    let primary_size = ui.calc_text_size(&formatted.primary_text);
    let mut total_w = primary_size[0];
    let mut total_h = primary_size[1].max(14.0);
    let mut stack_w = 0.0f32;
    if let (Some(up), Some(lo)) = (&formatted.stacked_upper, &formatted.stacked_lower) {
        let up_s = ui.calc_text_size(up);
        let lo_s = ui.calc_text_size(lo);
        stack_w = up_s[0].max(lo_s[0])
            + if formatted.stacked_in_parens {
                12.0
            } else {
                4.0
            };
        total_w += if formatted.primary_text.is_empty() {
            stack_w
        } else {
            6.0 + stack_w
        };
        total_h = total_h.max(up_s[1] + lo_s[1] + 2.0);
    }
    let origin = [center[0] - total_w * 0.5, center[1] - total_h * 0.5];
    let mut cursor_x = origin[0];
    if !formatted.primary_text.is_empty() {
        let text_min = [cursor_x, center[1] - primary_size[1] * 0.5];
        list.add_text(text_min, color, &formatted.primary_text);
        // Black-box tests read the drawn dimension text (placed or live Edit Dimension preview)
        // from AccessKit, not from a separate document query (#4301).
        crate::accessibility::record_drawn_text(&formatted.primary_text, text_min, primary_size);
        cursor_x += primary_size[0] + 6.0;
    }
    if let (Some(up), Some(lo)) = (&formatted.stacked_upper, &formatted.stacked_lower) {
        if formatted.stacked_in_parens {
            list.add_text([cursor_x, center[1] - 7.0], color, "(");
            cursor_x += 6.0;
        }
        let up_min = [cursor_x, origin[1]];
        list.add_text(up_min, color, up);
        if !up.is_empty() {
            crate::accessibility::record_drawn_text(up, up_min, ui.calc_text_size(up));
        }
        let mid_y = center[1];
        if formatted.stacked_divider {
            list.add_line([cursor_x, mid_y], [cursor_x + stack_w - 4.0, mid_y], color)
                .thickness(1.0)
                .build();
        }
        let lo_min = [cursor_x, mid_y + 1.0];
        list.add_text(lo_min, color, lo);
        if !lo.is_empty() {
            crate::accessibility::record_drawn_text(lo, lo_min, ui.calc_text_size(lo));
        }
        if formatted.stacked_in_parens {
            list.add_text([cursor_x + stack_w - 10.0, center[1] - 7.0], color, ")");
        }
    }
    let pad = 4.0;
    let box_min = [origin[0] - pad, origin[1] - pad];
    let box_max = [origin[0] + total_w + pad, origin[1] + total_h + pad];
    if formatted.basic_frame {
        draw_basic_frame(list, box_min, box_max, color);
    }
    match formatted.inspection_shape {
        DrawingInspectionShape::Rounded => {
            let rounding = (box_max[1] - box_min[1]) * 0.5;
            list.add_rect(box_min, box_max, color)
                .rounding(rounding)
                .thickness(1.4)
                .build();
        }
        DrawingInspectionShape::Angular => {
            list.add_rect(box_min, box_max, color)
                .thickness(1.4)
                .build();
        }
        DrawingInspectionShape::None => {}
    }
}

fn draw_basic_frame(
    list: &imgui::DrawListMut<'_>,
    box_min: [f32; 2],
    box_max: [f32; 2],
    color: [f32; 4],
) {
    list.add_rect(box_min, box_max, color)
        .thickness(1.25)
        .build();
    let size = [box_max[0] - box_min[0], box_max[1] - box_min[1]];
    crate::accessibility::record_drawn_text("Basic Frame", box_min, size);
}

pub(crate) fn resolve_arrow(
    override_style: DrawingArrowheadStyle,
    style: &DrawingDimensionStyle,
) -> DrawingArrowheadStyle {
    if override_style == DrawingArrowheadStyle::ByStyle {
        style.arrowhead_style
    } else {
        override_style
    }
}

pub(crate) fn unit_dir(from: [f32; 2], to: [f32; 2]) -> [f32; 2] {
    let dx = to[0] - from[0];
    let dy = to[1] - from[1];
    let len = dx.hypot(dy);
    if len < 1e-4 {
        [1.0, 0.0]
    } else {
        [dx / len, dy / len]
    }
}

pub(crate) fn draw_arrowhead(
    list: &imgui::DrawListMut<'_>,
    tip: [f32; 2],
    dir: [f32; 2],
    style: DrawingArrowheadStyle,
    color: [f32; 4],
) {
    let len = 8.0;
    let half_w = 3.0;
    let perp = [-dir[1], dir[0]];
    let back = [tip[0] - dir[0] * len, tip[1] - dir[1] * len];
    let p1 = [back[0] + perp[0] * half_w, back[1] + perp[1] * half_w];
    let p2 = [back[0] - perp[0] * half_w, back[1] - perp[1] * half_w];
    match style {
        DrawingArrowheadStyle::None => {}
        DrawingArrowheadStyle::Open | DrawingArrowheadStyle::Flared => {
            list.add_line(p1, tip, color).thickness(1.3).build();
            list.add_line(p2, tip, color).thickness(1.3).build();
        }
        DrawingArrowheadStyle::FlaredHalf1 => {
            list.add_line(p1, tip, color).thickness(1.3).build();
        }
        DrawingArrowheadStyle::FlaredHalf2 => {
            list.add_line(p2, tip, color).thickness(1.3).build();
        }
        DrawingArrowheadStyle::FilledHalf1 => {
            list.add_triangle(tip, p1, back, color).filled(true).build();
        }
        DrawingArrowheadStyle::FilledHalf2 => {
            list.add_triangle(tip, p2, back, color).filled(true).build();
        }
        DrawingArrowheadStyle::Blank
        | DrawingArrowheadStyle::Closed
        | DrawingArrowheadStyle::Datum60Blank
        | DrawingArrowheadStyle::Datum45Blank => {
            list.add_triangle(tip, p1, p2, color).filled(false).build();
        }
        DrawingArrowheadStyle::Circle | DrawingArrowheadStyle::Origin => {
            list.add_circle(tip, 3.5, color).filled(false).build();
        }
        DrawingArrowheadStyle::SmallDot => {
            list.add_circle(tip, 2.2, color).filled(true).build();
        }
        DrawingArrowheadStyle::LargeDot => {
            list.add_circle(tip, 4.0, color).filled(true).build();
        }
        DrawingArrowheadStyle::Oblique | DrawingArrowheadStyle::ThickLine => {
            let a = [tip[0] - perp[0] * 4.0, tip[1] - perp[1] * 4.0];
            let b = [tip[0] + perp[0] * 4.0, tip[1] + perp[1] * 4.0];
            list.add_line(a, b, color).thickness(2.0).build();
        }
        DrawingArrowheadStyle::ByStyle
        | DrawingArrowheadStyle::Filled
        | DrawingArrowheadStyle::Datum60Filled
        | DrawingArrowheadStyle::Datum45Filled => {
            list.add_triangle(tip, p1, p2, color).filled(true).build();
        }
    }
}

pub(crate) fn draw_grip(list: &imgui::DrawListMut<'_>, center: [f32; 2], color: [f32; 4]) {
    let r = 3.0;
    list.add_rect(
        [center[0] - r, center[1] - r],
        [center[0] + r, center[1] + r],
        color,
    )
    .filled(true)
    .build();
}
