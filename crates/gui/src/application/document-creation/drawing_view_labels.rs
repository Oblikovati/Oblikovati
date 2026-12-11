// SPDX-License-Identifier: GPL-2.0-only
use super::{LINE_COLOR, drawing_lines::screen_point};
use crate::GuiDrawingProjection;
use crate::declarative::view_models::drawing::{
    CENTERLINE_OVERSHOOT_MM, GuiDrawingAnnotationDefinition as DrawingAnnotationDefinition,
    GuiDrawingBaseViewDefinition as DrawingBaseViewDefinition,
};

#[allow(clippy::too_many_arguments)]
pub(super) fn draw(
    ui: &imgui::Ui,
    list: &imgui::DrawListMut<'_>,
    views: &[DrawingBaseViewDefinition],
    annotations: &[DrawingAnnotationDefinition],
    projection: Option<&GuiDrawingProjection>,
    clip: [[f32; 2]; 2],
    [minimum, maximum]: [[f32; 2]; 2],
    dimensions: [f64; 2],
) {
    list.with_clip_rect_intersect(clip[0], clip[1], || {
        for view in views {
            let label = view.label();
            let bottom = projection
                .and_then(|projection| projection.view_bounds_mm.get(&view.name))
                .map(|bounds| label_bottom(bounds[0][1], &view.name, annotations))
                .unwrap_or(view.center_y_mm);
            let [anchor_x, anchor_y] =
                screen_point([view.center_x_mm, bottom], minimum, maximum, dimensions);
            let mut next_overlay_y = anchor_y + 4.;
            if !label.is_empty() {
                let [width, height] = ui.calc_text_size(&label);
                let position = view.label_position_mm();
                let origin = if position == [0., 0.] {
                    let max_x = (clip[1][0] - width - 4.).max(clip[0][0] + 4.);
                    [
                        (anchor_x - width * 0.5).clamp(clip[0][0] + 4., max_x),
                        anchor_y + 4.,
                    ]
                } else {
                    let [x, y] = screen_point(position, minimum, maximum, dimensions);
                    [x - width * 0.5, y - height * 0.5]
                };
                if origin.iter().all(|coordinate| coordinate.is_finite()) {
                    list.add_text(origin, LINE_COLOR, &label);
                    next_overlay_y = origin[1] + height + 2.;
                }
            }
            for overlay in &view.overlays {
                let ov_label = overlay.rendered_label();
                if ov_label.is_empty() {
                    continue;
                }
                let [width, height] = ui.calc_text_size(&ov_label);
                let max_x = (clip[1][0] - width - 4.).max(clip[0][0] + 4.);
                let origin = [
                    (anchor_x - width * 0.5).clamp(clip[0][0] + 4., max_x),
                    next_overlay_y,
                ];
                if origin.iter().all(|coordinate| coordinate.is_finite()) {
                    list.add_text(origin, LINE_COLOR, &ov_label);
                    next_overlay_y += height + 2.;
                }
            }
        }
    });
}

fn label_bottom(bottom: f64, name: &str, annotations: &[DrawingAnnotationDefinition]) -> f64 {
    if annotations.iter().any(|annotation| {
        matches!(annotation, DrawingAnnotationDefinition::Centerlines { view_name, .. } if view_name == name)
    }) {
        bottom - CENTERLINE_OVERSHOOT_MM
    } else {
        bottom
    }
}

const TITLE_BLOCK_SIZE: [f32; 2] = [280., 70.];

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_title_block(
    list: &imgui::DrawListMut<'_>,
    name: &str,
    drawing: &crate::declarative::view_models::drawing::GuiDrawingDocument,
    projection: Option<&GuiDrawingProjection>,
    paper: [f32; 4],
    zoned: bool,
    [border_minimum, border_maximum]: [[f32; 2]; 2],
) {
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    if sheet.title_block.is_empty() {
        return;
    }
    let (title_minimum, title_maximum) =
        title_bounds(border_minimum, border_maximum, sheet.title_block_at);
    if zoned {
        list.add_rect(title_minimum, title_maximum, paper)
            .filled(true)
            .build();
    }
    list.add_rect(title_minimum, title_maximum, LINE_COLOR)
        .build();
    let divider = (title_minimum[1] + title_maximum[1]) * 0.5;
    list.add_line(
        [title_minimum[0], divider],
        [title_maximum[0], divider],
        LINE_COLOR,
    )
    .build();
    let inset = title_minimum[0] + 8.;
    list.add_text(
        [inset, title_minimum[1] + 10.],
        LINE_COLOR,
        format!("Title: {name}"),
    );
    let size_text = format!("Size {}", sheet.display_size_label());
    let size_x = (title_maximum[0] - (size_text.len() as f32 * 7.2) - 8.).max(inset + 120.);
    list.add_text([size_x, title_minimum[1] + 10.], LINE_COLOR, size_text);
    let active_scale = projection
        .and_then(|proj| proj.preview_scale)
        .or_else(|| {
            sheet
                .views
                .iter()
                .rfind(|v| v.kind == oblikovati_api::types::DRAWING_VIEW_BASE)
                .map(|v| v.scale)
        })
        .unwrap_or(1.0);
    let scale_label = crate::declarative::view_models::drawing::format_scale(active_scale);
    let sheet_count = drawing.sheet_count_label(drawing.active_sheet());
    list.add_text(
        [inset, divider + 10.],
        LINE_COLOR,
        format!("Scale {scale_label}   {sheet_count}"),
    );
}

pub(super) fn title_bounds(
    minimum: [f32; 2],
    maximum: [f32; 2],
    location: oblikovati_api::types::TitleBlockLocation,
) -> ([f32; 2], [f32; 2]) {
    use oblikovati_api::types::{
        BOTTOM_LEFT_TITLE_BLOCK, TOP_LEFT_TITLE_BLOCK, TOP_RIGHT_TITLE_BLOCK,
    };
    let width = TITLE_BLOCK_SIZE[0].min(maximum[0] - minimum[0]);
    let height = TITLE_BLOCK_SIZE[1].min(maximum[1] - minimum[1]);
    let left = matches!(location, BOTTOM_LEFT_TITLE_BLOCK | TOP_LEFT_TITLE_BLOCK);
    let top = matches!(location, TOP_LEFT_TITLE_BLOCK | TOP_RIGHT_TITLE_BLOCK);
    let x = if left { minimum[0] } else { maximum[0] - width };
    let y = if top { minimum[1] } else { maximum[1] - height };
    ([x, y], [x + width, y + height])
}

pub(super) fn sheet_inner_bounds(
    minimum: [f32; 2],
    maximum: [f32; 2],
    dimensions: [f64; 2],
    margins: Option<[f64; 4]>,
) -> ([f32; 2], [f32; 2]) {
    let Some([left, right, top, bottom]) = margins else {
        return (minimum, maximum);
    };
    let sx = f64::from(maximum[0] - minimum[0]) / dimensions[0];
    let sy = f64::from(maximum[1] - minimum[1]) / dimensions[1];
    (
        [
            minimum[0] + (left * sx) as f32,
            minimum[1] + (top * sy) as f32,
        ],
        [
            maximum[0] - (right * sx) as f32,
            maximum[1] - (bottom * sy) as f32,
        ],
    )
}
