// SPDX-License-Identifier: GPL-2.0-only
//! Draw section cutting lines, end stubs, arrowheads, letter callouts, and sketch-edit highlights.
use super::drawing_lines::screen_point;
use crate::declarative::view_models::drawing::{
    GuiDrawingBaseViewDefinition as DrawingBaseViewDefinition,
    GuiDrawingSectionSpec as DrawingSectionSpec, GuiSectionArrowheadStyle as SectionArrowheadStyle,
};
use oblikovati_api::types::DRAWING_VIEW_SECTION;

const CUT_LINE_COLOR: [f32; 4] = [0.08, 0.08, 0.12, 1.0];
const PREVIEW_LINE_COLOR: [f32; 4] = [0.10, 0.36, 0.86, 1.0];
const SKETCH_LINE_COLOR: [f32; 4] = [0.12, 0.62, 0.28, 1.0];

/// Transient cutting-line preview rendered while defining or placing a section view.
pub(super) struct SectionLinePreview<'a> {
    pub(super) points_mm: &'a [[f64; 2]],
    pub(super) identifier: &'a str,
    pub(super) show_indicators: bool,
    pub(super) reversed: bool,
    pub(super) sketch_edit: bool,
}

pub(super) fn draw(
    ui: &imgui::Ui,
    list: &imgui::DrawListMut<'_>,
    views: &[DrawingBaseViewDefinition],
    preview: Option<SectionLinePreview<'_>>,
    [minimum, maximum]: [[f32; 2]; 2],
    dimensions: [f64; 2],
) {
    for view in views.iter().filter(|v| v.kind == DRAWING_VIEW_SECTION) {
        let Some(spec) = view.section.as_ref() else {
            continue;
        };
        let Some(parent) = view
            .parent_view
            .as_deref()
            .and_then(|name| views.iter().find(|v| v.name == name))
        else {
            continue;
        };
        let sheet_pts: Vec<[f64; 2]> = spec
            .line_points_mm
            .iter()
            .map(|p| [parent.center_x_mm + p[0], parent.center_y_mm + p[1]])
            .collect();
        draw_cutting_line(
            ui,
            list,
            &sheet_pts,
            spec,
            CUT_LINE_COLOR,
            [minimum, maximum],
            dimensions,
        );
    }

    if let Some(prev) = preview {
        let color = if prev.sketch_edit {
            SKETCH_LINE_COLOR
        } else {
            PREVIEW_LINE_COLOR
        };
        draw_preview_cutting_line(ui, list, prev, color, [minimum, maximum], dimensions);
    }
}

fn draw_cutting_line(
    ui: &imgui::Ui,
    list: &imgui::DrawListMut<'_>,
    sheet_pts: &[[f64; 2]],
    spec: &DrawingSectionSpec,
    color: [f32; 4],
    [minimum, maximum]: [[f32; 2]; 2],
    dimensions: [f64; 2],
) {
    if sheet_pts.len() < 2 {
        return;
    }
    let screen_pts: Vec<[f32; 2]> = sheet_pts
        .iter()
        .map(|&p| screen_point(p, minimum, maximum, dimensions))
        .collect();
    let first = screen_pts[0];
    let last = screen_pts[screen_pts.len() - 1];

    if spec.show_entire_line {
        for pair in screen_pts.windows(2) {
            list.add_line(pair[0], pair[1], color)
                .thickness(1.6)
                .build();
        }
    } else {
        // Draw only thick end stubs when the middle of the cutting line is hidden.
        let stub = 12.0_f32;
        let next = screen_pts[1];
        let prev = screen_pts[screen_pts.len() - 2];
        draw_stub(list, first, next, stub, color);
        draw_stub(list, last, prev, stub, color);
    }

    let arrow_mm = spec.arrow_direction();
    // Convert sheet-space direction (+Y up) to screen-space (+Y down).
    let arrow_dir = normalize2([arrow_mm[0] as f32, -arrow_mm[1] as f32]);
    draw_end_indicator(
        ui,
        list,
        first,
        arrow_dir,
        spec.first_arrowhead,
        &spec.identifier,
        color,
    );
    draw_end_indicator(
        ui,
        list,
        last,
        arrow_dir,
        spec.second_arrowhead,
        &spec.identifier,
        color,
    );
}

