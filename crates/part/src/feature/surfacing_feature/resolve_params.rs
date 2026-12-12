// SPDX-License-Identifier: GPL-2.0-only
//! Parametric expression evaluation and scalar application onto `SurfacingOperation`
//! (#4248, #4249, #4251, #4252, #4253, #4261).

use super::SurfacingOperation;
use crate::parameter::ParameterCollection;
use crate::quantity::{Dimension, Quantity};
use crate::surfacing::primary_surfaces::{SkinCrownMode, SkinOptions};
use std::collections::BTreeMap;

/// Evaluate `parameter_expressions` against `parameters` and apply each scalar onto `op`.
///
/// # Example
/// ```no_run
/// // Evaluates `"radius" => "5 mm"` against a Part `ParameterCollection` and writes onto `op`.
/// ```
pub fn apply_parameter_expressions(
    op: &mut SurfacingOperation,
    expressions: &BTreeMap<String, String>,
    parameters: &ParameterCollection<u64>,
) -> Result<(), String> {
    let scale = parameters.units().working_scale();
    for (key, expr) in expressions {
        let qty = parameters
            .evaluate_expression(expr)
            .map_err(|e| format!("surfacing parameter expression {key:?} = {expr:?}: {e}"))?;
        apply_single_parameter(op, key.trim(), qty, scale);
    }
    Ok(())
}

fn quantity_to_cm(qty: Quantity, working_scale: f64) -> f64 {
    match qty.dimension {
        Dimension::Length => qty.value * working_scale,
        _ => qty.value,
    }
}

fn quantity_to_deg(qty: Quantity) -> f64 {
    match qty.dimension {
        Dimension::Angle => qty.value.to_degrees(),
        _ => qty.value,
    }
}

fn apply_single_parameter(op: &mut SurfacingOperation, key: &str, qty: Quantity, scale: f64) {
    let cm = quantity_to_cm(qty, scale);
    if apply_primary_parameter(op, key, qty, cm) {
        return;
    }
    if apply_blend_or_modify_parameter(op, key, qty, cm) {
        return;
    }
    apply_primitive_parameter(op, key, cm);
}

fn apply_skin_crown(options: &mut Option<SkinOptions>, qty: Quantity, cm: f64) {
    let opts = options.get_or_insert_with(SkinOptions::default);
    opts.crown = match (opts.crown, qty.dimension) {
        (_, Dimension::Length) | (SkinCrownMode::Absolute(_), _) => SkinCrownMode::Absolute(cm),
        _ => SkinCrownMode::Proportional(qty.value),
    };
}

fn apply_primary_parameter(op: &mut SurfacingOperation, key: &str, qty: Quantity, cm: f64) -> bool {
    match (op, key) {
        (SurfacingOperation::Skin { options, .. }, "crown") => apply_skin_crown(options, qty, cm),
        (SurfacingOperation::Rail { crown, .. }, "crown")
        | (SurfacingOperation::Square { crown, .. }, "crown") => *crown = cm,
        (SurfacingOperation::Revolve { angle_rad, .. }, "angle" | "angleRad") => {
            *angle_rad = qty.value;
        }
        _ => return false,
    }
    true
}

fn apply_blend_or_modify_parameter(
    op: &mut SurfacingOperation,
    key: &str,
    qty: Quantity,
    cm: f64,
) -> bool {
    if apply_blend_flange_parameter(op, key, qty, cm) {
        return true;
    }
    apply_surface_modify_parameter(op, key, qty, cm)
}

fn apply_blend_flange_parameter(
    op: &mut SurfacingOperation,
    key: &str,
    qty: Quantity,
    cm: f64,
) -> bool {
    match (op, key) {
        (SurfacingOperation::FreeformBlend { spec }, "crown") => spec.crown = cm,
        (SurfacingOperation::FreeformBlend { spec }, "scaleA") => spec.scale_a = qty.value,
        (SurfacingOperation::FreeformBlend { spec }, "scaleB") => spec.scale_b = qty.value,
        (SurfacingOperation::Flange { spec }, "crown") => spec.crown = cm,
        (SurfacingOperation::Flange { spec }, "length" | "height") => spec.length = cm,
        (SurfacingOperation::Flange { spec }, "angle" | "draftAngleDeg" | "draftAngle") => {
            spec.draft_angle_deg = quantity_to_deg(qty);
        }
        (SurfacingOperation::SurfaceFillet { spec }, "radius") => spec.radius = cm,
        (SurfacingOperation::SurfaceFillet { spec }, "formFactor") => spec.form_factor = qty.value,
        _ => return false,
    }
    true
}

fn apply_surface_modify_parameter(
    op: &mut SurfacingOperation,
    key: &str,
    qty: Quantity,
    cm: f64,
) -> bool {
    match (op, key) {
        (SurfacingOperation::SurfaceOffset { distance, .. }, "distance") => *distance = cm,
        (
            SurfacingOperation::ExtendSurface {
                distance, percent, ..
            },
            "distance",
        ) => {
            *distance = Some(cm);
            *percent = None;
        }
        (
            SurfacingOperation::ExtendSurface {
                distance, percent, ..
            },
            "percent",
        ) => {
            *percent = Some(qty.value);
            *distance = None;
        }
        (SurfacingOperation::AlignSurface { gap, .. }, "gap") => *gap = Some(qty.value),
        (
            SurfacingOperation::FairSurface {
                smoothing_factor, ..
            },
            "smoothingFactor",
        ) => {
            *smoothing_factor = qty.value;
        }
        (SurfacingOperation::DeformSurface { magnitude, .. }, "magnitude") => *magnitude = cm,
        _ => return false,
    }
    true
}

fn apply_primitive_parameter(op: &mut SurfacingOperation, key: &str, cm: f64) {
    match (op, key) {
        (SurfacingOperation::PrimitivePlane { width, .. }, "width") => *width = cm,
        (SurfacingOperation::PrimitivePlane { height, .. }, "height")
        | (SurfacingOperation::PrimitiveCylinder { height, .. }, "height")
        | (SurfacingOperation::PrimitiveCone { height, .. }, "height") => *height = cm,
        (SurfacingOperation::PrimitiveCylinder { radius, .. }, "radius")
        | (SurfacingOperation::PrimitiveSphere { radius, .. }, "radius") => *radius = cm,
        (SurfacingOperation::PrimitiveCone { bottom_radius, .. }, "bottomRadius") => {
            *bottom_radius = cm;
        }
        (SurfacingOperation::PrimitiveCone { top_radius, .. }, "topRadius") => *top_radius = cm,
        (SurfacingOperation::PrimitiveTorus { major_radius, .. }, "majorRadius") => {
            *major_radius = cm;
        }
        (SurfacingOperation::PrimitiveTorus { minor_radius, .. }, "minorRadius") => {
            *minor_radius = cm;
        }
        (SurfacingOperation::PrimitiveCube { size_x, .. }, "sizeX" | "width") => *size_x = cm,
        (SurfacingOperation::PrimitiveCube { size_y, .. }, "sizeY" | "depth") => *size_y = cm,
        (SurfacingOperation::PrimitiveCube { size_z, .. }, "sizeZ" | "height") => *size_z = cm,
        _ => {}
    }
}
