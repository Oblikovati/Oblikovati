// SPDX-License-Identifier: GPL-2.0-only
//! Wire DTO conversion and argument parsing for `drawingDimensions.*`.
use oblikovati_api::{
    Error,
    types::{
        ANGULAR_ENDS_INSPECTION_BORDER, DEVIATION_TOLERANCE, DimensionTolerance, FITS_TOLERANCE,
        InspectionDimension, LIMITS_TOLERANCE, NO_INSPECTION_BORDER, NO_TOLERANCE,
        ROUNDED_ENDS_INSPECTION_BORDER, SYMMETRIC_TOLERANCE,
    },
    wire::{
        AddDimensionSetArgs, AddOrdinateDimensionsArgs, DrawingDimensionInfo,
        ListDrawingDimensionsResult,
    },
};
use oblikovati_model::drawing::{
    DrawingDimensionDefinition, DrawingDimensionKind, DrawingDimensionStyle, DrawingDocument,
    DrawingInspectionShape, DrawingToleranceMethod,
};

pub(super) fn list_dimensions_result(drawing: &DrawingDocument) -> ListDrawingDimensionsResult {
    let dims = drawing.dimensions_on_sheet(drawing.active_sheet());
    if dims.is_empty() {
        return ListDrawingDimensionsResult { dimensions: None };
    }
    ListDrawingDimensionsResult {
        dimensions: Some(
            dims.into_iter()
                .map(|dim| {
                    let style = drawing.resolve_dimension_style(dim.style_name.as_deref());
                    dimension_info_with_style(dim, Some(&style))
                })
                .collect(),
        ),
    }
}

pub(super) fn dimension_info(dim: &DrawingDimensionDefinition) -> DrawingDimensionInfo {
    dimension_info_with_style(dim, None)
}

fn dimension_info_with_style(
    dim: &DrawingDimensionDefinition,
    style: Option<&DrawingDimensionStyle>,
) -> DrawingDimensionInfo {
    let type_str = dim
        .wire_type
        .as_deref()
        .unwrap_or(match dim.kind {
            DrawingDimensionKind::LinearHorizontal => "horizontal",
            DrawingDimensionKind::LinearVertical => "vertical",
            DrawingDimensionKind::LinearAligned | DrawingDimensionKind::LinearRotated => "aligned",
            DrawingDimensionKind::Radius => "radius",
        })
        .to_owned();
    let curve_count = match type_str.as_str() {
        "radius" | "diameter" => 2,
        "ordinate" => 1,
        _ => 3,
    };
    let text = format_wire_text(dim, &type_str, style);
    let tolerance = wire_tolerance(dim).map(Box::new);
    let inspection = wire_inspection(dim).map(Box::new);
    let retrieved_from = dim.retrieved_from.clone().unwrap_or_default();
    DrawingDimensionInfo {
        name: dim.name.clone(),
        type_: type_str,
        view_name: dim.view_name.clone(),
        value_mm: dim.model_value_mm,
        value_deg: dim.value_deg,
        text,
        curve_count,
        prefix: dim.prefix.clone(),
        suffix: dim.suffix.clone(),
        override_text: if dim.override_displayed_value {
            dim.displayed_value_override.clone()
        } else {
            String::new()
        },
        hide_value: dim.hide_dimension_value,
        dual_unit: dim.dual_unit,
        tolerance,
        inspection,
        retrieved: dim.retrieved_from.is_some(),
        retrieved_from,
    }
}

fn format_wire_text(
    dim: &DrawingDimensionDefinition,
    type_str: &str,
    style: Option<&DrawingDimensionStyle>,
) -> String {
    if dim.override_displayed_value && !dim.displayed_value_override.is_empty() {
        return dim.displayed_value_override.clone();
    }
    let mut out = String::new();
    out.push_str(&dim.prefix);
    if !dim.hide_dimension_value {
        let linear = style.map_or(dim.model_value_mm, |s| {
            s.linear_unit.from_mm(dim.model_value_mm)
        });
        let unit_suffix = style
            .filter(|s| s.unit_string && type_str != "angular")
            .map(|s| format!(" {}", s.linear_unit.suffix()))
            .unwrap_or_default();
        let base = match type_str {
            "angular" => format!("{:.2}°", dim.value_deg),
            "radius" => format!("R{linear:.2}{unit_suffix}"),
            "diameter" => format!("Ø{linear:.2}{unit_suffix}"),
            _ => format!("{linear:.2}{unit_suffix}"),
        };
        out.push_str(&base);
        if dim.dual_unit && type_str != "angular" {
            let inches = dim.model_value_mm / 25.4;
            out.push_str(&format!(" [{inches:.3} in]"));
        }
    }
    out.push_str(&dim.suffix);
    out
}