fn draw_preview_cutting_line(
    ui: &imgui::Ui,
    list: &imgui::DrawListMut<'_>,
    preview: SectionLinePreview<'_>,
    color: [f32; 4],
    [minimum, maximum]: [[f32; 2]; 2],
    dimensions: [f64; 2],
) {
    let screen_pts: Vec<[f32; 2]> = preview
        .points_mm
        .iter()
        .map(|&p| screen_point(p, minimum, maximum, dimensions))
        .collect();
    for &pt in &screen_pts {
        list.add_circle(pt, 3.5, color).filled(true).build();
    }
    if screen_pts.len() < 2 {
        return;
    }
    for pair in screen_pts.windows(2) {
        list.add_line(pair[0], pair[1], color)
            .thickness(2.0)
            .build();
    }
    if preview.show_indicators {
        let a = preview.points_mm[0];
        let b = preview.points_mm[preview.points_mm.len() - 1];
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        let len = dx.hypot(dy).max(1e-6);
        let sign = if preview.reversed { -1.0 } else { 1.0 };
        let arrow_mm = [sign * (dy / len), -sign * (dx / len)];
        let arrow_dir = normalize2([arrow_mm[0] as f32, -arrow_mm[1] as f32]);
        let first = screen_pts[0];
        let last = screen_pts[screen_pts.len() - 1];
        draw_end_indicator(
            ui,
            list,
            first,
            arrow_dir,
            SectionArrowheadStyle::ByStyle,
            preview.identifier,
            color,
        );
        draw_end_indicator(
            ui,
            list,
            last,
            arrow_dir,
            SectionArrowheadStyle::ByStyle,
            preview.identifier,
            color,
        );
    }
}

fn draw_stub(
    list: &imgui::DrawListMut<'_>,
    start: [f32; 2],
    toward: [f32; 2],
    len: f32,
    color: [f32; 4],
) {
    let dir = normalize2([toward[0] - start[0], toward[1] - start[1]]);
    let end = [start[0] + dir[0] * len, start[1] + dir[1] * len];
    list.add_line(start, end, color).thickness(2.4).build();
}

fn draw_end_indicator(
    ui: &imgui::Ui,
    list: &imgui::DrawListMut<'_>,
    anchor: [f32; 2],
    dir: [f32; 2],
    style: SectionArrowheadStyle,
    identifier: &str,
    color: [f32; 4],
) {
    let stem_len = 18.0_f32;
    let tip = [anchor[0] + dir[0] * stem_len, anchor[1] + dir[1] * stem_len];
    list.add_line(anchor, tip, color).thickness(1.6).build();
    draw_arrowhead(list, tip, dir, style, color);
    let label_pos = [
        tip[0] + dir[0] * 6.0 - 4.0,
        tip[1] + dir[1] * 6.0 - ui.current_font_size() * 0.5,
    ];
    list.add_text(label_pos, color, identifier);
}

fn draw_arrowhead(
    list: &imgui::DrawListMut<'_>,
    tip: [f32; 2],
    dir: [f32; 2],
    style: SectionArrowheadStyle,
    color: [f32; 4],
) {
    let perp = [-dir[1], dir[0]];
    let len = 8.0_f32;
    let half_w = 4.0_f32;
    let left = [
        tip[0] - dir[0] * len + perp[0] * half_w,
        tip[1] - dir[1] * len + perp[1] * half_w,
    ];
    let right = [
        tip[0] - dir[0] * len - perp[0] * half_w,
        tip[1] - dir[1] * len - perp[1] * half_w,
    ];
    match style {
        SectionArrowheadStyle::ByStyle | SectionArrowheadStyle::Filled => {
            list.add_triangle(tip, left, right, color)
                .filled(true)
                .build();
        }
        SectionArrowheadStyle::Closed => {
            list.add_triangle(tip, left, right, color)
                .thickness(1.4)
                .build();
        }
        SectionArrowheadStyle::Open => {
            list.add_line(left, tip, color).thickness(1.5).build();
            list.add_line(right, tip, color).thickness(1.5).build();
        }
        SectionArrowheadStyle::Circle => {
            list.add_circle(tip, 3.5, color).thickness(1.5).build();
        }
        SectionArrowheadStyle::None => {}
    }
}

fn normalize2(v: [f32; 2]) -> [f32; 2] {
    let len = v[0].hypot(v[1]);
    if len <= 1e-6 {
        [1.0, 0.0]
    } else {
        [v[0] / len, v[1] / len]
    }
}
