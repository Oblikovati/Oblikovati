// SPDX-License-Identifier: GPL-2.0-only
//! Drawing dimension wire handlers (`addLinear`, `addRadial`, `addBaseline`, `addChain`,
//! `addOrdinate`, `list`, `delete`, `setTolerance`, `setInspection`, `setTextStyle`) (#4301).

pub(super) use crate::slices::wire_dimensions_fmt::{next_dim_name, safe_scale, to_dim_info};
use crate::{
    model::{
        DrawingBaseViewDefinition, DrawingDimensionDefinition, DrawingDimensionKind,
        DrawingDocument, DrawingInspectionShape, DrawingOrdinateAxis, DrawingOrdinateDimension,
        DrawingOrdinateOrigin,
    },
    slices::{
        wire::{decode_json, encode_json, find_view, wire_err},
        wire_dimensions_fmt::{
            extract_point_pairs, map_tolerance_method, measure_linear_mm, ordinate_to_info,
            parse_linear_kind,
        },
    },
};
use oblikovati_api::wire::{
    AddDimensionSetArgs, AddLinearDimensionArgs, AddOrdinateDimensionsArgs, AddRadialDimensionArgs,
    DeleteDimensionArgs, DimensionResult, DimensionSetResult, DrawingDimensionInfo,
    ListDrawingDimensionsResult, METHOD_DRAWING_DIMENSIONS_ADD_BASELINE,
    METHOD_DRAWING_DIMENSIONS_ADD_CHAIN, METHOD_DRAWING_DIMENSIONS_ADD_LINEAR,
    METHOD_DRAWING_DIMENSIONS_ADD_ORDINATE, METHOD_DRAWING_DIMENSIONS_ADD_RADIAL,
    METHOD_DRAWING_DIMENSIONS_DELETE, METHOD_DRAWING_DIMENSIONS_LIST,
    METHOD_DRAWING_DIMENSIONS_SET_INSPECTION, METHOD_DRAWING_DIMENSIONS_SET_TEXT_STYLE,
    METHOD_DRAWING_DIMENSIONS_SET_TOLERANCE, SetDimensionInspectionArgs, SetDimensionTextStyleArgs,
    SetDimensionToleranceArgs,
};
use oblikovati_foundation::DomainError;

/// Dispatch read-only `drawingDimensions.list` without mutating `doc`.
pub(super) fn handle_list_dimensions(doc: &DrawingDocument) -> Result<String, DomainError> {
    encode_json(&list_dimensions_result(doc))
}

/// Dispatch `drawingDimensions.*` wire mutations and queries.
pub(super) fn try_dispatch_dimensions(
    doc: &mut DrawingDocument,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_DRAWING_DIMENSIONS_ADD_LINEAR => handle_add_linear(doc, json),
        METHOD_DRAWING_DIMENSIONS_ADD_RADIAL => handle_add_radial(doc, json),
        METHOD_DRAWING_DIMENSIONS_ADD_BASELINE => handle_add_dim_set(doc, json, true),
        METHOD_DRAWING_DIMENSIONS_ADD_CHAIN => handle_add_dim_set(doc, json, false),
        METHOD_DRAWING_DIMENSIONS_ADD_ORDINATE => handle_add_ordinate(doc, json),
        METHOD_DRAWING_DIMENSIONS_LIST => handle_list_dimensions(doc),
        METHOD_DRAWING_DIMENSIONS_DELETE => handle_delete_dimension(doc, json),
        METHOD_DRAWING_DIMENSIONS_SET_TOLERANCE => handle_set_tolerance(doc, json),
        METHOD_DRAWING_DIMENSIONS_SET_INSPECTION => handle_set_inspection(doc, json),
        METHOD_DRAWING_DIMENSIONS_SET_TEXT_STYLE => handle_set_text_style(doc, json),
        _ => return None,
    })
}

fn handle_add_linear(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: AddLinearDimensionArgs = decode_json(METHOD_DRAWING_DIMENSIONS_ADD_LINEAR, json)?;
    let sheet = doc.active_sheet();
    let view = find_view(doc, sheet, &args.view_name)?.clone();
    let kind = parse_linear_kind(&args.type_)?;
    let name = next_dim_name(doc, sheet, &args.name);
    let def = build_linear_dim(name, &view, kind, &args);
    doc.add_drawing_dimension(sheet, def.clone())
        .map_err(|e| wire_err("addLinear", e))?;
    encode_json(&DimensionResult {
        dimension: to_dim_info(doc, &def),
    })
}