fn wire_tolerance(dim: &DrawingDimensionDefinition) -> Option<DimensionTolerance> {
    let type_ = match dim.tolerance_method {
        DrawingToleranceMethod::Default => return None,
        DrawingToleranceMethod::Symmetric => SYMMETRIC_TOLERANCE,
        DrawingToleranceMethod::Deviation => DEVIATION_TOLERANCE,
        DrawingToleranceMethod::LimitsStacked | DrawingToleranceMethod::LimitsLinear => {
            LIMITS_TOLERANCE
        }
        DrawingToleranceMethod::LimitsFitsStacked
        | DrawingToleranceMethod::LimitsFitsLinear
        | DrawingToleranceMethod::LimitsFitsShowSize
        | DrawingToleranceMethod::LimitsFitsShowTolerance => FITS_TOLERANCE,
        _ => return None,
    };
    Some(DimensionTolerance {
        type_,
        plus: dim.upper_tolerance,
        minus: dim.lower_tolerance,
        fit: if type_ == FITS_TOLERANCE {
            dim.hole_fit.clone()
        } else {
            String::new()
        },
        precision: i64::from(dim.tolerance_precision),
    })
}

pub(super) fn apply_wire_tolerance(
    dim: &mut DrawingDimensionDefinition,
    tol: &DimensionTolerance,
) -> Result<(), Error> {
    if !tol.plus.is_finite() || !tol.minus.is_finite() {
        return Err(Error(
            "drawing tolerance: expected finite plus/minus".into(),
        ));
    }
    if tol.type_ == NO_TOLERANCE {
        dim.tolerance_method = DrawingToleranceMethod::Default;
        dim.upper_tolerance = 0.0;
        dim.lower_tolerance = 0.0;
    } else if tol.type_ == SYMMETRIC_TOLERANCE {
        dim.tolerance_method = DrawingToleranceMethod::Symmetric;
        dim.upper_tolerance = tol.plus.abs();
        dim.lower_tolerance = tol.plus.abs();
    } else if tol.type_ == DEVIATION_TOLERANCE {
        dim.tolerance_method = DrawingToleranceMethod::Deviation;
        dim.upper_tolerance = tol.plus;
        dim.lower_tolerance = tol.minus;
    } else if tol.type_ == LIMITS_TOLERANCE {
        dim.tolerance_method = DrawingToleranceMethod::LimitsStacked;
        dim.upper_tolerance = tol.plus;
        dim.lower_tolerance = tol.minus;
    } else if tol.type_ == FITS_TOLERANCE {
        dim.tolerance_method = DrawingToleranceMethod::LimitsFitsStacked;
        dim.hole_fit = tol.fit.clone();
        dim.upper_tolerance = tol.plus;
        dim.lower_tolerance = tol.minus;
    } else {
        return Err(Error(format!(
            "drawing: unknown tolerance type {:?}",
            tol.type_
        )));
    }
    if tol.precision > 0 {
        dim.tolerance_precision = (tol.precision as u8).min(8);
    }
    Ok(())
}

fn wire_inspection(dim: &DrawingDimensionDefinition) -> Option<InspectionDimension> {
    if !dim.inspection_enabled || dim.inspection_shape == DrawingInspectionShape::None {
        return None;
    }
    let shape = match dim.inspection_shape {
        DrawingInspectionShape::Rounded => ROUNDED_ENDS_INSPECTION_BORDER,
        DrawingInspectionShape::Angular => ANGULAR_ENDS_INSPECTION_BORDER,
        DrawingInspectionShape::None => NO_INSPECTION_BORDER,
    };
    Some(InspectionDimension {
        shape,
        label: dim.inspection_label.clone(),
        rate: dim.inspection_rate.clone(),
    })
}

