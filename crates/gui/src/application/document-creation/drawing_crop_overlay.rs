// SPDX-License-Identifier: GPL-2.0-only
//! Sheet-space crop boundary overlays, green browser highlight, and active view-sketch geometry.
use super::crop_view_tool::{CropRectPreview, CropStage, CropViewTool};
use super::drawing_lines::screen_point;
use super::drawing_sheet_hit_test::{hit_test_view, screen_to_sheet_mm};
use super::drawing_sketch_tool::{
    DrawingSketchDrawMode, DrawingSketchOverlay, DrawingSketchStage, DrawingSketchTool,
};
use crate::declarative::view_models::drawing::{
    GuiDrawingDocument as DrawingDocument, GuiDrawingViewSketchEntity as DrawingViewSketchEntity,
};
use crate::{GuiCommandState, GuiDrawingProjection, GuiShellAction};
use imgui::{MouseButton, Ui};
use std::f64::consts::TAU;

const CROP_GUIDE_COLOR: [f32; 4] = [0.10, 0.45, 0.90, 0.95];
const CROP_HIGHLIGHT_GREEN: [f32; 4] = [0.08, 0.72, 0.22, 1.0];
const CROP_CUT_LINE_COLOR: [f32; 4] = [0.22, 0.24, 0.28, 0.75];
const SKETCH_ENTITY_COLOR: [f32; 4] = [0.08, 0.56, 0.26, 1.0];
const SKETCH_PREVIEW_COLOR: [f32; 4] = [0.10, 0.45, 0.90, 0.85];
const CIRCLE_SEGMENTS: usize = 64;

/// Handle sheet pointer input for active Crop or Drawing Sketch tools. Returns true if consumed.
#[allow(clippy::too_many_arguments)]
pub(super) fn handle_sheet_input(
    ui: &Ui,
    state: &GuiCommandState,
    drawing: &DrawingDocument,
    projection: Option<&GuiDrawingProjection>,
    geom: ([f32; 2], [f32; 2], [f32; 2], [f64; 2]),
    crop_view: &mut CropViewTool,
    drawing_sketch: &mut DrawingSketchTool,
    actions: &mut Vec<GuiShellAction>,
) -> bool {
    let (pointer, minimum, maximum, dimensions) = geom;
    if crop_view.is_active() {
        match crop_view.stage {
            CropStage::SelectTarget => {
                if ui.is_mouse_clicked(MouseButton::Left)
                    && let Some(proj) = projection
                    && let Some(view_name) =
                        hit_test_view(pointer, drawing, proj, minimum, maximum, dimensions, false)
                {
                    crop_view.select_view(&view_name);
                }
            }
            CropStage::PickFirstCorner { .. } | CropStage::PickSecondCorner { .. } => {
                let sheet_mm = screen_to_sheet_mm(pointer, minimum, maximum, dimensions);
                if ui.is_mouse_clicked(MouseButton::Left) {
                    crop_view.handle_sheet_click(sheet_mm, state, actions);
                } else {
                    crop_view.update_hover(sheet_mm);
                }
            }
            CropStage::Idle => {}
        }
        return true;
    }
    if drawing_sketch.is_active() {
        match drawing_sketch.stage {
            DrawingSketchStage::SelectView => {
                if ui.is_mouse_clicked(MouseButton::Left)
                    && let Some(proj) = projection
                    && let Some(view_name) =
                        hit_test_view(pointer, drawing, proj, minimum, maximum, dimensions, false)
                {
                    drawing_sketch.select_view(&view_name);
                }
            }
            DrawingSketchStage::Editing { .. } => {
                let sheet_mm = screen_to_sheet_mm(pointer, minimum, maximum, dimensions);
                if ui.is_mouse_clicked(MouseButton::Left) {
                    drawing_sketch.handle_sheet_click(sheet_mm, state);
                } else {
                    drawing_sketch.update_hover(sheet_mm);
                }
            }
            DrawingSketchStage::Idle => {}
        }
        return true;
    }
    false
}

/// Draw crop boundaries, green crop highlight, rubber-band crop rectangle, and active sketch curves.
pub(super) fn draw(
    list: &imgui::DrawListMut<'_>,
    projection: Option<&GuiDrawingProjection>,
    crop_preview: Option<CropRectPreview>,
    highlighted_crop: Option<&str>,
    sketch_overlay: Option<DrawingSketchOverlay<'_>>,
    [minimum, maximum]: [[f32; 2]; 2],
    dimensions: [f64; 2],
) {
    if let Some(projection) = projection {
        for boundary in &projection.crop_boundaries {
            let is_highlighted = highlighted_crop == Some(boundary.view_name.as_str());
            if !is_highlighted && !boundary.display_cut_lines {
                continue;
            }
            let (color, thickness) = if is_highlighted {
                (CROP_HIGHLIGHT_GREEN, 3.0)
            } else {
                (CROP_CUT_LINE_COLOR, 1.2)
            };
            for seg in boundary.polyline.windows(2) {
                let a = screen_point(seg[0], minimum, maximum, dimensions);
                let b = screen_point(seg[1], minimum, maximum, dimensions);
                list.add_line(a, b, color).thickness(thickness).build();
            }
        }
    }
    if let Some(preview) = crop_preview {
        let p0 = preview.first_corner_mm;
        let p1 = preview.second_corner_mm;
        let a = screen_point(
            [p0[0].min(p1[0]), p0[1].max(p1[1])],
            minimum,
            maximum,
            dimensions,
        );
        let b = screen_point(
            [p0[0].max(p1[0]), p0[1].min(p1[1])],
            minimum,
            maximum,
            dimensions,
        );
        list.add_rect(a, b, CROP_GUIDE_COLOR).thickness(2.0).build();
    }
    if let Some(sketch) = sketch_overlay {
        draw_view_sketch(list, sketch, [minimum, maximum], dimensions);
    }
}