fn build_linear_dim(
    name: String,
    view: &DrawingBaseViewDefinition,
    kind: DrawingDimensionKind,
    args: &AddLinearDimensionArgs,
) -> DrawingDimensionDefinition {
    let (a, b) = ([args.x1, args.y1], [args.x2, args.y2]);
    let value_mm = measure_linear_mm(kind, a, b, view.scale);
    let offset = if args.offset_mm == 0.0 {
        10.0
    } else {
        args.offset_mm
    };
    let text_pos = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5 + offset];
    DrawingDimensionDefinition::new(name, view.name.clone(), kind, a, b, text_pos, value_mm)
}

fn handle_add_radial(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: AddRadialDimensionArgs = decode_json(METHOD_DRAWING_DIMENSIONS_ADD_RADIAL, json)?;
    let sheet = doc.active_sheet();
    let view = find_view(doc, sheet, &args.view_name)?.clone();
    let name = next_dim_name(doc, sheet, &args.name);
    let def = build_radial_dim(name, &view, [args.pick_xmm, args.pick_ymm]);
    doc.add_drawing_dimension(sheet, def.clone())
        .map_err(|e| wire_err("addRadial", e))?;
    encode_json(&DimensionResult {
        dimension: to_dim_info(doc, &def),
    })
}

fn build_radial_dim(
    name: String,
    view: &DrawingBaseViewDefinition,
    pick: [f64; 2],
) -> DrawingDimensionDefinition {
    let center = [view.center_x_mm, view.center_y_mm];
    let r_mm = ((pick[0] - center[0]).hypot(pick[1] - center[1]) / safe_scale(view.scale)).max(1.0);
    DrawingDimensionDefinition::new(
        name,
        view.name.clone(),
        DrawingDimensionKind::Radius,
        center,
        pick,
        [pick[0] + 8.0, pick[1] + 8.0],
        r_mm,
    )
}

struct DimSetCtx<'a> {
    sheet: usize,
    view: &'a DrawingBaseViewDefinition,
    kind: DrawingDimensionKind,
    set_id: Option<&'a str>,
}

struct OrdinateCtx<'a> {
    sheet: usize,
    view: &'a DrawingBaseViewDefinition,
    origin_name: &'a str,
    set_id: &'a str,
    axis: DrawingOrdinateAxis,
    datum: [f64; 2],
}

fn handle_add_dim_set(
    doc: &mut DrawingDocument,
    json: &str,
    baseline: bool,
) -> Result<String, DomainError> {
    let args: AddDimensionSetArgs = decode_json("addDimensionSet", json)?;
    let sheet = doc.active_sheet();
    let view = find_view(doc, sheet, &args.view_name)?.clone();
    let kind = parse_linear_kind(&args.type_)?;
    let pts = parse_dim_set_points(&args)?;
    let created = create_dim_set_for_view(doc, sheet, &view, kind, &pts, baseline)?;
    encode_json(&DimensionSetResult {
        dimensions: Some(created),
    })
}

fn create_dim_set_for_view(
    doc: &mut DrawingDocument,
    sheet: usize,
    view: &DrawingBaseViewDefinition,
    kind: DrawingDimensionKind,
    pts: &[[f64; 2]],
    baseline: bool,
) -> Result<Vec<DrawingDimensionInfo>, DomainError> {
    let set_id = baseline.then(|| doc.next_baseline_set_id(sheet));
    let ctx = DimSetCtx {
        sheet,
        view,
        kind,
        set_id: set_id.as_deref(),
    };
    create_dim_set_items(doc, &ctx, pts, baseline)
}

fn parse_dim_set_points(args: &AddDimensionSetArgs) -> Result<Vec<[f64; 2]>, DomainError> {
    let pts = extract_point_pairs(args.points.as_deref().unwrap_or_default())?;
    if pts.len() < 2 {
        return Err(wire_err("addDimensionSet", "at least 2 pick points"));
    }
    Ok(pts)
}

fn create_dim_set_items(
    doc: &mut DrawingDocument,
    ctx: &DimSetCtx<'_>,
    pts: &[[f64; 2]],
    baseline: bool,
) -> Result<Vec<DrawingDimensionInfo>, DomainError> {
    let mut created = Vec::with_capacity(pts.len() - 1);
    for idx in 1..pts.len() {
        let a = if baseline { pts[0] } else { pts[idx - 1] };
        created.push(append_dim_set_item(doc, ctx, a, pts[idx], idx)?);
    }
    Ok(created)
}

