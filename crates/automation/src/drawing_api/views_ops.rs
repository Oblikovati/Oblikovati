// SPDX-License-Identifier: GPL-2.0-only
//! Pure builders and argument parsers for extended `drawingViews.*` handlers.
use super::api_error;
use oblikovati_api::{
    Error,
    types::{
        BASE_VIEW_FRONT, DRAWING_VIEW_BREAK, DRAWING_VIEW_BREAKOUT, DRAWING_VIEW_DRAFT,
        DRAWING_VIEW_SLICE, FROM_BASE_VIEW_STYLE, HIDDEN_LINE_VIEW_STYLE,
    },
    wire::{
        AddAuxiliaryViewArgs, AddBreakViewArgs, AddBreakoutViewArgs, AddDetailViewArgs,
        AddDraftViewArgs, AddProjectedViewArgs, AddSectionViewArgs, AddSliceViewArgs,
        AddViewCropArgs,
    },
};
use oblikovati_model::drawing::{
    DEFAULT_CROP_NAME, DEFAULT_SECTION_DEPTH_MM, DetailCutoutShape, DetailFenceShape,
    DrawingBaseViewDefinition, DrawingCropBoundary, DrawingCropSpec, DrawingDetailSpec,
    DrawingDocument, DrawingSectionSpec, ProjectedDirection, SectionArrowheadStyle,
    SectionCutEdges, SectionDepthMode, SectionMethod, auxiliary_frame_from_parent_edge,
    next_detail_identifier, next_section_identifier, projected_orientation,
};

pub(super) fn build_projected(
    drawing: &DrawingDocument,
    args: &AddProjectedViewArgs,
) -> Result<DrawingBaseViewDefinition, Error> {
    let parent = find_view(drawing, &args.base_view)?;
    let dir = parse_projection_direction(&args.direction)?;
    let orient = projected_orientation(parent.orientation, dir, drawing.recipe().standard);
    let name = next_view_name(drawing, &args.name);
    let mut view = DrawingBaseViewDefinition::new_projected(
        &name,
        &parent.name,
        orient,
        parent.scale,
        [args.center_xmm, args.center_ymm],
    )
    .map_err(api_error)?;
    view.projected_direction = Some(args.direction.clone());
    Ok(view)
}

pub(super) fn build_auxiliary(
    drawing: &DrawingDocument,
    args: &AddAuxiliaryViewArgs,
) -> Result<DrawingBaseViewDefinition, Error> {
    let parent = find_view(drawing, &args.parent_view)?;
    let rad = args.fold_angle_deg.to_radians();
    let edge_dir = [rad.cos(), rad.sin()];
    let frame =
        auxiliary_frame_from_parent_edge(parent.orientation, edge_dir, 1.0).map_err(api_error)?;
    let name = next_view_name(drawing, &args.name);
    let mut view = DrawingBaseViewDefinition::new_auxiliary(
        &name,
        &parent.name,
        parent.orientation,
        frame,
        parent.scale,
        [args.center_xmm, args.center_ymm],
    )
    .map_err(api_error)?;
    view.fold_angle_deg = args.fold_angle_deg;
    Ok(view)
}

pub(super) fn build_section(
    drawing: &DrawingDocument,
    args: &AddSectionViewArgs,
) -> Result<DrawingBaseViewDefinition, Error> {
    let section_type = match args.section_type.as_str() {
        "" | "none" => "none",
        "quarter" => "quarter",
        "half" => "half",
        "threeQuarter" => "threeQuarter",
        other => {
            return Err(Error(format!(
                "drawing: unknown section type {other:?} (want none|quarter|half|threeQuarter)"
            )));
        }
    };
    let parent = find_view(drawing, &args.parent_view)?;
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    let identifier = next_section_identifier(
        sheet
            .views
            .iter()
            .filter_map(|v| v.section.as_ref().map(|s| s.identifier.as_str())),
    );
    let (depth_mode, depth_distance_mm) = if !args.full_depth && args.section_depth_mm > 0.0 {
        (SectionDepthMode::Distance, args.section_depth_mm)
    } else {
        (SectionDepthMode::Full, DEFAULT_SECTION_DEPTH_MM)
    };
    let spec = DrawingSectionSpec {
        identifier,
        sketch_name: String::new(),
        line_points_mm: vec![
            [args.x1 - parent.center_x_mm, args.y1 - parent.center_y_mm],
            [args.x2 - parent.center_x_mm, args.y2 - parent.center_y_mm],
        ],
        reversed: args.reverse,
        show_entire_line: true,
        depth_mode,
        depth_distance_mm,
        include_slice: false,
        slice_whole_part: false,
        method: SectionMethod::Projected,
        cut_edges: SectionCutEdges::Smooth,
        view_projection: SectionMethod::Projected,
        first_arrowhead: SectionArrowheadStyle::ByStyle,
        second_arrowhead: SectionArrowheadStyle::ByStyle,
        scale_from_base: true,
    };
    let name = next_view_name(drawing, &args.name);
    let mut view = DrawingBaseViewDefinition::new_section(
        &name,
        &parent.name,
        parent.orientation,
        parent.scale,
        FROM_BASE_VIEW_STYLE,
        [args.center_xmm, args.center_ymm],
        spec,
        parent.source_model.clone(),
    )
    .map_err(api_error)?;
    view.section_type = Some(section_type.into());
    Ok(view)
}

