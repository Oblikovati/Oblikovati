// SPDX-License-Identifier: GPL-2.0-only
//! Drawing dimension wire handlers (`addLinear`, `addRadial`, `addBaseline`, `addChain`,
//! `addOrdinate`, `list`, `delete`, `setTolerance`, `setInspection`, `setTextStyle`) (#4301).

use crate::{
    model::{
        DrawingDimensionDefinition, DrawingDimensionKind, DrawingDocument, DrawingInspectionShape,
        DrawingOrdinateAxis, DrawingOrdinateDimension, DrawingOrdinateOrigin,
        DrawingToleranceMethod,
    },
    slices::wire::{decode_json, encode_json, find_view, wire_err},
};
use oblikovati_api::{
    types::{DimensionTolerance, DimensionToleranceType, InspectionDimension, InspectionShape},
    wire::{
        AddDimensionSetArgs, AddLinearDimensionArgs, AddOrdinateDimensionsArgs,
        AddRadialDimensionArgs, DeleteDimensionArgs, DimensionResult, DimensionSetResult,
        DrawingDimensionInfo, ListDrawingDimensionsResult, METHOD_DRAWING_DIMENSIONS_ADD_BASELINE,
        METHOD_DRAWING_DIMENSIONS_ADD_CHAIN, METHOD_DRAWING_DIMENSIONS_ADD_LINEAR,
        METHOD_DRAWING_DIMENSIONS_ADD_ORDINATE, METHOD_DRAWING_DIMENSIONS_ADD_RADIAL,
        METHOD_DRAWING_DIMENSIONS_DELETE, METHOD_DRAWING_DIMENSIONS_LIST,
        METHOD_DRAWING_DIMENSIONS_SET_INSPECTION, METHOD_DRAWING_DIMENSIONS_SET_TEXT_STYLE,
        METHOD_DRAWING_DIMENSIONS_SET_TOLERANCE, SetDimensionInspectionArgs,
        SetDimensionTextStyleArgs, SetDimensionToleranceArgs,
    },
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
    let a = [args.x1, args.y1];
    let b = [args.x2, args.y2];
    let value_mm = measure_linear_mm(kind, a, b, view.scale);
    let offset = if args.offset_mm == 0.0 {
        10.0
    } else {
        args.offset_mm
    };
    let text_pos = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5 + offset];
    let def = DrawingDimensionDefinition::new(name, view.name, kind, a, b, text_pos, value_mm);
    doc.add_drawing_dimension(sheet, def.clone())
        .map_err(|e| wire_err("addLinear", e))?;
    encode_json(&DimensionResult {
        dimension: to_dim_info(doc, &def),
    })
}

fn handle_add_radial(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: AddRadialDimensionArgs = decode_json(METHOD_DRAWING_DIMENSIONS_ADD_RADIAL, json)?;
    let sheet = doc.active_sheet();
    let view = find_view(doc, sheet, &args.view_name)?.clone();
    let name = next_dim_name(doc, sheet, &args.name);
    let center = [view.center_x_mm, view.center_y_mm];
    let pick = [args.pick_xmm, args.pick_ymm];
    let r_mm = ((pick[0] - center[0]).hypot(pick[1] - center[1]) / safe_scale(view.scale)).max(1.0);
    let def = DrawingDimensionDefinition::new(
        name,
        view.name,
        DrawingDimensionKind::Radius,
        center,
        pick,
        [pick[0] + 8.0, pick[1] + 8.0],
        r_mm,
    );
    doc.add_drawing_dimension(sheet, def.clone())
        .map_err(|e| wire_err("addRadial", e))?;
    encode_json(&DimensionResult {
        dimension: to_dim_info(doc, &def),
    })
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
    let pts = extract_point_pairs(args.points.as_deref().unwrap_or_default())?;
    if pts.len() < 2 {
        return Err(wire_err("addDimensionSet", "at least 2 pick points"));
    }
    let set_id = doc.next_baseline_set_id(sheet);
    let mut created = Vec::new();
    for idx in 1..pts.len() {
        let a = if baseline { pts[0] } else { pts[idx - 1] };
        let b = pts[idx];
        let name = doc.next_dimension_name(sheet);
        let val = measure_linear_mm(kind, a, b, view.scale);
        let text_pos = [
            (a[0] + b[0]) * 0.5,
            (a[1] + b[1]) * 0.5 + 8.0 * (idx as f64),
        ];
        let mut def =
            DrawingDimensionDefinition::new(name, view.name.clone(), kind, a, b, text_pos, val);
        if baseline {
            def.baseline_set_id = Some(set_id.clone());
        }
        doc.add_drawing_dimension(sheet, def.clone())
            .map_err(|e| wire_err("addDimensionSet", e))?;
        created.push(to_dim_info(doc, &def));
    }
    encode_json(&DimensionSetResult {
        dimensions: Some(created),
    })
}