fn append_dim_set_item(
    doc: &mut DrawingDocument,
    ctx: &DimSetCtx<'_>,
    a: [f64; 2],
    b: [f64; 2],
    idx: usize,
) -> Result<DrawingDimensionInfo, DomainError> {
    let name = doc.next_dimension_name(ctx.sheet);
    let val = measure_linear_mm(ctx.kind, a, b, ctx.view.scale);
    let text_pos = [
        (a[0] + b[0]) * 0.5,
        (a[1] + b[1]) * 0.5 + 8.0 * (idx as f64),
    ];
    let mut def =
        DrawingDimensionDefinition::new(name, ctx.view.name.clone(), ctx.kind, a, b, text_pos, val);
    def.baseline_set_id = ctx.set_id.map(str::to_owned);
    doc.add_drawing_dimension(ctx.sheet, def.clone())
        .map_err(|e| wire_err("addDimensionSet", e))?;
    Ok(to_dim_info(doc, &def))
}

fn handle_add_ordinate(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: AddOrdinateDimensionsArgs =
        decode_json(METHOD_DRAWING_DIMENSIONS_ADD_ORDINATE, json)?;
    let sheet = doc.active_sheet();
    let view = find_view(doc, sheet, &args.view_name)?.clone();
    let datum = parse_datum_point(args.datum.as_deref())?;
    let created = create_ordinate_set(doc, sheet, &view, datum, &args)?;
    encode_json(&DimensionSetResult {
        dimensions: Some(created),
    })
}

fn create_ordinate_set(
    doc: &mut DrawingDocument,
    sheet: usize,
    view: &DrawingBaseViewDefinition,
    datum: [f64; 2],
    args: &AddOrdinateDimensionsArgs,
) -> Result<Vec<DrawingDimensionInfo>, DomainError> {
    let origin_name = register_ordinate_origin(doc, sheet, &view.name, datum)?;
    let set_id = doc.next_ordinate_set_id(sheet);
    let axis = parse_ordinate_axis(&args.axis);
    let ctx = OrdinateCtx {
        sheet,
        view,
        origin_name: &origin_name,
        set_id: &set_id,
        axis,
        datum,
    };
    create_ordinate_items(doc, &ctx, args.points.as_deref().unwrap_or_default())
}

fn create_ordinate_items(
    doc: &mut DrawingDocument,
    ctx: &OrdinateCtx<'_>,
    raw_points: &[Option<Vec<f64>>],
) -> Result<Vec<DrawingDimensionInfo>, DomainError> {
    extract_point_pairs(raw_points)?
        .into_iter()
        .map(|pt| append_ordinate_item(doc, ctx, pt))
        .collect()
}

fn register_ordinate_origin(
    doc: &mut DrawingDocument,
    sheet: usize,
    view_name: &str,
    datum: [f64; 2],
) -> Result<String, DomainError> {
    let origin_name = doc.next_ordinate_origin_name(sheet);
    let origin = DrawingOrdinateOrigin::new(origin_name.clone(), view_name.to_owned(), datum);
    doc.add_ordinate_origin(sheet, origin)
        .map_err(|e| wire_err("addOrdinate", e))?;
    Ok(origin_name)
}

fn parse_datum_point(raw: Option<&[f64]>) -> Result<[f64; 2], DomainError> {
    let vals = raw.unwrap_or_default();
    if vals.len() < 2 {
        return Err(wire_err("addOrdinate", "datum [x, y] coordinates"));
    }
    Ok([vals[0], vals[1]])
}

fn parse_ordinate_axis(raw: &str) -> DrawingOrdinateAxis {
    match raw.trim().to_ascii_lowercase().as_str() {
        "vertical" | "y" => DrawingOrdinateAxis::Vertical,
        _ => DrawingOrdinateAxis::Horizontal,
    }
}

fn append_ordinate_item(
    doc: &mut DrawingDocument,
    ctx: &OrdinateCtx<'_>,
    pt: [f64; 2],
) -> Result<DrawingDimensionInfo, DomainError> {
    let name = doc.next_ordinate_dimension_name(ctx.sheet);
    let delta = match ctx.axis {
        DrawingOrdinateAxis::Horizontal => (pt[0] - ctx.datum[0]) / safe_scale(ctx.view.scale),
        DrawingOrdinateAxis::Vertical => (pt[1] - ctx.datum[1]) / safe_scale(ctx.view.scale),
    };
    let mut ord = DrawingOrdinateDimension::new(
        name,
        ctx.view.name.clone(),
        ctx.origin_name.to_owned(),
        ctx.axis,
        pt,
        [pt[0], pt[1] + 8.0],
        delta,
    );
    ord.ordinate_set_id = Some(ctx.set_id.to_owned());
    doc.add_ordinate_dimension(ctx.sheet, ord.clone())
        .map_err(|e| wire_err("addOrdinate", e))?;
    Ok(ordinate_to_info(doc, &ord))
}

