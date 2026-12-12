// SPDX-License-Identifier: GPL-2.0-only
//! Extended drawing view wire handlers (`addAuxiliary`, `addBreak`, `addBreakout`, `addCrop`,
//! `removeCrop`, `addSlice`, `align`, `setDisplay`, `curves`) for `#4301` Wave 1.

use crate::{
    model::{
        DEFAULT_BREAK_DISPLAY, DEFAULT_BREAK_GAP_MM, DEFAULT_BREAK_SYMBOLS, DEFAULT_CROP_NAME,
        DrawingBaseViewDefinition, DrawingBreakOrientation, DrawingBreakOutDepthMode,
        DrawingBreakOutSpec, DrawingBreakSpec, DrawingBreakStyle, DrawingCropBoundary,
        DrawingCropSpec, DrawingDocument, DrawingSliceSpec, DrawingViewSketchEntity,
        DrawingViewSketchSpec, are_related_views, auxiliary_frame_from_parent_edge,
        next_break_name, next_break_out_name, next_slice_name,
    },
    projection::DrawingProjectionService,
    slices::wire::{
        decode_json, encode_json, find_view, handle_list_views, next_view_name, project_counts,
        to_view_info, wire_err,
    },
};
use oblikovati_api::wire::{
    AddAuxiliaryViewArgs, AddBreakViewArgs, AddBreakoutViewArgs, AddSliceViewArgs, AddViewCropArgs,
    AlignViewArgs, DrawingCurveSegment, METHOD_DRAWING_VIEWS_ADD_AUXILIARY,
    METHOD_DRAWING_VIEWS_ADD_BREAK, METHOD_DRAWING_VIEWS_ADD_BREAKOUT,
    METHOD_DRAWING_VIEWS_ADD_CROP, METHOD_DRAWING_VIEWS_ADD_SLICE, METHOD_DRAWING_VIEWS_ALIGN,
    METHOD_DRAWING_VIEWS_CURVES, METHOD_DRAWING_VIEWS_REMOVE_CROP,
    METHOD_DRAWING_VIEWS_SET_DISPLAY, RemoveViewCropArgs, SetViewDisplayArgs, ViewCurvesArgs,
    ViewCurvesResult, ViewResult,
};
use oblikovati_foundation::DomainError;
use oblikovati_part::EvaluatedPart;

/// Dispatch extended `drawingViews.*` wire mutations and queries.
pub(super) fn try_dispatch_views_ext(
    doc: &mut DrawingDocument,
    src: Option<&EvaluatedPart>,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_DRAWING_VIEWS_ADD_AUXILIARY => handle_add_auxiliary(doc, src, json),
        METHOD_DRAWING_VIEWS_ADD_BREAK => handle_add_break(doc, src, json),
        METHOD_DRAWING_VIEWS_ADD_BREAKOUT => handle_add_breakout(doc, src, json),
        METHOD_DRAWING_VIEWS_ADD_CROP => handle_add_crop(doc, src, json),
        METHOD_DRAWING_VIEWS_REMOVE_CROP => handle_remove_crop(doc, src, json),
        METHOD_DRAWING_VIEWS_ADD_SLICE => handle_add_slice(doc, src, json),
        METHOD_DRAWING_VIEWS_ALIGN => handle_align_view(doc, src, json),
        METHOD_DRAWING_VIEWS_SET_DISPLAY => handle_set_display(doc, src, json),
        METHOD_DRAWING_VIEWS_CURVES => handle_view_curves(doc, src, json),
        _ => return None,
    })
}

/// Dispatch read-only `drawingViews.curves` query without mutating `doc`.
pub(super) fn handle_view_curves(
    doc: &DrawingDocument,
    src: Option<&EvaluatedPart>,
    json: &str,
) -> Result<String, DomainError> {
    let args: ViewCurvesArgs = decode_json(METHOD_DRAWING_VIEWS_CURVES, json)?;
    let view = find_view(doc, doc.active_sheet(), &args.view)?;
    let segments = match src {
        Some(part) => project_view_segments(view, part)?,
        None => Vec::new(),
    };
    encode_json(&ViewCurvesResult {
        segments: Some(segments),
    })
}

fn project_view_segments(
    view: &crate::model::DrawingBaseViewDefinition,
    part: &EvaluatedPart,
) -> Result<Vec<DrawingCurveSegment>, DomainError> {
    let projected = DrawingProjectionService::project_part(view, part)?;
    let mut segments = Vec::new();
    for line in projected.lines {
        append_line_segments(&mut segments, &line.points, !line.hidden);
    }
    Ok(segments)
}

fn append_line_segments(
    segments: &mut Vec<DrawingCurveSegment>,
    points: &[[f64; 2]],
    visible: bool,
) {
    for pair in points.windows(2) {
        segments.push(DrawingCurveSegment {
            ax: pair[0][0],
            ay: pair[0][1],
            bx: pair[1][0],
            by: pair[1][1],
            visible,
            ..DrawingCurveSegment::default()
        });
    }
}