fn draw_view_sketch(
    list: &imgui::DrawListMut<'_>,
    sketch: DrawingSketchOverlay<'_>,
    [minimum, maximum]: [[f32; 2]; 2],
    dimensions: [f64; 2],
) {
    let vc = sketch.view_center_mm;
    for entity in sketch.entities {
        match *entity {
            DrawingViewSketchEntity::Line { start_mm, end_mm } => {
                let a = screen_point(
                    [vc[0] + start_mm[0], vc[1] + start_mm[1]],
                    minimum,
                    maximum,
                    dimensions,
                );
                let b = screen_point(
                    [vc[0] + end_mm[0], vc[1] + end_mm[1]],
                    minimum,
                    maximum,
                    dimensions,
                );
                list.add_line(a, b, SKETCH_ENTITY_COLOR)
                    .thickness(2.0)
                    .build();
            }
            DrawingViewSketchEntity::Circle {
                center_mm,
                radius_mm,
            } => {
                draw_circle_mm(
                    list,
                    [vc[0] + center_mm[0], vc[1] + center_mm[1]],
                    radius_mm,
                    SKETCH_ENTITY_COLOR,
                    2.2,
                    [minimum, maximum],
                    dimensions,
                );
            }
            DrawingViewSketchEntity::Rectangle { min_mm, max_mm } => {
                draw_view_rect_mm(
                    list,
                    vc,
                    min_mm,
                    max_mm,
                    SKETCH_ENTITY_COLOR,
                    2.0,
                    [minimum, maximum],
                    dimensions,
                );
            }
        }
    }
    if let (Some(anchor), Some(hover)) = (sketch.anchor_mm, sketch.hover_mm) {
        match sketch.mode {
            DrawingSketchDrawMode::Line => {
                let a = screen_point(
                    [vc[0] + anchor[0], vc[1] + anchor[1]],
                    minimum,
                    maximum,
                    dimensions,
                );
                let b = screen_point(
                    [vc[0] + hover[0], vc[1] + hover[1]],
                    minimum,
                    maximum,
                    dimensions,
                );
                list.add_line(a, b, SKETCH_PREVIEW_COLOR)
                    .thickness(1.8)
                    .build();
            }
            DrawingSketchDrawMode::Circle => {
                let r = (hover[0] - anchor[0]).hypot(hover[1] - anchor[1]);
                if r >= 0.5 {
                    draw_circle_mm(
                        list,
                        [vc[0] + anchor[0], vc[1] + anchor[1]],
                        r,
                        SKETCH_PREVIEW_COLOR,
                        1.8,
                        [minimum, maximum],
                        dimensions,
                    );
                }
            }
            DrawingSketchDrawMode::Select => {}
        }
    }
}

fn draw_circle_mm(
    list: &imgui::DrawListMut<'_>,
    center_mm: [f64; 2],
    radius_mm: f64,
    color: [f32; 4],
    thickness: f32,
    [minimum, maximum]: [[f32; 2]; 2],
    dimensions: [f64; 2],
) {
    let mut prev = screen_point(
        [center_mm[0] + radius_mm, center_mm[1]],
        minimum,
        maximum,
        dimensions,
    );
    for i in 1..=CIRCLE_SEGMENTS {
        let angle = TAU * (i as f64) / (CIRCLE_SEGMENTS as f64);
        let next = screen_point(
            [
                center_mm[0] + radius_mm * angle.cos(),
                center_mm[1] + radius_mm * angle.sin(),
            ],
            minimum,
            maximum,
            dimensions,
        );
        list.add_line(prev, next, color)
            .thickness(thickness)
            .build();
        prev = next;
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_view_rect_mm(
    list: &imgui::DrawListMut<'_>,
    vc: [f64; 2],
    min_mm: [f64; 2],
    max_mm: [f64; 2],
    color: [f32; 4],
    thickness: f32,
    [minimum, maximum]: [[f32; 2]; 2],
    dimensions: [f64; 2],
) {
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
    list.add_rect(a, b, color).thickness(thickness).build();
}
