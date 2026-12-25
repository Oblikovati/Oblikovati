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
    models::DrawingModels,
    slices::wire::{
        decode_json, encode_json, find_view, handle_list_views, next_view_name, project_counts,
        to_view_info, wire_err,
    },
    view_frame::ViewFrame,
};
use oblikovati_api::{
    types::{BASE_VIEW_FRONT, DRAWING_VIEW_DRAFT, HIDDEN_LINE_VIEW_STYLE},
    wire::{
        AddAuxiliaryViewArgs, AddBreakViewArgs, AddBreakoutViewArgs, AddDraftViewArgs,
        AddSliceViewArgs, AddViewCropArgs, AlignViewArgs, DrawingCurveSegment,
        METHOD_DRAWING_VIEWS_ADD_AUXILIARY, METHOD_DRAWING_VIEWS_ADD_BREAK,
        METHOD_DRAWING_VIEWS_ADD_BREAKOUT, METHOD_DRAWING_VIEWS_ADD_CROP,
        METHOD_DRAWING_VIEWS_ADD_DRAFT, METHOD_DRAWING_VIEWS_ADD_SLICE, METHOD_DRAWING_VIEWS_ALIGN,
        METHOD_DRAWING_VIEWS_CURVES, METHOD_DRAWING_VIEWS_REMOVE_CROP,
        METHOD_DRAWING_VIEWS_SET_DISPLAY, RemoveViewCropArgs, SetViewDisplayArgs, ViewCurvesArgs,
        ViewCurvesResult, ViewResult,
    },
};
use oblikovati_foundation::DomainError;

/// Dispatch extended `drawingViews.*` wire mutations and queries.
pub(super) fn try_dispatch_views_ext(
    doc: &mut DrawingDocument,
    models: &DrawingModels<'_>,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_DRAWING_VIEWS_ADD_AUXILIARY => handle_add_auxiliary(doc, models, json),
        METHOD_DRAWING_VIEWS_ADD_BREAK => handle_add_break(doc, models, json),
        METHOD_DRAWING_VIEWS_ADD_BREAKOUT => handle_add_breakout(doc, models, json),
        METHOD_DRAWING_VIEWS_ADD_CROP => handle_add_crop(doc, models, json),
        METHOD_DRAWING_VIEWS_REMOVE_CROP => handle_remove_crop(doc, models, json),
        METHOD_DRAWING_VIEWS_ADD_SLICE => handle_add_slice(doc, models, json),
        METHOD_DRAWING_VIEWS_ADD_DRAFT => handle_add_draft(doc, json),
        METHOD_DRAWING_VIEWS_ALIGN => handle_align_view(doc, models, json),
        METHOD_DRAWING_VIEWS_SET_DISPLAY => handle_set_display(doc, models, json),
        METHOD_DRAWING_VIEWS_CURVES => handle_view_curves(doc, models, json),
        _ => return None,
    })
}

/// Dispatch read-only `drawingViews.curves` query without mutating `doc`.
pub(super) fn handle_view_curves(
    doc: &DrawingDocument,
    models: &DrawingModels<'_>,
    json: &str,
) -> Result<String, DomainError> {
    let args: ViewCurvesArgs = decode_json(METHOD_DRAWING_VIEWS_CURVES, json)?;
    let view = find_view(doc, doc.active_sheet(), &args.view)?;
    let segments = if let Some([w, h]) = view.draft_size_mm {
        draft_box_segments(view.center_x_mm, view.center_y_mm, w, h)
    } else {
        project_view_segments(&doc.sheets()[doc.active_sheet()].views, view, models)?
    };
    encode_json(&ViewCurvesResult {
        segments: Some(segments),
    })
}

fn draft_box_segments(cx: f64, cy: f64, w: f64, h: f64) -> Vec<DrawingCurveSegment> {
    crate::slices::wire_view_geom::rect_corner_segments(cx, cy, w, h)
        .into_iter()
        .map(|(a, b)| DrawingCurveSegment {
            ax: a[0],
            ay: a[1],
            bx: b[0],
            by: b[1],
            visible: true,
            kind: "edge".into(),
            ..DrawingCurveSegment::default()
        })
        .collect()
}