pub(super) fn build_detail(
    drawing: &DrawingDocument,
    args: &AddDetailViewArgs,
) -> Result<DrawingBaseViewDefinition, Error> {
    let parent = find_view(drawing, &args.parent_view)?;
    if !args.radius_mm.is_finite() || args.radius_mm <= 0.0 {
        return Err(Error(format!(
            "drawing detail radius {}: expected positive finite mm",
            args.radius_mm
        )));
    }
    let scale = if args.scale > 0.0 {
        args.scale
    } else {
        parent.scale * 2.0
    };
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    let identifier = next_detail_identifier(
        sheet
            .views
            .iter()
            .filter_map(|v| v.detail.as_ref().map(|d| d.identifier.as_str())),
    );
    let spec = DrawingDetailSpec {
        identifier,
        fence_shape: DetailFenceShape::Circular,
        cutout_shape: DetailCutoutShape::Smooth,
        fence_center_mm: [
            args.boundary_xmm - parent.center_x_mm,
            args.boundary_ymm - parent.center_y_mm,
        ],
        fence_extents_mm: [args.radius_mm, args.radius_mm],
        attach_fence: false,
        full_boundary: true,
        connection_line: false,
        scale_from_base: false,
    };
    let name = next_view_name(drawing, &args.name);
    DrawingBaseViewDefinition::new_detail(
        &name,
        &parent.name,
        parent.orientation,
        scale,
        FROM_BASE_VIEW_STYLE,
        [args.center_xmm, args.center_ymm],
        spec,
        parent.source_model.clone(),
    )
    .map_err(api_error)
}

pub(super) fn build_break(
    drawing: &DrawingDocument,
    args: &AddBreakViewArgs,
) -> Result<DrawingBaseViewDefinition, Error> {
    if !matches!(args.orientation.as_str(), "" | "horizontal" | "vertical") {
        return Err(Error(format!(
            "drawing: unknown break orientation {:?}",
            args.orientation
        )));
    }
    if !(args.gap_start_mm.is_finite()
        && args.gap_end_mm.is_finite()
        && args.gap_end_mm > args.gap_start_mm)
    {
        return Err(Error(format!(
            "drawing break gap [{}, {}]: expected gapEndMm > gapStartMm",
            args.gap_start_mm, args.gap_end_mm
        )));
    }
    let parent = find_view(drawing, &args.parent_view)?;
    let name = next_view_name(drawing, &args.name);
    let mut view = DrawingBaseViewDefinition::new(
        &name,
        parent.orientation,
        parent.scale,
        [args.center_xmm, args.center_ymm],
    )
    .map_err(api_error)?;
    view.kind = DRAWING_VIEW_BREAK;
    view.style = FROM_BASE_VIEW_STYLE;
    view.parent_view = Some(parent.name.clone());
    Ok(view)
}

pub(super) fn build_slice(
    drawing: &DrawingDocument,
    args: &AddSliceViewArgs,
) -> Result<DrawingBaseViewDefinition, Error> {
    let dx = args.x2 - args.x1;
    let dy = args.y2 - args.y1;
    if (dx * dx + dy * dy).sqrt() <= 1e-6 {
        return Err(Error(
            "drawing slice: expected non-degenerate cutting line".into(),
        ));
    }
    let parent = find_view(drawing, &args.parent_view)?;
    let name = next_view_name(drawing, &args.name);
    let mut view = DrawingBaseViewDefinition::new(
        &name,
        parent.orientation,
        parent.scale,
        [args.center_xmm, args.center_ymm],
    )
    .map_err(api_error)?;
    view.kind = DRAWING_VIEW_SLICE;
    view.style = FROM_BASE_VIEW_STYLE;
    view.parent_view = Some(parent.name.clone());
    Ok(view)
}

