// SPDX-License-Identifier: GPL-2.0-only
//! Sheet coordinate conversion and hit testing for drawing views, detail fences, and parent edges.
use super::auxiliary_view_dialog::{AuxiliaryStage, AuxiliaryViewDialog};
use super::drawing_lines::screen_point;
use crate::declarative::view_models::drawing::{
    GuiDetailFenceShape as DetailFenceShape, GuiDrawingDocument as DrawingDocument,
};
use crate::{GuiCommandState, GuiDrawingProjection, GuiShellAction};
use imgui::{MouseButton, Ui};
use oblikovati_api::types::{DRAWING_VIEW_BASE, DRAWING_VIEW_DETAIL, DRAWING_VIEW_SECTION};

pub(super) fn handle_auxiliary_sheet_input(
    ui: &Ui,
    state: &GuiCommandState,
    drawing: &DrawingDocument,
    projection: Option<&GuiDrawingProjection>,
    geom: ([f32; 2], [f32; 2], [f32; 2], [f64; 2]),
    auxiliary_view: &mut AuxiliaryViewDialog,
    actions: &mut Vec<GuiShellAction>,
) {
    let (pointer, minimum, maximum, dimensions) = geom;
    match auxiliary_view.stage().clone() {
        AuxiliaryStage::SelectParent => {
            if ui.is_mouse_clicked(MouseButton::Left)
                && let Some(projection) = projection
                && let Some(name) = hit_test_view(
                    pointer, drawing, projection, minimum, maximum, dimensions, false,
                )
            {
                auxiliary_view.select_parent(state, name);
            }
        }
        AuxiliaryStage::SelectEdge { parent_view } => {
            if ui.is_mouse_clicked(MouseButton::Left)
                && let Some(projection) = projection
                && let Some([start, end]) = pick_parent_straight_edge(
                    pointer,
                    &parent_view,
                    projection,
                    minimum,
                    maximum,
                    dimensions,
                )
            {
                auxiliary_view.select_edge(state, start, end);
            }
        }
        AuxiliaryStage::PlaceLocation { .. } => {
            let sheet_mm = screen_to_sheet_mm(pointer, minimum, maximum, dimensions);
            if ui.is_mouse_clicked(MouseButton::Left) {
                auxiliary_view.place_at(sheet_mm, state, actions);
            } else {
                auxiliary_view.update_hover_location(sheet_mm);
            }
        }
        AuxiliaryStage::Inactive => {}
    }
}

pub(super) fn screen_to_sheet_mm(
    pointer: [f32; 2],
    minimum: [f32; 2],
    maximum: [f32; 2],
    dimensions: [f64; 2],
) -> [f64; 2] {
    let u = f64::from((pointer[0] - minimum[0]) / (maximum[0] - minimum[0]).max(1.));
    let v = f64::from((maximum[1] - pointer[1]) / (maximum[1] - minimum[1]).max(1.));
    [u * dimensions[0], v * dimensions[1]]
}

fn parent_view<'a>(
    sheet: &'a crate::declarative::view_models::drawing::GuiDrawingSheetRecipe,
    view: &crate::declarative::view_models::drawing::GuiDrawingBaseViewDefinition,
) -> Option<&'a crate::declarative::view_models::drawing::GuiDrawingBaseViewDefinition> {
    view.parent_view
        .as_deref()
        .and_then(|name| sheet.views.iter().find(|v| v.name == name))
}

fn update_best(best: &mut Option<(f32, String)>, dist: f32, name: &str) {
    if best.as_ref().is_none_or(|(d, _)| dist < *d) {
        *best = Some((dist, name.to_owned()));
    }
}

pub(super) fn hit_test_detail_fence(
    pointer: [f32; 2],
    drawing: &DrawingDocument,
    minimum: [f32; 2],
    maximum: [f32; 2],
    dimensions: [f64; 2],
) -> Option<String> {
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    let sx = (maximum[0] - minimum[0]) / dimensions[0].max(1.) as f32;
    let sy = (maximum[1] - minimum[1]) / dimensions[1].max(1.) as f32;
    for view in sheet.views.iter().rev() {
        if view.kind != DRAWING_VIEW_DETAIL {
            continue;
        }
        let (Some(spec), Some(parent)) = (view.detail.as_ref(), parent_view(sheet, view)) else {
            continue;
        };
        let fence_mm = [
            parent.center_x_mm + spec.fence_center_mm[0],
            parent.center_y_mm + spec.fence_center_mm[1],
        ];
        let c = screen_point(fence_mm, minimum, maximum, dimensions);
        let rx = (spec.fence_extents_mm[0] as f32 * sx).max(8.) + 10.;
        let ry = (spec.fence_extents_mm[1] as f32 * sy).max(8.) + 10.;
        let hit = match spec.fence_shape {
            DetailFenceShape::Circular => {
                (pointer[0] - c[0]).hypot(pointer[1] - c[1]) <= rx.max(ry)
            }
            DetailFenceShape::Rectangular => {
                (pointer[0] - c[0]).abs() <= rx && (pointer[1] - c[1]).abs() <= ry
            }
        };
        if hit {
            return Some(view.name.clone());
        }
    }
    None
}