fn handle_add_ordinate(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: AddOrdinateDimensionsArgs =
        decode_json(METHOD_DRAWING_DIMENSIONS_ADD_ORDINATE, json)?;
    let sheet = doc.active_sheet();
    let view = find_view(doc, sheet, &args.view_name)?.clone();
    let datum_vec = args.datum.as_deref().unwrap_or_default();
    if datum_vec.len() < 2 {
        return Err(wire_err("addOrdinate", "datum [x, y] coordinates"));
    }
    let datum = [datum_vec[0], datum_vec[1]];
    let axis = match args.axis.trim().to_ascii_lowercase().as_str() {
        "vertical" | "y" => DrawingOrdinateAxis::Vertical,
        _ => DrawingOrdinateAxis::Horizontal,
    };
    let origin_name = doc.next_ordinate_origin_name(sheet);
    let origin = DrawingOrdinateOrigin::new(origin_name.clone(), view.name.clone(), datum);
    doc.add_ordinate_origin(sheet, origin)
        .map_err(|e| wire_err("addOrdinate", e))?;
    let pts = extract_point_pairs(args.points.as_deref().unwrap_or_default())?;
    let set_id = doc.next_ordinate_set_id(sheet);
    let mut created = Vec::new();
    for pt in pts {
        let name = doc.next_ordinate_dimension_name(sheet);
        let delta = match axis {
            DrawingOrdinateAxis::Horizontal => (pt[0] - datum[0]) / safe_scale(view.scale),
            DrawingOrdinateAxis::Vertical => (pt[1] - datum[1]) / safe_scale(view.scale),
        };
        let mut ord = DrawingOrdinateDimension::new(
            name,
            view.name.clone(),
            origin_name.clone(),
            axis,
            pt,
            [pt[0], pt[1] + 8.0],
            delta,
        );
        ord.ordinate_set_id = Some(set_id.clone());
        doc.add_ordinate_dimension(sheet, ord.clone())
            .map_err(|e| wire_err("addOrdinate", e))?;
        created.push(ordinate_to_info(doc, &ord));
    }
    encode_json(&DimensionSetResult {
        dimensions: Some(created),
    })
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
    let updated = edit_dimension(doc, sheet, &args.name, |dim| {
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
    })?;
    encode_json(&DimensionResult {
        dimension: to_dim_info(doc, &updated),
    })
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

pub(super) fn to_dim_info(
    doc: &DrawingDocument,
    dim: &DrawingDimensionDefinition,
) -> DrawingDimensionInfo {
    let style = doc.resolve_dimension_style(dim.style_name.as_deref());
    let formatted = dim.format(&style);
    let (prefix, suffix) = split_template(&dim.text_template);
    DrawingDimensionInfo {
        name: dim.name.clone(),
        type_: dim
            .wire_type
            .clone()
            .unwrap_or_else(|| dim_kind_str(dim.kind).into()),
        view_name: dim.view_name.clone(),
        value_mm: dim.model_value_mm,
        value_deg: dim.value_deg,
        text: formatted.primary_text,
        curve_count: 3,
        prefix: prefix.into(),
        suffix: suffix.into(),
        override_text: dim.displayed_value_override.clone(),
        hide_value: dim.hide_dimension_value,
        tolerance: tolerance_dto(dim),
        inspection: inspection_dto(dim),
        ..DrawingDimensionInfo::default()
    }
}

fn split_template(template: &str) -> (&str, &str) {
    template.split_once("<<>>").unwrap_or(("", ""))
}

fn tolerance_dto(dim: &DrawingDimensionDefinition) -> Option<Box<DimensionTolerance>> {
    if dim.tolerance_method == DrawingToleranceMethod::Default {
        return None;
    }
    Some(Box::new(DimensionTolerance {
        type_: DimensionToleranceType(tolerance_method_code(dim.tolerance_method)),
        plus: dim.upper_tolerance,
        minus: dim.lower_tolerance,
        fit: dim.hole_fit.clone(),
        precision: i64::from(dim.precision.unwrap_or(dim.tolerance_precision)),
    }))
}

fn inspection_dto(dim: &DrawingDimensionDefinition) -> Option<Box<InspectionDimension>> {
    if !dim.inspection_enabled || dim.inspection_shape == DrawingInspectionShape::None {
        return None;
    }
    let code = match dim.inspection_shape {
        DrawingInspectionShape::Angular => 2,
        DrawingInspectionShape::Rounded => 1,
        DrawingInspectionShape::None => 0,
    };
    Some(Box::new(InspectionDimension {
        shape: InspectionShape(code),
        label: dim.inspection_label.clone(),
        rate: dim.inspection_rate.clone(),
    }))
}

fn tolerance_method_code(method: DrawingToleranceMethod) -> i32 {
    match method {
        DrawingToleranceMethod::Default => 0,
        DrawingToleranceMethod::Symmetric => 1,
        DrawingToleranceMethod::Deviation => 2,
        DrawingToleranceMethod::LimitsStacked => 3,
        DrawingToleranceMethod::Basic => 4,
        DrawingToleranceMethod::Reference => 5,
        _ => 1,
    }
}

fn ordinate_to_info(doc: &DrawingDocument, ord: &DrawingOrdinateDimension) -> DrawingDimensionInfo {
    let style = doc.resolve_dimension_style(ord.style_name.as_deref());
    DrawingDimensionInfo {
        name: ord.name.clone(),
        type_: "ordinate".into(),
        view_name: ord.view_name.clone(),
        value_mm: ord.display_value_mm(),
        text: ord.format(&style),
        curve_count: 1,
        ..DrawingDimensionInfo::default()
    }
}

fn parse_linear_kind(raw: &str) -> Result<DrawingDimensionKind, DomainError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "aligned" => Ok(DrawingDimensionKind::LinearAligned),
        "horizontal" => Ok(DrawingDimensionKind::LinearHorizontal),
        "vertical" => Ok(DrawingDimensionKind::LinearVertical),
        other => Err(wire_err(
            "dimensionType",
            format!("aligned|horizontal|vertical, got {other:?}"),
        )),
    }
}