pub(super) fn apply_wire_inspection(
    dim: &mut DrawingDimensionDefinition,
    ins: &InspectionDimension,
) -> Result<(), Error> {
    if ins.shape == NO_INSPECTION_BORDER {
        dim.inspection_enabled = false;
        dim.inspection_shape = DrawingInspectionShape::None;
        dim.inspection_label.clear();
        dim.inspection_rate.clear();
        return Ok(());
    }
    dim.inspection_shape = if ins.shape == ROUNDED_ENDS_INSPECTION_BORDER {
        DrawingInspectionShape::Rounded
    } else if ins.shape == ANGULAR_ENDS_INSPECTION_BORDER {
        DrawingInspectionShape::Angular
    } else {
        return Err(Error(format!(
            "drawing: unknown inspection border shape {:?}",
            ins.shape
        )));
    };
    dim.inspection_enabled = true;
    dim.inspection_label = ins.label.clone();
    dim.inspection_rate = ins.rate.clone();
    Ok(())
}

pub(super) fn parse_linear_kind(raw: &str) -> Result<(DrawingDimensionKind, &'static str), Error> {
    match raw {
        "" | "aligned" => Ok((DrawingDimensionKind::LinearAligned, "aligned")),
        "horizontal" => Ok((DrawingDimensionKind::LinearHorizontal, "horizontal")),
        "vertical" => Ok((DrawingDimensionKind::LinearVertical, "vertical")),
        other => Err(Error(format!(
            "drawing: unknown dimension type {other:?} (want aligned|horizontal|vertical)"
        ))),
    }
}

pub(super) fn measure_linear(
    kind: DrawingDimensionKind,
    a: [f64; 2],
    b: [f64; 2],
    scale: f64,
) -> f64 {
    let sheet_dist = match kind {
        DrawingDimensionKind::LinearHorizontal => (b[0] - a[0]).abs(),
        DrawingDimensionKind::LinearVertical => (b[1] - a[1]).abs(),
        _ => ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt(),
    };
    let s = if scale > 0.0 { scale } else { 1.0 };
    sheet_dist / s
}

pub(super) fn parse_set_points(
    args: &AddDimensionSetArgs,
) -> Result<(DrawingDimensionKind, &'static str, Vec<[f64; 2]>), Error> {
    let (kind, spelling) = parse_linear_kind(&args.type_)?;
    let pts = parse_point_list(args.points.as_deref())?;
    if pts.len() < 2 {
        return Err(Error(
            "drawing: dimension set requires at least 2 points".into(),
        ));
    }
    Ok((kind, spelling, pts))
}

pub(super) struct ParsedOrdinateArgs {
    pub horizontal: bool,
    pub datum: [f64; 2],
    pub points: Vec<[f64; 2]>,
}

pub(super) fn parse_ordinate_args(
    args: &AddOrdinateDimensionsArgs,
) -> Result<ParsedOrdinateArgs, Error> {
    if !matches!(args.axis.as_str(), "" | "horizontal" | "vertical") {
        return Err(Error(format!(
            "drawing: ordinate axis {:?} must be horizontal|vertical",
            args.axis
        )));
    }
    let datum = match args.datum.as_deref() {
        Some([x, y]) if x.is_finite() && y.is_finite() => [*x, *y],
        _ => return Err(Error("drawing: datum must be [x,y]".into())),
    };
    let points = parse_point_list(args.points.as_deref())?;
    if points.is_empty() {
        return Err(Error(
            "drawing: ordinate set requires at least 1 measured point".into(),
        ));
    }
    Ok(ParsedOrdinateArgs {
        horizontal: args.axis != "vertical",
        datum,
        points,
    })
}

fn parse_point_list(raw: Option<&[Option<Vec<f64>>]>) -> Result<Vec<[f64; 2]>, Error> {
    let list = raw.unwrap_or_default();
    let mut out = Vec::with_capacity(list.len());
    for (idx, item) in list.iter().enumerate() {
        match item.as_deref() {
            Some([x, y]) if x.is_finite() && y.is_finite() => out.push([*x, *y]),
            _ => {
                return Err(Error(format!("drawing: point {idx} must be finite [x,y]")));
            }
        }
    }
    Ok(out)
}
