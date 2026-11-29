// SPDX-License-Identifier: GPL-2.0-only
//! Sheet-space Break Out pointer input, profile highlight, part-view highlight, and boundary lines.
use super::break_out_dialog::{BreakOutDialog, BreakOutPreviewOverlay, BreakOutStage};
use super::drawing_lines::screen_point;
use super::drawing_sheet_hit_test::{hit_test_view, screen_to_sheet_mm};
use super::drawing_sketch_tool::DrawingSketchTool;
use crate::{GuiCommandState, GuiDrawingProjection};
use imgui::{MouseButton, Ui};
use oblikovati_model::drawing::{DrawingBaseViewDefinition, DrawingCropBoundary, DrawingDocument};
use std::f64::consts::TAU;

const PROFILE_HIGHLIGHT_BLUE: [f32; 4] = [0.10, 0.48, 0.96, 1.0];
const PART_HIGHLIGHT_BLUE: [f32; 4] = [0.12, 0.48, 0.95, 1.0];
const BREAK_OUT_BOUNDARY_COLOR: [f32; 4] = [0.18, 0.22, 0.28, 0.85];
const CIRCLE_SEGMENTS: usize = 64;

/// Handle sheet pointer input for an active Break Out workflow. Returns true if consumed.
#[allow(clippy::too_many_arguments)]
pub(super) fn handle_sheet_input(
    ui: &Ui,
    state: &GuiCommandState,
    drawing: &DrawingDocument,
    projection: Option<&GuiDrawingProjection>,
    geom: ([f32; 2], [f32; 2], [f32; 2], [f64; 2]),
    break_out: &mut BreakOutDialog,
    drawing_sketch: &mut DrawingSketchTool,
) -> bool {
    let (pointer, minimum, maximum, dimensions) = geom;
    match break_out.stage {
        BreakOutStage::Idle | BreakOutStage::AwaitViewSketch { .. } => return false,
        BreakOutStage::SelectTarget => {
            if ui.is_mouse_clicked(MouseButton::Left)
                && let Some(proj) = projection
                && let Some(view_name) =
                    hit_test_view(pointer, drawing, proj, minimum, maximum, dimensions, false)
            {
                break_out.begin_view_sketch(&view_name);
                drawing_sketch.start(state, Some(&view_name));
            }
        }
        BreakOutStage::Create { .. } | BreakOutStage::Edit { .. } => {
            if ui.is_mouse_clicked(MouseButton::Left) {
                let sheet_mm = screen_to_sheet_mm(pointer, minimum, maximum, dimensions);
                let hit = projection.and_then(|proj| {
                    hit_test_view(pointer, drawing, proj, minimum, maximum, dimensions, false)
                });
                break_out.handle_sheet_pick(hit.as_deref(), sheet_mm, state);
            }
        }
    }
    true
}

/// Draw authored Break Out boundaries and active Break Out profile / part-view highlights.
pub(super) fn draw(
    list: &imgui::DrawListMut<'_>,
    projection: Option<&GuiDrawingProjection>,
    preview: Option<BreakOutPreviewOverlay<'_>>,
    [minimum, maximum]: [[f32; 2]; 2],
    dimensions: [f64; 2],
) {
    if let Some(projection) = projection {
        for boundary in &projection.break_out_boundaries {
            for seg in boundary.polyline.windows(2) {
                let a = screen_point(seg[0], minimum, maximum, dimensions);
                let b = screen_point(seg[1], minimum, maximum, dimensions);
                list.add_line(a, b, BREAK_OUT_BOUNDARY_COLOR)
                    .thickness(1.5)
                    .build();
            }
        }
    }
    let Some(preview) = preview else {
        return;
    };
    if let (Some(projection), Some(part_view)) = (projection, preview.highlighted_part_view) {
        draw_part_view_highlight(list, projection, part_view, [minimum, maximum], dimensions);
    }
    draw_boundary_highlight(
        list,
        preview.view_center_mm,
        preview.boundary,
        [minimum, maximum],
        dimensions,
    );
}