pub(super) fn hit_test_section_line(
    pointer: [f32; 2],
    drawing: &DrawingDocument,
    minimum: [f32; 2],
    maximum: [f32; 2],
    dimensions: [f64; 2],
) -> Option<String> {
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    let mut best: Option<(f32, String)> = None;
    for view in sheet.views.iter().rev() {
        if view.kind != DRAWING_VIEW_SECTION {
            continue;
        }
        let (Some(spec), Some(parent)) = (view.section.as_ref(), parent_view(sheet, view)) else {
            continue;
        };
        let screen_pts: Vec<[f32; 2]> = spec
            .line_points_mm
            .iter()
            .map(|p| {
                screen_point(
                    [parent.center_x_mm + p[0], parent.center_y_mm + p[1]],
                    minimum,
                    maximum,
                    dimensions,
                )
            })
            .collect();
        for pair in screen_pts.windows(2) {
            let dist = point_to_segment_distance(pointer, pair[0], pair[1]);
            if dist <= 18.0 {
                update_best(&mut best, dist, &view.name);
            }
        }
    }
    best.map(|(_, name)| name)
}

pub(super) fn hit_test_view(
    pointer: [f32; 2],
    drawing: &DrawingDocument,
    projection: &GuiDrawingProjection,
    minimum: [f32; 2],
    maximum: [f32; 2],
    dimensions: [f64; 2],
    base_only: bool,
) -> Option<String> {
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    let pad = 20.;
    let mut best: Option<(f32, String)> = None;
    for view in sheet.views.iter().rev() {
        if base_only && view.kind != DRAWING_VIEW_BASE {
            continue;
        }
        let Some([bmin, bmax]) = projection.view_bounds_mm.get(&view.name) else {
            continue;
        };
        let top_left = screen_point([bmin[0], bmax[1]], minimum, maximum, dimensions);
        let bottom_right = screen_point([bmax[0], bmin[1]], minimum, maximum, dimensions);
        if pointer[0] >= top_left[0] - pad
            && pointer[0] <= bottom_right[0] + pad
            && pointer[1] >= top_left[1] - pad
            && pointer[1] <= bottom_right[1] + pad
        {
            let cx = 0.5 * (top_left[0] + bottom_right[0]);
            let cy = 0.5 * (top_left[1] + bottom_right[1]);
            update_best(
                &mut best,
                (pointer[0] - cx).hypot(pointer[1] - cy),
                &view.name,
            );
        }
    }
    best.map(|(_, name)| name)
}

pub(super) fn pick_parent_straight_edge(
    pointer: [f32; 2],
    parent_view: &str,
    projection: &GuiDrawingProjection,
    minimum: [f32; 2],
    maximum: [f32; 2],
    dimensions: [f64; 2],
) -> Option<[[f64; 2]; 2]> {
    let mut best: Option<(f32, [[f64; 2]; 2])> = None;
    for line in &projection.lines {
        if line.hidden || line.preview || line.view_name.as_deref() != Some(parent_view) {
            continue;
        }
        for pair in line.points.windows(2) {
            let len_mm = (pair[1][0] - pair[0][0]).hypot(pair[1][1] - pair[0][1]);
            if len_mm < 1e-3 {
                continue;
            }
            let a = screen_point(pair[0], minimum, maximum, dimensions);
            let b = screen_point(pair[1], minimum, maximum, dimensions);
            let dist = point_to_segment_distance(pointer, a, b);
            if best.as_ref().is_none_or(|(d, _)| dist < *d) {
                best = Some((dist, [pair[0], pair[1]]));
            }
        }
    }
    best.filter(|(dist, _)| *dist <= 28.).map(|(_, seg)| seg)
}

fn point_to_segment_distance(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let len_sq = dx * dx + dy * dy;
    if len_sq <= 1e-6 {
        return (p[0] - a[0]).hypot(p[1] - a[1]);
    }
    let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / len_sq).clamp(0., 1.);
    (p[0] - (a[0] + t * dx)).hypot(p[1] - (a[1] + t * dy))
}
