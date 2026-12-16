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
        draw_guide(
            list,
            views,
            projection,
            guide,
            [minimum, maximum],
            dimensions,
        );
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
            views.iter().find(|v| v.name == guide.view_name).map(|v| {
                [
                    [v.center_x_mm - 25.0, v.center_y_mm - 15.0],
                    [v.center_x_mm + 25.0, v.center_y_mm + 15.0],
                ]
            })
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

#[derive(Default)]
pub(super) struct SheetOverlays<'a> {
    pub(super) detail_fence: Option<(
        [f64; 2],
        [f64; 2],
        oblikovati_model::drawing::DetailFenceShape,
        &'a str,
    )>,
    pub(super) section_line: Option<super::drawing_section_overlay::SectionLinePreview<'a>>,
    pub(super) break_guide: Option<BreakGuidePreview<'a>>,
    pub(super) highlighted_break: Option<(&'a str, &'a str)>,
    pub(super) break_out_preview: Option<super::break_out_dialog::BreakOutPreviewOverlay<'a>>,
    pub(super) crop_rect: Option<super::crop_view_tool::CropRectPreview>,
    pub(super) highlighted_crop: Option<&'a str>,
    pub(super) sketch_overlay: Option<super::drawing_sketch_tool::DrawingSketchOverlay<'a>>,
    pub(super) selected_view: Option<&'a str>,
    pub(super) general_dimension: Option<&'a super::drawing_dimension::GeneralDimensionTool>,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn sheet_on_list(
    ui: &imgui::Ui,
    list: &imgui::DrawListMut<'_>,
    name: &str,
    area: super::WorkspaceArea,
    drawing: &oblikovati_model::drawing::DrawingDocument,
    projection: Option<&GuiDrawingProjection>,
    paper: [f32; 4],
    overlays: SheetOverlays<'_>,
) {
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    let Ok(dimensions) = sheet.dimensions_mm() else {
        return;
    };
    let (minimum, maximum) = super::sheet_rectangle(area, dimensions);
    crate::accessibility::record_widget(
        crate::GuiAccessibleRole::StaticText,
        "Drawing Sheet Canvas",
        [minimum[0], minimum[1], maximum[0], maximum[1]],
        true,
        false,
    );
    let area_clip = [[area.left, area.top], [area.right, area.bottom]];
    list.add_rect(minimum, maximum, paper).filled(true).build();
    let (border_minimum, border_maximum) = super::drawing_view_labels::sheet_inner_bounds(
        minimum,
        maximum,
        dimensions,
        sheet.border_margins_mm(),
    );
    let zoned = sheet.border_h_zones > 0;
    if zoned {
        super::drawing_border_zones::draw(
            ui,
            list,
            sheet,
            [minimum, maximum],
            [border_minimum, border_maximum],
        );
    }
    if let Some(projection) = projection {
        super::drawing_lines::draw(
            ui,
            list,
            projection,
            area_clip,
            minimum,
            maximum,
            dimensions,
            drawing.standard_style().visible_line_mm,
        );
        super::drawing_sheet_interaction::DrawingSheetInteraction::draw_preview_decorations(
            list, projection, minimum, maximum, dimensions,
        );
    }
    super::drawing_projected_overlay::draw(
        list,
        &sheet.views,
        projection,
        overlays.selected_view,
        area_clip,
        [minimum, maximum],
        dimensions,
    );
    draw_sheet_overlays(
        ui,
        list,
        drawing,
        sheet,
        projection,
        overlays,
        [area_clip, [minimum, maximum]],
        dimensions,
    );
    if sheet.border {
        list.add_rect(border_minimum, border_maximum, super::LINE_COLOR)
            .build();
    }
    super::drawing_view_labels::draw_title_block(
        list,
        name,
        drawing,
        projection,
        paper,
        zoned,
        [border_minimum, border_maximum],
    );
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_sheet_overlays(
    ui: &imgui::Ui,
    list: &imgui::DrawListMut<'_>,
    drawing: &oblikovati_model::drawing::DrawingDocument,
    sheet: &oblikovati_model::drawing::DrawingSheetRecipe,
    projection: Option<&GuiDrawingProjection>,
    overlays: SheetOverlays<'_>,
    [area_clip, bounds]: [[[f32; 2]; 2]; 2],
    dimensions: [f64; 2],
) {
    list.with_clip_rect_intersect(area_clip[0], area_clip[1], || {
        super::drawing_detail_overlay::draw(
            ui,
            list,
            &sheet.views,
            overlays.detail_fence,
            bounds,
            dimensions,
        );
        super::drawing_section_overlay::draw(
            ui,
            list,
            &sheet.views,
            overlays.section_line,
            bounds,
            dimensions,
        );
        draw(
            list,
            &sheet.views,
            projection,
            overlays.break_guide,
            overlays.highlighted_break,
            bounds,
            dimensions,
        );
        super::drawing_crop_overlay::draw(
            list,
            projection,
            overlays.crop_rect,
            overlays.highlighted_crop,
            overlays.sketch_overlay,
            bounds,
            dimensions,
        );
        super::drawing_break_out_overlay::draw(
            list,
            projection,
            overlays.break_out_preview,
            bounds,
            dimensions,
        );
        super::drawing_slice_overlay::draw(list, projection, bounds, dimensions);
    });
    super::drawing_view_labels::draw(
        ui,
        list,
        &sheet.views,
        &sheet.annotations,
        projection,
        area_clip,
        bounds,
        dimensions,
    );
    super::drawing_markup::draw(ui, list, &sheet.annotations, projection, bounds, dimensions);
    if let Some(dim_tool) = overlays.general_dimension {
        super::drawing_dimension::draw_overlay(ui, list, drawing, dim_tool, bounds, dimensions);
    }
    list.with_clip_rect_intersect(bounds[0], bounds[1], || {
        for table in sheet.annotations.iter().filter_map(
            oblikovati_model::drawing::DrawingAnnotationDefinition::authored_table_presentation,
        ) {
            super::drawing_lines::draw_table(ui, list, &table, bounds, dimensions);
        }
    });
}