fn dim_kind_str(kind: DrawingDimensionKind) -> &'static str {
    match kind {
        DrawingDimensionKind::LinearHorizontal => "horizontal",
        DrawingDimensionKind::LinearVertical => "vertical",
        DrawingDimensionKind::LinearAligned | DrawingDimensionKind::LinearRotated => "aligned",
        DrawingDimensionKind::Radius => "radius",
    }
}

pub(super) fn safe_scale(scale: f64) -> f64 {
    if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    }
}

fn measure_linear_mm(kind: DrawingDimensionKind, a: [f64; 2], b: [f64; 2], scale: f64) -> f64 {
    let s = safe_scale(scale);
    let raw = match kind {
        DrawingDimensionKind::LinearHorizontal => (b[0] - a[0]).abs(),
        DrawingDimensionKind::LinearVertical => (b[1] - a[1]).abs(),
        _ => (b[0] - a[0]).hypot(b[1] - a[1]),
    };
    raw / s
}

pub(super) fn next_dim_name(doc: &DrawingDocument, sheet: usize, requested: &str) -> String {
    if requested.trim().is_empty() {
        doc.next_dimension_name(sheet)
    } else {
        requested.to_owned()
    }
}

fn extract_point_pairs(raw: &[Option<Vec<f64>>]) -> Result<Vec<[f64; 2]>, DomainError> {
    let mut out = Vec::with_capacity(raw.len());
    for entry in raw {
        let Some(coords) = entry else { continue };
        if coords.len() < 2 || !coords[0].is_finite() || !coords[1].is_finite() {
            return Err(wire_err("points", "finite [x, y] pairs"));
        }
        out.push([coords[0], coords[1]]);
    }
    Ok(out)
}

fn map_tolerance_method(raw: i32) -> DrawingToleranceMethod {
    match raw {
        0 => DrawingToleranceMethod::Default,
        1 => DrawingToleranceMethod::Symmetric,
        2 => DrawingToleranceMethod::Deviation,
        3 => DrawingToleranceMethod::LimitsStacked,
        4 => DrawingToleranceMethod::Basic,
        5 => DrawingToleranceMethod::Reference,
        _ => DrawingToleranceMethod::Symmetric,
    }
}
