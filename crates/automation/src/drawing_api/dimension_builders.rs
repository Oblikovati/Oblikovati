// SPDX-License-Identifier: GPL-2.0-only
//! Pure dimension builders for `drawingDimensions.*` add handlers.
use super::dimension_dto::{measure_linear, parse_linear_kind};
use oblikovati_api::{
    Error,
    wire::{
        AddAngularDimensionArgs, AddArcLengthDimensionArgs, AddLinearDimensionArgs,
        AddRadialDimensionArgs,
    },
};
use oblikovati_model::drawing::{
    DrawingBaseViewDefinition, DrawingDimensionDefinition, DrawingDimensionKind, DrawingDocument,
};

pub(super) fn build_linear(
    drawing: &DrawingDocument,
    args: &AddLinearDimensionArgs,
) -> Result<DrawingDimensionDefinition, Error> {
    let view = find_view(drawing, &args.view_name)?;
    let (kind, spelling) = parse_linear_kind(&args.type_)?;
    let a = [args.x1, args.y1];
    let b = [args.x2, args.y2];
    let value_mm = measure_linear(kind, a, b, view.scale);
    let offset = if args.offset_mm != 0.0 {
        args.offset_mm
    } else {
        10.0
    };
    let text_pos = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5 + offset];
    let mut dim =
        DrawingDimensionDefinition::new(&args.name, &view.name, kind, a, b, text_pos, value_mm);
    dim.wire_type = Some(spelling.into());
    Ok(dim)
}

pub(super) fn build_radial(
    drawing: &DrawingDocument,
    args: &AddRadialDimensionArgs,
) -> Result<DrawingDimensionDefinition, Error> {
    let view = find_view(drawing, &args.view_name)?;
    let wire_type = match args.type_.as_str() {
        "" | "radius" => "radius",
        "diameter" => "diameter",
        other => {
            return Err(Error(format!(
                "drawing: radial dimension type {other:?} must be radius|diameter"
            )));
        }
    };
    let center = [view.center_x_mm, view.center_y_mm];
    let pick = [args.pick_xmm, args.pick_ymm];
    let dist = ((pick[0] - center[0]).powi(2) + (pick[1] - center[1]).powi(2)).sqrt();
    let radius_mm = (dist.max(1.0)) / view.scale.max(1e-6);
    let value_mm = if wire_type == "diameter" {
        radius_mm * 2.0
    } else {
        radius_mm
    };
    let mut dim = DrawingDimensionDefinition::new(
        &args.name,
        &view.name,
        DrawingDimensionKind::Radius,
        center,
        pick,
        [pick[0] + 8.0, pick[1] + 8.0],
        value_mm,
    );
    dim.wire_type = Some(wire_type.into());
    Ok(dim)
}

pub(super) fn build_angular(
    drawing: &DrawingDocument,
    args: &AddAngularDimensionArgs,
) -> Result<DrawingDimensionDefinition, Error> {
    let view = find_view(drawing, &args.view_name)?;
    let a = [args.x1 - view.center_x_mm, args.y1 - view.center_y_mm];
    let b = [args.x2 - view.center_x_mm, args.y2 - view.center_y_mm];
    let len_a = (a[0] * a[0] + a[1] * a[1]).sqrt();
    let len_b = (b[0] * b[0] + b[1] * b[1]).sqrt();
    let angle_deg = if len_a > 1e-6 && len_b > 1e-6 {
        let cos = ((a[0] * b[0] + a[1] * b[1]) / (len_a * len_b)).clamp(-1.0, 1.0);
        cos.acos().to_degrees()
    } else {
        90.0
    };
    let mut dim = DrawingDimensionDefinition::new(
        &args.name,
        &view.name,
        DrawingDimensionKind::LinearAligned,
        [args.x1, args.y1],
        [args.x2, args.y2],
        [(args.x1 + args.x2) * 0.5, (args.y1 + args.y2) * 0.5 + 8.0],
        0.0,
    );
    dim.wire_type = Some("angular".into());
    dim.value_deg = angle_deg;
    Ok(dim)
}

pub(super) fn build_arc_length(
    drawing: &DrawingDocument,
    args: &AddArcLengthDimensionArgs,
) -> Result<DrawingDimensionDefinition, Error> {
    let view = find_view(drawing, &args.view_name)?;
    let center = [view.center_x_mm, view.center_y_mm];
    let pick = [args.pick_xmm, args.pick_ymm];
    let r = ((pick[0] - center[0]).powi(2) + (pick[1] - center[1]).powi(2))
        .sqrt()
        .max(1.0)
        / view.scale.max(1e-6);
    let arc_len = std::f64::consts::FRAC_PI_2 * r;
    let mut dim = DrawingDimensionDefinition::new(
        &args.name,
        &view.name,
        DrawingDimensionKind::LinearAligned,
        center,
        pick,
        [pick[0] + 6.0, pick[1] + 6.0],
        arc_len,
    );
    dim.wire_type = Some("arcLength".into());
    Ok(dim)
}

pub(super) fn find_view<'a>(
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