pub(super) fn build_breakout(
    drawing: &DrawingDocument,
    args: &AddBreakoutViewArgs,
) -> Result<DrawingBaseViewDefinition, Error> {
    if !args.radius_mm.is_finite() || args.radius_mm <= 0.0 {
        return Err(Error(format!(
            "drawing breakout radius {}: expected positive finite mm",
            args.radius_mm
        )));
    }
    let parent = find_view(drawing, &args.parent_view)?;
    let name = next_view_name(drawing, &args.name);
    let mut view = DrawingBaseViewDefinition::new(
        &name,
        parent.orientation,
        parent.scale,
        [args.center_xmm, args.center_ymm],
    )
    .map_err(api_error)?;
    view.kind = DRAWING_VIEW_BREAKOUT;
    view.style = FROM_BASE_VIEW_STYLE;
    view.parent_view = Some(parent.name.clone());
    Ok(view)
}

pub(super) fn build_draft(
    drawing: &DrawingDocument,
    args: &AddDraftViewArgs,
) -> Result<DrawingBaseViewDefinition, Error> {
    if !(args.width_mm.is_finite()
        && args.height_mm.is_finite()
        && args.width_mm > 0.0
        && args.height_mm > 0.0)
    {
        return Err(Error(format!(
            "drawing draft size [{}, {}]: expected positive finite mm",
            args.width_mm, args.height_mm
        )));
    }
    let name = next_view_name(drawing, &args.name);
    let mut view = DrawingBaseViewDefinition::new(
        &name,
        BASE_VIEW_FRONT,
        1.0,
        [args.center_xmm, args.center_ymm],
    )
    .map_err(api_error)?;
    view.kind = DRAWING_VIEW_DRAFT;
    view.style = HIDDEN_LINE_VIEW_STYLE;
    view.draft_size_mm = Some([args.width_mm, args.height_mm]);
    Ok(view)
}

pub(super) fn build_crop_spec(
    drawing: &DrawingDocument,
    args: &AddViewCropArgs,
) -> Result<DrawingCropSpec, Error> {
    if !matches!(args.shape.as_str(), "" | "rectangle" | "circle") {
        return Err(Error(format!(
            "drawing: crop shape {:?} must be rectangle|circle",
            args.shape
        )));
    }
    if !matches!(
        args.break_mark.as_str(),
        "" | "none" | "continuous" | "zigzag"
    ) {
        return Err(Error(format!(
            "drawing: unknown crop break mark {:?} (want none|continuous|zigzag)",
            args.break_mark
        )));
    }
    let view = find_view(drawing, &args.view)?;
    let boundary = if args.shape == "circle" {
        DrawingCropBoundary::Circular {
            center_mm: [
                args.circle_xmm - view.center_x_mm,
                args.circle_ymm - view.center_y_mm,
            ],
            radius_mm: args.radius_mm,
        }
    } else {
        DrawingCropBoundary::Rectangular {
            min_mm: [args.x0 - view.center_x_mm, args.y0 - view.center_y_mm],
            max_mm: [args.x1 - view.center_x_mm, args.y1 - view.center_y_mm],
        }
    };
    DrawingCropSpec {
        name: DEFAULT_CROP_NAME.into(),
        boundary,
        source_sketch: None,
        display_cut_lines: args.break_mark != "none",
    }
    .normalized()
    .map_err(api_error)
}

pub(super) fn parse_justification(raw: &str) -> Result<Option<&'static str>, Error> {
    match raw {
        "" => Ok(None),
        "centered" => Ok(Some("centered")),
        "fixed" => Ok(Some("fixed")),
        other => Err(Error(format!(
            "drawing: unknown justification {other:?} (want centered|fixed)"
        ))),
    }
}

fn parse_projection_direction(raw: &str) -> Result<ProjectedDirection, Error> {
    match raw {
        "right" => Ok(ProjectedDirection::Right),
        "left" => Ok(ProjectedDirection::Left),
        "top" | "up" | "above" => Ok(ProjectedDirection::Above),
        "bottom" | "down" | "below" => Ok(ProjectedDirection::Below),
        "iso" | "diagonal" | "topRight" | "topLeft" | "bottomRight" | "bottomLeft" => {
            Ok(ProjectedDirection::Diagonal)
        }
        other => Err(Error(format!(
            "drawing: unknown projection direction {other:?}"
        ))),
    }
}

fn find_view<'a>(
    drawing: &'a DrawingDocument,
    name: &str,
) -> Result<&'a DrawingBaseViewDefinition, Error> {
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    sheet
        .views
        .iter()
        .find(|v| v.name == name)
        .ok_or_else(|| Error(format!("drawing: no view named {name:?}")))
}

fn next_view_name(drawing: &DrawingDocument, requested: &str) -> String {
    if !requested.is_empty() {
        return requested.to_owned();
    }
    let views = &drawing.sheets()[drawing.active_sheet()].views;
    let mut index = views.len() + 1;
    while views.iter().any(|v| v.name == format!("VIEW:{index}")) {
        index += 1;
    }
    format!("VIEW:{index}")
}
