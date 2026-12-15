// SPDX-License-Identifier: GPL-2.0-only
//! Projected-view overlays: staged preview boundaries, selected-view outline, and broken-alignment indicators.
use super::drawing_lines::screen_point;
use crate::GuiDrawingProjection;
use crate::declarative::view_models::drawing::GuiDrawingBaseViewDefinition as DrawingBaseViewDefinition;
use oblikovati_api::types::DRAWING_VIEW_PROJECTED;

const STAGED_BOUNDARY_COLOR: [f32; 4] = [0.12, 0.56, 0.24, 1.];
const SELECTED_OUTLINE_COLOR: [f32; 4] = [0.16, 0.48, 0.88, 0.9];
const INDICATOR_COLOR: [f32; 4] = [0.1, 0.1, 0.12, 1.];

#[allow(clippy::too_many_arguments)]
pub(super) fn draw(
    list: &imgui::DrawListMut<'_>,
    views: &[DrawingBaseViewDefinition],
    projection: Option<&GuiDrawingProjection>,
    selected_view: Option<&str>,
    area_clip: [[f32; 2]; 2],
    [minimum, maximum]: [[f32; 2]; 2],
    dimensions: [f64; 2],
) {
    let Some(projection) = projection else {
        return;
    };
    list.with_clip_rect_intersect(area_clip[0], area_clip[1], || {
        for &[bmin, bmax] in &projection.staged_preview_bounds_mm {
            let tl = screen_point([bmin[0], bmax[1]], minimum, maximum, dimensions);
            let br = screen_point([bmax[0], bmin[1]], minimum, maximum, dimensions);
            let pad = 6.;
            draw_dashed_rect(
                list,
                [tl[0] - pad, tl[1] - pad],
                [br[0] + pad, br[1] + pad],
                STAGED_BOUNDARY_COLOR,
                2.0,
            );
        }
        if let Some(selected) = selected_view
            && let Some(&[bmin, bmax]) = projection.view_bounds_mm.get(selected)
        {
            let tl = screen_point([bmin[0], bmax[1]], minimum, maximum, dimensions);
            let br = screen_point([bmax[0], bmin[1]], minimum, maximum, dimensions);
            let pad = 5.;
            draw_dashed_rect(
                list,
                [tl[0] - pad, tl[1] - pad],
                [br[0] + pad, br[1] + pad],
                SELECTED_OUTLINE_COLOR,
                1.5,
            );
        }
        for view in views {
            if view.kind != DRAWING_VIEW_PROJECTED || !view.alignment_broken {
                continue;
            }
            let Some(parent_name) = view.parent_view.as_deref() else {
                continue;
            };
            let Some(&[pmin, pmax]) = projection.view_bounds_mm.get(parent_name) else {
                continue;
            };
            let callout = view.alignment_callout.as_deref().unwrap_or("A");
            draw_broken_alignment_indicator(
                list,
                [pmin, pmax],
                callout,
                [minimum, maximum],
                dimensions,
            );
        }
    });
}

fn draw_broken_alignment_indicator(
    list: &imgui::DrawListMut<'_>,
    [pmin, pmax]: [[f64; 2]; 2],
    callout: &str,
    [minimum, maximum]: [[f32; 2]; 2],
    dimensions: [f64; 2],
) {
    let tl = screen_point([pmin[0], pmax[1]], minimum, maximum, dimensions);
    let tr = screen_point([pmax[0], pmax[1]], minimum, maximum, dimensions);
    let y = tl[1] - 12.;
    let x0 = tl[0] - 8.;
    let x1 = tr[0] + 8.;
    list.add_line([x0, y], [x1, y], INDICATOR_COLOR)
        .thickness(1.5)
        .build();
    for x in [x0, x1] {
        list.add_line([x, y], [x, y - 14.], INDICATOR_COLOR)
            .thickness(1.5)
            .build();
        list.add_triangle(
            [x, y - 18.],
            [x - 4., y - 11.],
            [x + 4., y - 11.],
            INDICATOR_COLOR,
        )
        .filled(true)
        .build();
        list.add_text([x - 4., y - 32.], INDICATOR_COLOR, callout);
    }
}

fn draw_dashed_rect(
    list: &imgui::DrawListMut<'_>,
    min: [f32; 2],
    max: [f32; 2],
    color: [f32; 4],
    thickness: f32,
) {
    let corners = [
        [min[0], min[1]],
        [max[0], min[1]],
        [max[0], max[1]],
        [min[0], max[1]],
    ];
    for edge in 0..4 {
        let a = corners[edge];
        let b = corners[(edge + 1) % 4];
        draw_dashed_segment(list, a, b, color, thickness);
    }
}

fn draw_dashed_segment(
    list: &imgui::DrawListMut<'_>,
    a: [f32; 2],
    b: [f32; 2],
    color: [f32; 4],
    thickness: f32,
) {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let len = dx.hypot(dy);
    if len <= 1e-3 {
        return;
    }
    let mut start = 0.;
    while start < len {
        let end = (start + 6.).min(len);
        let p0 = [a[0] + dx * start / len, a[1] + dy * start / len];
        let p1 = [a[0] + dx * end / len, a[1] + dy * end / len];
        list.add_line(p0, p1, color).thickness(thickness).build();
        start += 10.;
    }
}