fn handle_add_auxiliary(
    doc: &mut DrawingDocument,
    src: Option<&EvaluatedPart>,
    json: &str,
) -> Result<String, DomainError> {
    let args: AddAuxiliaryViewArgs = decode_json(METHOD_DRAWING_VIEWS_ADD_AUXILIARY, json)?;
    let parent = find_view(doc, doc.active_sheet(), &args.parent_view)?.clone();
    let rad = args.fold_angle_deg.to_radians();
    let dir = [rad.cos(), rad.sin()];
    let frame = auxiliary_frame_from_parent_edge(parent.orientation, dir, 1.0)
        .map_err(|e| wire_err("addAuxiliary", e))?;
    let name = next_view_name(doc, &args.name);
    let def = DrawingBaseViewDefinition::new_auxiliary(
        &name,
        &parent.name,
        parent.orientation,
        frame,
        parent.scale,
        [args.center_xmm, args.center_ymm],
    )
    .map_err(|e| wire_err("addAuxiliary", e))?;
    let counts = project_counts(&def, src)?;
    doc.add_view_definition(doc.active_sheet(), def.clone())
        .map_err(|e| wire_err("addAuxiliary", e))?;
    encode_json(&ViewResult {
        view: to_view_info(&def, counts),
    })
}

fn handle_add_break(
    doc: &mut DrawingDocument,
    src: Option<&EvaluatedPart>,
    json: &str,
) -> Result<String, DomainError> {
    let args: AddBreakViewArgs = decode_json(METHOD_DRAWING_VIEWS_ADD_BREAK, json)?;
    let sheet = doc.active_sheet();
    let parent = find_view(doc, sheet, &args.parent_view)?.clone();
    let orientation = match args.orientation.trim().to_ascii_lowercase().as_str() {
        "" | "horizontal" => DrawingBreakOrientation::Horizontal,
        "vertical" => DrawingBreakOrientation::Vertical,
        other => {
            return Err(wire_err(
                "addBreak",
                format!("horizontal or vertical orientation, got {other:?}"),
            ));
        }
    };
    let name = if args.name.trim().is_empty() {
        next_break_name(&parent.breaks)
    } else {
        args.name.clone()
    };
    let spec = DrawingBreakSpec {
        name,
        style: DrawingBreakStyle::Structural,
        orientation,
        start_offset_mm: args.gap_start_mm,
        end_offset_mm: args.gap_end_mm,
        gap_mm: DEFAULT_BREAK_GAP_MM,
        display_amplitude: DEFAULT_BREAK_DISPLAY,
        symbols: DEFAULT_BREAK_SYMBOLS,
        propagate_to_parent: false,
    };
    doc.add_view_break(sheet, &parent.name, spec)
        .map_err(|e| wire_err("addBreak", e))?;
    let updated = find_view(doc, sheet, &parent.name)?;
    let counts = project_counts(updated, src)?;
    encode_json(&ViewResult {
        view: to_view_info(updated, counts),
    })
}

fn handle_add_breakout(
    doc: &mut DrawingDocument,
    src: Option<&EvaluatedPart>,
    json: &str,
) -> Result<String, DomainError> {
    let args: AddBreakoutViewArgs = decode_json(METHOD_DRAWING_VIEWS_ADD_BREAKOUT, json)?;
    let sheet = doc.active_sheet();
    let parent = find_view(doc, sheet, &args.parent_view)?.clone();
    let name = if args.name.trim().is_empty() {
        next_break_out_name(&parent)
    } else {
        args.name.clone()
    };
    let center_mm = [
        args.boundary_xmm - parent.center_x_mm,
        args.boundary_ymm - parent.center_y_mm,
    ];
    let sketch_name = doc
        .add_view_sketch(
            sheet,
            &parent.name,
            DrawingViewSketchSpec {
                name: String::new(),
                entities: vec![DrawingViewSketchEntity::Circle {
                    center_mm,
                    radius_mm: args.radius_mm,
                }],
            },
        )
        .map_err(|e| wire_err("addBreakout", e))?;
    let spec = DrawingBreakOutSpec {
        name,
        boundary: DrawingCropBoundary::Circular {
            center_mm,
            radius_mm: args.radius_mm,
        },
        source_sketch: sketch_name,
        depth_mode: DrawingBreakOutDepthMode::ThroughPart,
        depth_mm: 0.0,
        depth_point_mm: None,
        target_part: None,
        section_all_parts: false,
        components_within_section_cut: false,
    };
    doc.add_view_break_out(sheet, &parent.name, spec)
        .map_err(|e| wire_err("addBreakout", e))?;
    let updated = find_view(doc, sheet, &parent.name)?;
    let counts = project_counts(updated, src)?;
    encode_json(&ViewResult {
        view: to_view_info(updated, counts),
    })
}

