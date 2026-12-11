// SPDX-License-Identifier: GPL-2.0-only
//! Draw parent detail fences (with arrows and letter callouts), detail boundaries, and connection lines.
use super::{LINE_COLOR, drawing_lines::screen_point};
use crate::declarative::view_models::drawing::{
    GuiDetailCutoutShape as DetailCutoutShape, GuiDetailFenceShape as DetailFenceShape,
    GuiDrawingBaseViewDefinition as DrawingBaseViewDefinition,
    GuiDrawingDetailSpec as DrawingDetailSpec,
};
use oblikovati_api::types::DRAWING_VIEW_DETAIL;

const FENCE_COLOR: [f32; 4] = [0.1, 0.1, 0.14, 1.];
const PREVIEW_FENCE_COLOR: [f32; 4] = [0.1, 0.35, 0.85, 1.];

pub(super) fn draw(
    ui: &imgui::Ui,
    list: &imgui::DrawListMut<'_>,
    views: &[DrawingBaseViewDefinition],
    preview_fence: Option<([f64; 2], [f64; 2], DetailFenceShape, &str)>,
    [minimum, maximum]: [[f32; 2]; 2],
    dimensions: [f64; 2],
) {
    let px_per_mm_x = (maximum[0] - minimum[0]) / dimensions[0].max(1.) as f32;
    let px_per_mm_y = (maximum[1] - minimum[1]) / dimensions[1].max(1.) as f32;
    for view in views.iter().filter(|v| v.kind == DRAWING_VIEW_DETAIL) {
        let Some(spec) = view.detail.as_ref() else {
            continue;
        };
        let Some(parent) = view
            .parent_view
            .as_deref()
            .and_then(|name| views.iter().find(|v| v.name == name))
        else {
            continue;
        };
        let fence_center_mm = [
            parent.center_x_mm + spec.fence_center_mm[0],
            parent.center_y_mm + spec.fence_center_mm[1],
        ];
        draw_parent_fence(
            ui,
            list,
            fence_center_mm,
            spec.fence_extents_mm,
            spec.fence_shape,
            &spec.identifier,
            FENCE_COLOR,
            [minimum, maximum],
            dimensions,
            [px_per_mm_x, px_per_mm_y],
        );
        draw_detail_boundary(
            list,
            view,
            parent.scale,
            spec,
            [minimum, maximum],
            dimensions,
            [px_per_mm_x, px_per_mm_y],
        );
        if spec.cutout_shape == DetailCutoutShape::Smooth
            && spec.full_boundary
            && spec.connection_line
        {
            draw_connection_line(
                list,
                fence_center_mm,
                spec.fence_extents_mm,
                [view.center_x_mm, view.center_y_mm],
                detail_extents(view.scale, parent.scale, spec),
                [minimum, maximum],
                dimensions,
            );
        }
    }
    if let Some((center_mm, extents_mm, shape, id)) = preview_fence {
        draw_parent_fence(
            ui,
            list,
            center_mm,
            extents_mm,
            shape,
            id,
            PREVIEW_FENCE_COLOR,
            [minimum, maximum],
            dimensions,
            [px_per_mm_x, px_per_mm_y],
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_parent_fence(
    ui: &imgui::Ui,
    list: &imgui::DrawListMut<'_>,
    center_mm: [f64; 2],
    extents_mm: [f64; 2],
    shape: DetailFenceShape,
    identifier: &str,
    color: [f32; 4],
    [minimum, maximum]: [[f32; 2]; 2],
    dimensions: [f64; 2],
    [sx, sy]: [f32; 2],
) {
    let c = screen_point(center_mm, minimum, maximum, dimensions);
    let rx = (extents_mm[0] as f32 * sx).max(6.);
    let ry = (extents_mm[1] as f32 * sy).max(6.);
    match shape {
        DetailFenceShape::Circular => {
            let r = rx.max(ry);
            list.add_circle(c, r, color)
                .num_segments(48)
                .thickness(1.5)
                .build();
            draw_arrow(
                list,
                [c[0] + r + 14., c[1] - r * 0.45],
                [c[0] + r, c[1] - r * 0.25],
                color,
            );
            let label_pos = [
                c[0] + r + 16.,
                c[1] - r * 0.45 - ui.current_font_size() * 0.5,
            ];
            list.add_text(label_pos, color, identifier);
        }
        DetailFenceShape::Rectangular => {
            let p_min = [c[0] - rx, c[1] - ry];
            let p_max = [c[0] + rx, c[1] + ry];
            list.add_rect(p_min, p_max, color).thickness(1.5).build();
            draw_arrow(
                list,
                [p_max[0] + 14., p_min[1] - 6.],
                [p_max[0], p_min[1]],
                color,
            );
            let label_pos = [p_max[0] + 16., p_min[1] - 6. - ui.current_font_size() * 0.5];
            list.add_text(label_pos, color, identifier);
        }
    }
}

fn draw_detail_boundary(
    list: &imgui::DrawListMut<'_>,
    view: &DrawingBaseViewDefinition,
    parent_scale: f64,
    spec: &DrawingDetailSpec,
    [minimum, maximum]: [[f32; 2]; 2],
    dimensions: [f64; 2],
    [sx, sy]: [f32; 2],
) {
    let ext = detail_extents(view.scale, parent_scale, spec);
    let c = screen_point(
        [view.center_x_mm, view.center_y_mm],
        minimum,
        maximum,
        dimensions,
    );
    let rx = (ext[0] as f32 * sx).max(8.);
    let ry = (ext[1] as f32 * sy).max(8.);
    if spec.cutout_shape == DetailCutoutShape::Smooth && spec.full_boundary {
        match spec.fence_shape {
            DetailFenceShape::Circular => {
                list.add_circle(c, rx.max(ry), LINE_COLOR)
                    .num_segments(64)
                    .thickness(1.6)
                    .build();
            }
            DetailFenceShape::Rectangular => {
                list.add_rect([c[0] - rx, c[1] - ry], [c[0] + rx, c[1] + ry], LINE_COLOR)
                    .thickness(1.6)
                    .build();
            }
        }
    } else if spec.cutout_shape == DetailCutoutShape::Irregular {
        let r = rx.max(ry);
        let segments = 32;
        let mut pts = Vec::with_capacity(segments + 1);
        for i in 0..=segments {
            let angle = (i as f32 / segments as f32) * std::f32::consts::TAU;
            let jag = if i % 2 == 0 { 1.0 } else { 0.92 };
            pts.push([c[0] + angle.cos() * r * jag, c[1] + angle.sin() * r * jag]);
        }
        for pair in pts.windows(2) {
            list.add_line(pair[0], pair[1], LINE_COLOR)
                .thickness(1.2)
                .build();
        }
    }
}

fn draw_connection_line(
    list: &imgui::DrawListMut<'_>,
    fence_center_mm: [f64; 2],
    fence_extents_mm: [f64; 2],
    detail_center_mm: [f64; 2],
    detail_extents_mm: [f64; 2],
    [minimum, maximum]: [[f32; 2]; 2],
    dimensions: [f64; 2],
) {
    let dx = detail_center_mm[0] - fence_center_mm[0];
    let dy = detail_center_mm[1] - fence_center_mm[1];
    let dist = dx.hypot(dy);
    if dist <= 1e-4 {
        return;
    }
    let ux = dx / dist;
    let uy = dy / dist;
    let r_fence = fence_extents_mm[0].max(fence_extents_mm[1]);
    let r_detail = detail_extents_mm[0].max(detail_extents_mm[1]);
    let start_mm = [
        fence_center_mm[0] + ux * r_fence,
        fence_center_mm[1] + uy * r_fence,
    ];
    let end_mm = [
        detail_center_mm[0] - ux * r_detail,
        detail_center_mm[1] - uy * r_detail,
    ];
    let a = screen_point(start_mm, minimum, maximum, dimensions);
    let b = screen_point(end_mm, minimum, maximum, dimensions);
    list.add_line(a, b, LINE_COLOR).thickness(1.2).build();
}

fn draw_arrow(list: &imgui::DrawListMut<'_>, from: [f32; 2], tip: [f32; 2], color: [f32; 4]) {
    list.add_line(from, tip, color).thickness(1.4).build();
    let dx = tip[0] - from[0];
    let dy = tip[1] - from[1];
    let len = dx.hypot(dy).max(1.);
    let ux = dx / len;
    let uy = dy / len;
    let px = -uy;
    let py = ux;
    let head_len = 6.;
    let head_w = 3.;
    let left = [
        tip[0] - ux * head_len + px * head_w,
        tip[1] - uy * head_len + py * head_w,
    ];
    let right = [
        tip[0] - ux * head_len - px * head_w,
        tip[1] - uy * head_len - py * head_w,
    ];
    list.add_triangle(tip, left, right, color)
        .filled(true)
        .build();
}

fn detail_extents(detail_scale: f64, parent_scale: f64, spec: &DrawingDetailSpec) -> [f64; 2] {
    let ratio = if parent_scale > 0. && parent_scale.is_finite() {
        detail_scale / parent_scale
    } else {
        1.
    };
    [
        (spec.fence_extents_mm[0] * ratio).max(0.5),
        (spec.fence_extents_mm[1] * ratio).max(0.5),
    ]
}