fn draw_part_view_highlight(
    list: &imgui::DrawListMut<'_>,
    projection: &GuiDrawingProjection,
    view_name: &str,
    [minimum, maximum]: [[f32; 2]; 2],
    dimensions: [f64; 2],
) {
    for line in projection
        .lines
        .iter()
        .filter(|l| l.view_name.as_deref() == Some(view_name))
    {
        for seg in line.points.windows(2) {
            let a = screen_point(seg[0], minimum, maximum, dimensions);
            let b = screen_point(seg[1], minimum, maximum, dimensions);
            list.add_line(a, b, PART_HIGHLIGHT_BLUE)
                .thickness(3.0)
                .build();
        }
    }
    if let Some(&[bmin, bmax]) = projection.view_bounds_mm.get(view_name) {
        let top_left = screen_point([bmin[0], bmax[1]], minimum, maximum, dimensions);
        let bottom_right = screen_point([bmax[0], bmin[1]], minimum, maximum, dimensions);
        list.add_rect(top_left, bottom_right, PART_HIGHLIGHT_BLUE)
            .thickness(2.0)
            .build();
    }
}

fn draw_boundary_highlight(
    list: &imgui::DrawListMut<'_>,
    vc: [f64; 2],
    boundary: &DrawingCropBoundary,
    [minimum, maximum]: [[f32; 2]; 2],
    dimensions: [f64; 2],
) {
    match *boundary {
        DrawingCropBoundary::Rectangular { min_mm, max_mm } => {
            let a = screen_point(
                [vc[0] + min_mm[0], vc[1] + max_mm[1]],
                minimum,
                maximum,
                dimensions,
            );
            let b = screen_point(
                [vc[0] + max_mm[0], vc[1] + min_mm[1]],
                minimum,
                maximum,
                dimensions,
            );
            list.add_rect(a, b, PROFILE_HIGHLIGHT_BLUE)
                .thickness(3.0)
                .build();
        }
        DrawingCropBoundary::Circular {
            center_mm,
            radius_mm,
        } => {
            let cx = vc[0] + center_mm[0];
            let cy = vc[1] + center_mm[1];
            let mut prev = screen_point([cx + radius_mm, cy], minimum, maximum, dimensions);
            for i in 1..=CIRCLE_SEGMENTS {
                let angle = TAU * (i as f64) / (CIRCLE_SEGMENTS as f64);
                let next = screen_point(
                    [cx + radius_mm * angle.cos(), cy + radius_mm * angle.sin()],
                    minimum,
                    maximum,
                    dimensions,
                );
                list.add_line(prev, next, PROFILE_HIGHLIGHT_BLUE)
                    .thickness(3.0)
                    .build();
                prev = next;
            }
        }
    }
}

pub(super) fn format_depth(value: f64) -> String {
    format!("{value:.3}")
}

pub(super) fn parse_depth(text: &str) -> Option<f64> {
    let trimmed = text.trim().trim_end_matches("mm").trim();
    let value: f64 = trimmed.parse().ok()?;
    value.is_finite().then_some(value)
}

pub(super) fn find_view<'a>(
    state: &'a GuiCommandState,
    view_name: &str,
) -> Option<&'a DrawingBaseViewDefinition> {
    let doc_id = state.document?;
    let drawing = state.drawing_documents.get(&doc_id)?;
    drawing.sheets()[drawing.active_sheet()]
        .views
        .iter()
        .find(|v| v.name == view_name)
}

pub(super) fn is_single_part_view(state: &GuiCommandState, view_name: &str) -> bool {
    let Some(drawing) = state
        .document
        .and_then(|id| state.drawing_documents.get(&id))
    else {
        return true;
    };
    let views = &drawing.sheets()[drawing.active_sheet()].views;
    let Some(view) = views.iter().find(|v| v.name == view_name) else {
        return true;
    };
    !view
        .resolved_model_reference(views, drawing.model_reference())
        .to_ascii_lowercase()
        .ends_with(".oad")
}