fn project_view_segments(
    views: &[DrawingBaseViewDefinition],
    view: &DrawingBaseViewDefinition,
    models: &DrawingModels<'_>,
) -> Result<Vec<DrawingCurveSegment>, DomainError> {
    let shown = models.project(views, view)?;
    let mut segments = Vec::new();
    for line in shown.into_iter().flat_map(|shown| shown.lines) {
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
    models: &DrawingModels<'_>,
    json: &str,
) -> Result<String, DomainError> {
    let args: AddAuxiliaryViewArgs = decode_json(METHOD_DRAWING_VIEWS_ADD_AUXILIARY, json)?;
    let parent = find_view(doc, doc.active_sheet(), &args.parent_view)?.clone();
    let name = next_view_name(doc, &args.name);
    let def = build_auxiliary_def(&name, &parent, &args)?;
    let counts = project_counts(&doc.sheets()[doc.active_sheet()].views, &def, models)?;
    doc.add_view_definition(doc.active_sheet(), def.clone())
        .map_err(|e| wire_err("addAuxiliary", e))?;
    encode_json(&ViewResult {
        view: to_view_info(&def, counts),
    })
}

fn build_auxiliary_def(
    name: &str,
    parent: &DrawingBaseViewDefinition,
    args: &AddAuxiliaryViewArgs,
) -> Result<DrawingBaseViewDefinition, DomainError> {
    let rad = args.fold_angle_deg.to_radians();
    let edge = [rad.cos(), rad.sin()];
    auxiliary_view(name, parent, edge, 1.0, [args.center_xmm, args.center_ymm])
}

/// The view across an edge of the parent. `side` selects from which side of the edge it looks.
pub(super) fn auxiliary_view(
    name: &str,
    parent: &DrawingBaseViewDefinition,
    edge: [f64; 2],
    side: f64,
    center_mm: [f64; 2],
) -> Result<DrawingBaseViewDefinition, DomainError> {
    let across = ViewFrame::of_view(parent).map_err(|e| wire_err("addAuxiliary", e))?;
    let frame = auxiliary_frame_from_parent_edge(across, edge, side)
        .map_err(|e| wire_err("addAuxiliary", e))?;
    DrawingBaseViewDefinition::new_auxiliary(
        name,
        &parent.name,
        parent.orientation,
        frame,
        parent.scale,
        center_mm,
    )
    .map_err(|e| wire_err("addAuxiliary", e))
}

fn handle_add_break(
    doc: &mut DrawingDocument,
    models: &DrawingModels<'_>,
    json: &str,
) -> Result<String, DomainError> {
    let args: AddBreakViewArgs = decode_json(METHOD_DRAWING_VIEWS_ADD_BREAK, json)?;
    let sheet = doc.active_sheet();
    let parent = find_view(doc, sheet, &args.parent_view)?.clone();
    let spec = build_break_spec(&parent, &args)?;
    doc.add_view_break(sheet, &parent.name, spec)
        .map_err(|e| wire_err("addBreak", e))?;
    encode_view_reply(doc, sheet, &parent.name, models)
}

fn build_break_spec(
    parent: &DrawingBaseViewDefinition,
    args: &AddBreakViewArgs,
) -> Result<DrawingBreakSpec, DomainError> {
    let orientation = parse_break_orientation(&args.orientation)?;
    Ok(DrawingBreakSpec {
        name: opt_or_name(&args.name, || next_break_name(&parent.breaks)),
        style: DrawingBreakStyle::Structural,
        orientation,
        start_offset_mm: args.gap_start_mm,
        end_offset_mm: args.gap_end_mm,
        gap_mm: DEFAULT_BREAK_GAP_MM,
        display_amplitude: DEFAULT_BREAK_DISPLAY,
        symbols: DEFAULT_BREAK_SYMBOLS,
        propagate_to_parent: false,
    })
}

fn parse_break_orientation(raw: &str) -> Result<DrawingBreakOrientation, DomainError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "horizontal" => Ok(DrawingBreakOrientation::Horizontal),
        "vertical" => Ok(DrawingBreakOrientation::Vertical),
        other => Err(wire_err(
            "addBreak",
            format!("horizontal or vertical orientation, got {other:?}"),
        )),
    }
}

fn handle_add_breakout(
    doc: &mut DrawingDocument,
    models: &DrawingModels<'_>,
    json: &str,
) -> Result<String, DomainError> {
    let args: AddBreakoutViewArgs = decode_json(METHOD_DRAWING_VIEWS_ADD_BREAKOUT, json)?;
    let sheet = doc.active_sheet();
    let parent = find_view(doc, sheet, &args.parent_view)?.clone();
    let center_mm = [
        args.boundary_xmm - parent.center_x_mm,
        args.boundary_ymm - parent.center_y_mm,
    ];
    let sketch_name = add_breakout_sketch(doc, sheet, &parent.name, center_mm, args.radius_mm)?;
    let spec = build_breakout_spec(&parent, &args, center_mm, sketch_name);
    doc.add_view_break_out(sheet, &parent.name, spec)
        .map_err(|e| wire_err("addBreakout", e))?;
    encode_view_reply(doc, sheet, &parent.name, models)
}

