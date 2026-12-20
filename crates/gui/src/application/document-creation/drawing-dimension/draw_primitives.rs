// SPDX-License-Identifier: GPL-2.0-only
//! Primitive draw helpers (text, stacked tolerances, frames, arrowheads, grips) for drawing dimensions.
use imgui::Ui;
use oblikovati_model::drawing::{
    DrawingArrowheadStyle, DrawingDimensionStyle, DrawingInspectionShape, FormattedDrawingDimension,
};

pub(crate) fn draw_recorded_text(
    ui: &Ui,
    list: &imgui::DrawListMut<'_>,
    min: [f32; 2],
    color: [f32; 4],
    text: &str,
) {
    list.add_text(min, color, text);
    if !text.is_empty() {
        crate::accessibility::record_drawn_text(text, min, ui.calc_text_size(text));
    }
}

fn stacked_text_size(ui: &Ui, formatted: &FormattedDrawingDimension) -> (f32, f32) {
    let (Some(up), Some(lo)) = (&formatted.stacked_upper, &formatted.stacked_lower) else {
        return (0.0, 0.0);
    };
    let up_s = ui.calc_text_size(up);
    let lo_s = ui.calc_text_size(lo);
    let pad_w = if formatted.stacked_in_parens {
        12.0
    } else {
        4.0
    };
    (up_s[0].max(lo_s[0]) + pad_w, up_s[1] + lo_s[1] + 2.0)
}

fn formatted_text_layout(
    ui: &Ui,
    formatted: &FormattedDrawingDimension,
) -> ([f32; 2], f32, [f32; 2]) {
    let primary = ui.calc_text_size(&formatted.primary_text);
    let (stack_w, stack_h) = stacked_text_size(ui, formatted);
    let gap = if stack_w > 0.0 && !formatted.primary_text.is_empty() {
        6.0
    } else {
        0.0
    };
    let total = [
        primary[0] + gap + stack_w,
        primary[1].max(14.0).max(stack_h),
    ];
    (primary, stack_w, total)
}

fn draw_stacked_text(
    ui: &Ui,
    list: &imgui::DrawListMut<'_>,
    geom: [f32; 4],
    formatted: &FormattedDrawingDimension,
    color: [f32; 4],
) {
    let [mut x, origin_y, center_y, stack_w] = geom;
    let (Some(up), Some(lo)) = (&formatted.stacked_upper, &formatted.stacked_lower) else {
        return;
    };
    if formatted.stacked_in_parens {
        draw_recorded_text(ui, list, [x, center_y - 7.0], color, "(");
        x += 6.0;
    }
    draw_recorded_text(ui, list, [x, origin_y], color, up);
    if formatted.stacked_divider {
        list.add_line([x, center_y], [x + stack_w - 4.0, center_y], color)
            .thickness(1.0)
            .build();
    }
    draw_recorded_text(ui, list, [x, center_y + 1.0], color, lo);
    if formatted.stacked_in_parens {
        let close_pos = [x + stack_w - 10.0, center_y - 7.0];
        draw_recorded_text(ui, list, close_pos, color, ")");
    }
}

fn draw_formatted_frame(
    list: &imgui::DrawListMut<'_>,
    origin: [f32; 2],
    size: [f32; 2],
    formatted: &FormattedDrawingDimension,
    color: [f32; 4],
) {
    let pad = 4.0;
    let min = [origin[0] - pad, origin[1] - pad];
    let max = [origin[0] + size[0] + pad, origin[1] + size[1] + pad];
    if formatted.basic_frame {
        list.add_rect(min, max, color).thickness(1.25).build();
    }
    let rounding = match formatted.inspection_shape {
        DrawingInspectionShape::Rounded => (max[1] - min[1]) * 0.5,
        DrawingInspectionShape::Angular => 0.0,
        DrawingInspectionShape::None => return,
    };
    list.add_rect(min, max, color)
        .rounding(rounding)
        .thickness(1.4)
        .build();
}

pub(crate) fn draw_formatted_text(
    ui: &Ui,
    list: &imgui::DrawListMut<'_>,
    center: [f32; 2],
    formatted: &FormattedDrawingDimension,
    color: [f32; 4],
) {
    let (primary_size, stack_w, size) = formatted_text_layout(ui, formatted);
    let origin = [center[0] - size[0] * 0.5, center[1] - size[1] * 0.5];
    let mut cursor_x = origin[0];
    if !formatted.primary_text.is_empty() {
        let text_min = [cursor_x, center[1] - primary_size[1] * 0.5];
        // Black-box tests read the drawn dimension text (placed or live Edit Dimension preview)
        // from AccessKit, not from a separate document query (#4301).
        draw_recorded_text(ui, list, text_min, color, &formatted.primary_text);
        cursor_x += primary_size[0] + 6.0;
    }
    draw_stacked_text(
        ui,
        list,
        [cursor_x, origin[1], center[1], stack_w],
        formatted,
        color,
    );
    draw_formatted_frame(list, origin, size, formatted, color);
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