fn handle_add_crop(
    doc: &mut DrawingDocument,
    src: Option<&EvaluatedPart>,
    json: &str,
) -> Result<String, DomainError> {
    let args: AddViewCropArgs = decode_json(METHOD_DRAWING_VIEWS_ADD_CROP, json)?;
    let sheet = doc.active_sheet();
    let parent = find_view(doc, sheet, &args.view)?;
    let boundary = match args.shape.trim().to_ascii_lowercase().as_str() {
        "circle" | "circular" => DrawingCropBoundary::Circular {
            center_mm: [
                args.circle_xmm - parent.center_x_mm,
                args.circle_ymm - parent.center_y_mm,
            ],
            radius_mm: args.radius_mm,
        },
        "" | "rectangle" | "rectangular" => DrawingCropBoundary::Rectangular {
            min_mm: [args.x0 - parent.center_x_mm, args.y0 - parent.center_y_mm],
            max_mm: [args.x1 - parent.center_x_mm, args.y1 - parent.center_y_mm],
        },
        other => {
            return Err(wire_err(
                "addCrop",
                format!("rectangle or circle shape, got {other:?}"),
            ));
        }
    };
    let spec = DrawingCropSpec {
        name: DEFAULT_CROP_NAME.into(),
        boundary,
        source_sketch: None,
        display_cut_lines: !args.break_mark.eq_ignore_ascii_case("none"),
    };
    doc.set_view_crop(sheet, &args.view, spec)
        .map_err(|e| wire_err("addCrop", e))?;
    handle_list_views(doc, src)
}

fn handle_remove_crop(
    doc: &mut DrawingDocument,
    src: Option<&EvaluatedPart>,
    json: &str,
) -> Result<String, DomainError> {
    let args: RemoveViewCropArgs = decode_json(METHOD_DRAWING_VIEWS_REMOVE_CROP, json)?;
    doc.remove_view_crop(doc.active_sheet(), &args.view)
        .map_err(|e| wire_err("removeCrop", e))?;
    handle_list_views(doc, src)
}

fn handle_add_slice(
    doc: &mut DrawingDocument,
    src: Option<&EvaluatedPart>,
    json: &str,
) -> Result<String, DomainError> {
    let args: AddSliceViewArgs = decode_json(METHOD_DRAWING_VIEWS_ADD_SLICE, json)?;
    let sheet = doc.active_sheet();
    let parent = find_view(doc, sheet, &args.parent_view)?.clone();
    let name = if args.name.trim().is_empty() {
        next_slice_name(&parent)
    } else {
        args.name.clone()
    };
    let related = doc.sheets()[sheet]
        .views
        .iter()
        .find(|v| are_related_views(&doc.sheets()[sheet].views, &parent.name, &v.name))
        .cloned()
        .ok_or_else(|| {
            wire_err(
                "addSlice",
                format!("related view for slice on {:?}", parent.name),
            )
        })?;
    let line = [
        [args.x1 - related.center_x_mm, args.y1 - related.center_y_mm],
        [args.x2 - related.center_x_mm, args.y2 - related.center_y_mm],
    ];
    let sketch_name = doc
        .add_view_sketch(
            sheet,
            &related.name,
            DrawingViewSketchSpec {
                name: String::new(),
                entities: vec![DrawingViewSketchEntity::Line {
                    start_mm: line[0],
                    end_mm: line[1],
                }],
            },
        )
        .map_err(|e| wire_err("addSlice", e))?;
    let spec = DrawingSliceSpec {
        name,
        source_view: related.name,
        source_sketch: sketch_name,
        slice_line_mm: line,
        slice_whole_part: false,
    };
    doc.add_view_slice(sheet, &parent.name, spec)
        .map_err(|e| wire_err("addSlice", e))?;
    let updated = find_view(doc, sheet, &parent.name)?;
    let counts = project_counts(updated, src)?;
    encode_json(&ViewResult {
        view: to_view_info(updated, counts),
    })
}

fn handle_align_view(
    doc: &mut DrawingDocument,
    src: Option<&EvaluatedPart>,
    json: &str,
) -> Result<String, DomainError> {
    let args: AlignViewArgs = decode_json(METHOD_DRAWING_VIEWS_ALIGN, json)?;
    let justification = if args.justification.is_empty() {
        None
    } else {
        Some(args.justification.as_str())
    };
    doc.align_view(
        doc.active_sheet(),
        &args.name,
        &args.anchor_view,
        &args.alignment,
        justification,
    )
    .map_err(|e| wire_err("align", e))?;
    handle_list_views(doc, src)
}

fn handle_set_display(
    doc: &mut DrawingDocument,
    src: Option<&EvaluatedPart>,
    json: &str,
) -> Result<String, DomainError> {
    let args: SetViewDisplayArgs = decode_json(METHOD_DRAWING_VIEWS_SET_DISPLAY, json)?;
    if let Some(flag) = args.display_tangent_edges.as_deref().copied() {
        doc.set_view_display_tangent_edges(doc.active_sheet(), &args.name, flag)
            .map_err(|e| wire_err("setDisplay", e))?;
    }
    handle_list_views(doc, src)
}
