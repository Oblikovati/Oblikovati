// SPDX-License-Identifier: GPL-2.0-only
//! DTO formatting, parsing, and measurement helpers for drawing dimension wire handlers.

use super::wire::wire_err;
use crate::model::{
    DrawingDimensionDefinition, DrawingDimensionKind, DrawingDocument, DrawingInspectionShape,
    DrawingOrdinateDimension, DrawingToleranceMethod,
};
use oblikovati_api::{
    types::{DimensionTolerance, DimensionToleranceType, InspectionDimension, InspectionShape},
    wire::DrawingDimensionInfo,
};
use oblikovati_foundation::DomainError;

pub(super) fn to_dim_info(
    doc: &DrawingDocument,
    dim: &DrawingDimensionDefinition,
) -> DrawingDimensionInfo {
    let style = doc.resolve_dimension_style(dim.style_name.as_deref());
    let kind_str = dim
        .wire_type
        .as_deref()
        .unwrap_or_else(|| dim_kind_str(dim.kind));
    let mut info = DrawingDimensionInfo {
        name: dim.name.clone(),
        type_: kind_str.into(),
        view_name: dim.view_name.clone(),
        value_mm: dim.model_value_mm,
        value_deg: dim.value_deg,
        text: format_dim_text(dim, kind_str, &style),
        curve_count: dim_curve_count(kind_str),
        retrieved: dim.retrieved_from.is_some(),
        retrieved_from: dim.retrieved_from.clone().unwrap_or_default(),
        ..DrawingDimensionInfo::default()
    };
    populate_dim_style_fields(&mut info, dim);
    info
}

pub(super) fn format_angular_deg(value_deg: f64) -> String {
    format!("{value_deg:.2}°")
}

fn format_dim_text(
    dim: &DrawingDimensionDefinition,
    kind_str: &str,
    style: &crate::model::DrawingDimensionStyle,
) -> String {
    if kind_str == "angular" && !dim.override_displayed_value && !dim.hide_dimension_value {
        return format_angular_deg(dim.value_deg);
    }
    dim.format(style).primary_text
}

fn dim_curve_count(kind_str: &str) -> i64 {
    match kind_str {
        "radius" | "diameter" => 2,
        "ordinate" => 1,
        _ => 3,
    }
}

fn populate_dim_style_fields(info: &mut DrawingDimensionInfo, dim: &DrawingDimensionDefinition) {
    let (prefix, suffix) = split_template(&dim.text_template);
    info.prefix = prefix.into();
    info.suffix = suffix.into();
    info.override_text = dim.displayed_value_override.clone();
    info.hide_value = dim.hide_dimension_value;
    info.tolerance = tolerance_dto(dim);
    info.inspection = inspection_dto(dim);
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

pub(super) fn ordinate_to_info(
    doc: &DrawingDocument,
    ord: &DrawingOrdinateDimension,
) -> DrawingDimensionInfo {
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

pub(super) fn parse_linear_kind(raw: &str) -> Result<DrawingDimensionKind, DomainError> {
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

pub(super) fn measure_linear_mm(
    kind: DrawingDimensionKind,
    a: [f64; 2],
    b: [f64; 2],
    scale: f64,
) -> f64 {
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

pub(super) fn extract_point_pairs(raw: &[Option<Vec<f64>>]) -> Result<Vec<[f64; 2]>, DomainError> {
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

pub(super) fn map_tolerance_method(raw: i32) -> DrawingToleranceMethod {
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