fn add_breakout_sketch(
    doc: &mut DrawingDocument,
    sheet: usize,
    view_name: &str,
    center_mm: [f64; 2],
    radius_mm: f64,
) -> Result<String, DomainError> {
    let sketch = DrawingViewSketchSpec {
        name: String::new(),
        entities: vec![DrawingViewSketchEntity::Circle {
            center_mm,
            radius_mm,
        }],
    };
    doc.add_view_sketch(sheet, view_name, sketch)
        .map_err(|e| wire_err("addBreakout", e))
}

fn build_breakout_spec(
    parent: &DrawingBaseViewDefinition,
    args: &AddBreakoutViewArgs,
    center_mm: [f64; 2],
    source_sketch: String,
) -> DrawingBreakOutSpec {
    DrawingBreakOutSpec {
        name: opt_or_name(&args.name, || next_break_out_name(parent)),
        boundary: DrawingCropBoundary::Circular {
            center_mm,
            radius_mm: args.radius_mm,
        },
        source_sketch,
        depth_mode: DrawingBreakOutDepthMode::ThroughPart,
        depth_mm: 0.0,
        depth_point_mm: None,
        depth_view: None,
        depth_sketch: None,
        target_part: None,
        section_all_parts: false,
        components_within_section_cut: false,
    }
}

fn handle_add_crop(
    doc: &mut DrawingDocument,
    models: &DrawingModels<'_>,
    json: &str,
) -> Result<String, DomainError> {
    let args: AddViewCropArgs = decode_json(METHOD_DRAWING_VIEWS_ADD_CROP, json)?;
    let sheet = doc.active_sheet();
    let parent = find_view(doc, sheet, &args.view)?;
    let boundary = parse_crop_boundary(parent, &args)?;
    let spec = DrawingCropSpec {
        name: DEFAULT_CROP_NAME.into(),
        boundary,
        source_sketch: None,
        display_cut_lines: !args.break_mark.eq_ignore_ascii_case("none"),
    };
    doc.set_view_crop(sheet, &args.view, spec)
        .map_err(|e| wire_err("addCrop", e))?;
    handle_list_views(doc, models)
}

fn parse_crop_boundary(
    parent: &DrawingBaseViewDefinition,
    args: &AddViewCropArgs,
) -> Result<DrawingCropBoundary, DomainError> {
    let rel = |x, y| [x - parent.center_x_mm, y - parent.center_y_mm];
    match args.shape.trim().to_ascii_lowercase().as_str() {
        "circle" | "circular" => Ok(DrawingCropBoundary::Circular {
            center_mm: rel(args.circle_xmm, args.circle_ymm),
            radius_mm: args.radius_mm,
        }),
        "" | "rectangle" | "rectangular" => Ok(DrawingCropBoundary::Rectangular {
            min_mm: rel(args.x0, args.y0),
            max_mm: rel(args.x1, args.y1),
        }),
        other => Err(wire_err(
            "addCrop",
            format!("rectangle or circle shape, got {other:?}"),
        )),
    }
}

fn handle_remove_crop(
    doc: &mut DrawingDocument,
    models: &DrawingModels<'_>,
    json: &str,
) -> Result<String, DomainError> {
    let args: RemoveViewCropArgs = decode_json(METHOD_DRAWING_VIEWS_REMOVE_CROP, json)?;
    doc.remove_view_crop(doc.active_sheet(), &args.view)
        .map_err(|e| wire_err("removeCrop", e))?;
    handle_list_views(doc, models)
}

fn handle_add_slice(
    doc: &mut DrawingDocument,
    models: &DrawingModels<'_>,
    json: &str,
) -> Result<String, DomainError> {
    let args: AddSliceViewArgs = decode_json(METHOD_DRAWING_VIEWS_ADD_SLICE, json)?;
    let sheet = doc.active_sheet();
    let parent = find_view(doc, sheet, &args.parent_view)?.clone();
    let related = find_related_slice_view(doc, sheet, &parent.name)?;
    let line = [[args.x1, args.y1], [args.x2, args.y2]];
    add_slice(doc, &parent, related, line, &args.name)?;
    encode_view_reply(doc, sheet, &parent.name, models)
}

/// Slice `parent` along a line that is on `related`, in sheet millimetres.
fn add_slice(
    doc: &mut DrawingDocument,
    parent: &DrawingBaseViewDefinition,
    related: DrawingBaseViewDefinition,
    line: [[f64; 2]; 2],
    name: &str,
) -> Result<(), DomainError> {
    let sheet = doc.active_sheet();
    let line = line.map(|[x, y]| [x - related.center_x_mm, y - related.center_y_mm]);
    let sketch_name = add_slice_sketch_line(doc, sheet, &related.name, line)?;
    let spec = build_slice_spec(parent, related.name, sketch_name, line, name);
    doc.add_view_slice(sheet, &parent.name, spec)
        .map(drop)
        .map_err(|e| wire_err("addSlice", e))
}

