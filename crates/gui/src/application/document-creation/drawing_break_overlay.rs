// SPDX-License-Identifier: GPL-2.0-only
//! Sheet-space temporary break boundary guide and highlighted existing break boundaries.
use super::drawing_lines::screen_point;
use crate::GuiDrawingProjection;
use oblikovati_model::drawing::{DrawingBaseViewDefinition, DrawingBreakOrientation};

const GUIDE_COLOR: [f32; 4] = [0.10, 0.45, 0.90, 0.95];
const HIGHLIGHT_COLOR: [f32; 4] = [0.95, 0.45, 0.08, 1.0];
const GUIDE_OVERSHOOT_MM: f64 = 4.0;

/// Live first-boundary guide while picking the second break point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct BreakGuidePreview<'a> {
    pub view_name: &'a str,
    pub orientation: DrawingBreakOrientation,
    pub first_point_mm: [f64; 2],
}

/// Draw the temporary first-boundary guide and any highlighted existing break boundaries.
pub(super) fn draw(
    list: &imgui::DrawListMut<'_>,
    views: &[DrawingBaseViewDefinition],
    projection: Option<&GuiDrawingProjection>,
    guide: Option<BreakGuidePreview<'_>>,
    highlighted_break: Option<(&str, &str)>,
    [minimum, maximum]: [[f32; 2]; 2],
    dimensions: [f64; 2],
) {
    if let Some(guide) = guide {
        draw_guide(list, views, projection, guide, [minimum, maximum], dimensions);
    }
    if let (Some(projection), Some((view_name, break_name))) = (projection, highlighted_break) {
        draw_highlighted_boundaries(
            list,
            projection,
            view_name,
            break_name,
            [minimum, maximum],
            dimensions,
        );
    }
}

fn draw_guide(
    list: &imgui::DrawListMut<'_>,
    views: &[DrawingBaseViewDefinition],
    projection: Option<&GuiDrawingProjection>,
    guide: BreakGuidePreview<'_>,
    [minimum, maximum]: [[f32; 2]; 2],
    dimensions: [f64; 2],
) {
    let bounds = projection
        .and_then(|p| p.view_bounds_mm.get(guide.view_name).copied())
        .or_else(|| {
            views
                .iter()
                .find(|v| v.name == guide.view_name)
                .map(|v| [[v.center_x_mm - 25.0, v.center_y_mm - 15.0], [v.center_x_mm + 25.0, v.center_y_mm + 15.0]])
        });
    let Some([bmin, bmax]) = bounds else {
        return;
    };
    let (p0, p1) = match guide.orientation {
        DrawingBreakOrientation::Horizontal => (
            [guide.first_point_mm[0], bmin[1] - GUIDE_OVERSHOOT_MM],
            [guide.first_point_mm[0], bmax[1] + GUIDE_OVERSHOOT_MM],
        ),
        DrawingBreakOrientation::Vertical => (
            [bmin[0] - GUIDE_OVERSHOOT_MM, guide.first_point_mm[1]],
            [bmax[0] + GUIDE_OVERSHOOT_MM, guide.first_point_mm[1]],
        ),
    };
    let a = screen_point(p0, minimum, maximum, dimensions);
    let b = screen_point(p1, minimum, maximum, dimensions);
    draw_dashed_guide(list, a, b, GUIDE_COLOR, 2.0);
}

fn draw_highlighted_boundaries(
    list: &imgui::DrawListMut<'_>,
    projection: &GuiDrawingProjection,
    view_name: &str,
    break_name: &str,
    [minimum, maximum]: [[f32; 2]; 2],
    dimensions: [f64; 2],
) {
    for boundary in projection
        .break_boundaries
        .iter()
        .filter(|b| b.view_name == view_name && b.break_name == break_name)
    {
        for polyline in &boundary.polylines {
            for seg in polyline.windows(2) {
                let a = screen_point(seg[0], minimum, maximum, dimensions);
                let b = screen_point(seg[1], minimum, maximum, dimensions);
                list.add_line(a, b, HIGHLIGHT_COLOR).thickness(3.2).build();
            }
        }
    }
}

fn draw_dashed_guide(
    list: &imgui::DrawListMut<'_>,
    a: [f32; 2],
    b: [f32; 2],
    color: [f32; 4],
    thickness: f32,
) {
    let delta = [b[0] - a[0], b[1] - a[1]];
    let len = delta[0].hypot(delta[1]);
    if len <= f32::EPSILON {
        return;
    }
    let mut start = 0.0;
    while start < len {
        let end = (start + 7.0).min(len);
        let pt = |t: f32| [a[0] + delta[0] * t / len, a[1] + delta[1] * t / len];
        list.add_line(pt(start), pt(end), color)
            .thickness(thickness)
            .build();
        start += 11.0;
    }
}