fn handle_delete_dimension(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: DeleteDimensionArgs = decode_json(METHOD_DRAWING_DIMENSIONS_DELETE, json)?;
    let sheet = doc.active_sheet();
    let removed = doc
        .delete_drawing_dimension(sheet, &args.name)
        .map_err(|e| wire_err("deleteDimension", e))?
        || doc
            .delete_ordinate_dimension(sheet, &args.name)
            .map_err(|e| wire_err("deleteDimension", e))?;
    if !removed {
        return Err(wire_err(
            "deleteDimension",
            format!("existing dimension {:?}", args.name),
        ));
    }
    encode_json(&list_dimensions_result(doc))
}

fn handle_set_tolerance(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: SetDimensionToleranceArgs =
        decode_json(METHOD_DRAWING_DIMENSIONS_SET_TOLERANCE, json)?;
    let sheet = doc.active_sheet();
    let updated = edit_dimension(doc, sheet, &args.name, |dim| {
        dim.tolerance_method = map_tolerance_method(args.tolerance.type_.0);
        dim.upper_tolerance = args.tolerance.plus;
        dim.lower_tolerance = args.tolerance.minus;
        dim.hole_fit = args.tolerance.fit.clone();
        if args.tolerance.precision > 0 {
            dim.precision = Some(args.tolerance.precision as u8);
        }
    })?;
    encode_json(&DimensionResult {
        dimension: to_dim_info(doc, &updated),
    })
}

fn handle_set_inspection(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: SetDimensionInspectionArgs =
        decode_json(METHOD_DRAWING_DIMENSIONS_SET_INSPECTION, json)?;
    let sheet = doc.active_sheet();
    let updated = edit_dimension(doc, sheet, &args.name, |dim| {
        dim.inspection_enabled = args.inspection.shape.0 != 0;
        dim.inspection_shape = match args.inspection.shape.0 {
            0 => DrawingInspectionShape::None,
            2 => DrawingInspectionShape::Angular,
            _ => DrawingInspectionShape::Rounded,
        };
        dim.inspection_label = args.inspection.label.clone();
        dim.inspection_rate = args.inspection.rate.clone();
    })?;
    encode_json(&DimensionResult {
        dimension: to_dim_info(doc, &updated),
    })
}

fn handle_set_text_style(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: SetDimensionTextStyleArgs =
        decode_json(METHOD_DRAWING_DIMENSIONS_SET_TEXT_STYLE, json)?;
    let sheet = doc.active_sheet();
    let updated = edit_dimension(doc, sheet, &args.name, |dim| apply_text_style(dim, &args))?;
    encode_json(&DimensionResult {
        dimension: to_dim_info(doc, &updated),
    })
}

fn apply_text_style(dim: &mut DrawingDimensionDefinition, args: &SetDimensionTextStyleArgs) {
    let prefix = args.prefix.as_deref().map_or("", String::as_str);
    let suffix = args.suffix.as_deref().map_or("", String::as_str);
    if args.prefix.is_some() || args.suffix.is_some() {
        dim.text_template = format!("{prefix}<<>>{suffix}");
    }
    if let Some(ov) = args.override_text.as_deref() {
        dim.override_displayed_value = !ov.is_empty();
        dim.displayed_value_override = ov.clone();
    }
    if let Some(hide) = args.hide_value.as_deref().copied() {
        dim.hide_dimension_value = hide;
    }
    if let Some(dual) = args.dual_unit.as_deref().copied() {
        dim.dual_unit = dual;
    }
}

fn edit_dimension(
    doc: &mut DrawingDocument,
    sheet: usize,
    name: &str,
    mutate: impl FnOnce(&mut DrawingDimensionDefinition),
) -> Result<DrawingDimensionDefinition, DomainError> {
    let mut dim = doc
        .dimensions_on_sheet(sheet)
        .into_iter()
        .find(|d| d.name == name)
        .cloned()
        .ok_or_else(|| wire_err("dimension", format!("existing dimension {name:?}")))?;
    mutate(&mut dim);
    doc.update_drawing_dimension(sheet, dim.clone())
        .map_err(|e| wire_err("updateDimension", e))?;
    Ok(dim)
}

fn list_dimensions_result(doc: &DrawingDocument) -> ListDrawingDimensionsResult {
    let sheet = doc.active_sheet();
    let mut dims: Vec<DrawingDimensionInfo> = doc
        .dimensions_on_sheet(sheet)
        .into_iter()
        .map(|d| to_dim_info(doc, d))
        .collect();
    for ord in doc.ordinate_dimensions_on_sheet(sheet) {
        dims.push(ordinate_to_info(doc, ord));
    }
    ListDrawingDimensionsResult {
        dimensions: Some(dims),
    }
}