fn build_slice_spec(
    parent: &DrawingBaseViewDefinition,
    source_view: String,
    source_sketch: String,
    slice_line_mm: [[f64; 2]; 2],
    raw_name: &str,
) -> DrawingSliceSpec {
    DrawingSliceSpec {
        name: opt_or_name(raw_name, || next_slice_name(parent)),
        source_view,
        source_sketch,
        slice_line_mm,
        slice_whole_part: false,
    }
}

fn find_related_slice_view(
    doc: &DrawingDocument,
    sheet: usize,
    parent_name: &str,
) -> Result<DrawingBaseViewDefinition, DomainError> {
    let views = &doc.sheets()[sheet].views;
    views
        .iter()
        .find(|v| are_related_views(views, parent_name, &v.name))
        .cloned()
        .ok_or_else(|| {
            wire_err(
                "addSlice",
                format!("related view for slice on {parent_name:?}"),
            )
        })
}

fn add_slice_sketch_line(
    doc: &mut DrawingDocument,
    sheet: usize,
    view_name: &str,
    line: [[f64; 2]; 2],
) -> Result<String, DomainError> {
    let sketch = DrawingViewSketchSpec {
        name: String::new(),
        entities: vec![DrawingViewSketchEntity::Line {
            start_mm: line[0],
            end_mm: line[1],
        }],
    };
    doc.add_view_sketch(sheet, view_name, sketch)
        .map_err(|e| wire_err("addSlice", e))
}

fn encode_view_reply(
    doc: &DrawingDocument,
    sheet: usize,
    view_name: &str,
    models: &DrawingModels<'_>,
) -> Result<String, DomainError> {
    let updated = find_view(doc, sheet, view_name)?;
    let counts = project_counts(&doc.sheets()[sheet].views, updated, models)?;
    encode_json(&ViewResult {
        view: to_view_info(updated, counts),
    })
}

fn opt_or_name(raw: &str, fallback: impl FnOnce() -> String) -> String {
    if raw.trim().is_empty() {
        fallback()
    } else {
        raw.to_owned()
    }
}

fn handle_add_draft(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: AddDraftViewArgs = decode_json(METHOD_DRAWING_VIEWS_ADD_DRAFT, json)?;
    let def = build_draft_def(doc, &args)?;
    doc.add_view_definition(doc.active_sheet(), def.clone())
        .map_err(|e| wire_err("addDraft", e))?;
    encode_json(&ViewResult {
        view: to_view_info(&def, [4, 0]),
    })
}

fn build_draft_def(
    doc: &DrawingDocument,
    args: &AddDraftViewArgs,
) -> Result<DrawingBaseViewDefinition, DomainError> {
    validate_draft_size(args.width_mm, args.height_mm)?;
    let name = next_view_name(doc, &args.name);
    let mut def = DrawingBaseViewDefinition::new(
        &name,
        BASE_VIEW_FRONT,
        1.0,
        [args.center_xmm, args.center_ymm],
    )
    .map_err(|e| wire_err("addDraft", e))?;
    def.kind = DRAWING_VIEW_DRAFT;
    def.style = HIDDEN_LINE_VIEW_STYLE;
    def.draft_size_mm = Some([args.width_mm, args.height_mm]);
    Ok(def)
}

fn validate_draft_size(width_mm: f64, height_mm: f64) -> Result<(), DomainError> {
    if width_mm.is_finite() && height_mm.is_finite() && width_mm > 0.0 && height_mm > 0.0 {
        return Ok(());
    }
    Err(wire_err(
        "addDraft",
        format!("positive finite draft size, got [{width_mm}, {height_mm}]"),
    ))
}

fn handle_align_view(
    doc: &mut DrawingDocument,
    models: &DrawingModels<'_>,
    json: &str,
) -> Result<String, DomainError> {
    let args: AlignViewArgs = decode_json(METHOD_DRAWING_VIEWS_ALIGN, json)?;
    let just = (!args.justification.is_empty()).then_some(args.justification.as_str());
    doc.align_view(
        doc.active_sheet(),
        &args.name,
        &args.anchor_view,
        &args.alignment,
        just,
    )
    .map_err(|e| wire_err("align", e))?;
    super::DrawingCommandSlice::hold_fixed_views(doc, models)?;
    handle_list_views(doc, models)
}

fn handle_set_display(
    doc: &mut DrawingDocument,
    models: &DrawingModels<'_>,
    json: &str,
) -> Result<String, DomainError> {
    let args: SetViewDisplayArgs = decode_json(METHOD_DRAWING_VIEWS_SET_DISPLAY, json)?;
    if let Some(flag) = args.display_tangent_edges.as_deref().copied() {
        doc.set_view_display_tangent_edges(doc.active_sheet(), &args.name, flag)
            .map_err(|e| wire_err("setDisplay", e))?;
    }
    handle_list_views(doc, models)
}
