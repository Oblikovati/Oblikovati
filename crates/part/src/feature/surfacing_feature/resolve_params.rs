// SPDX-License-Identifier: GPL-2.0-only
//! Parametric expression evaluation and scalar application onto `SurfacingOperation`
//! (#4248, #4249, #4251, #4252, #4253, #4261).

use super::{SurfacingOperation, mesh_sizes::apply_mesh_size};
use crate::parameter::ParameterCollection;
use crate::quantity::{Dimension, Quantity};
use crate::surfacing::fillets_blends::{
    FilletSize, SurfaceFilletMode, SurfaceFilletSpec, edge_roll::NewSize,
};
use crate::surfacing::primary_surfaces::{SkinCrownMode, SkinOptions};
use std::collections::BTreeMap;

/// The angle arguments of a square surface, in the order of its boundaries.
const TANGENT_ANGLES: [&str; 4] = [
    "c0TangentAngle",
    "c1TangentAngle",
    "d0TangentAngle",
    "d1TangentAngle",
];

/// Evaluate `parameter_expressions` against `parameters` and apply each scalar onto `op`.
///
/// # Example
/// ```ignore
/// use std::collections::BTreeMap;
/// use oblikovati_parameters::ParameterCollection;
/// use oblikovati_part::feature::surfacing_feature::{SurfacingOperation, apply_parameter_expressions};
/// fn resolve(op: &mut SurfacingOperation, params: &ParameterCollection<u64>) {
///     let exprs = BTreeMap::from([("radius".into(), "5 mm".into())]);
///     let _ = apply_parameter_expressions(op, &exprs, params);
/// }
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

/// The value in each unit; the size that it changes takes the one that it needs.
fn new_size(qty: Quantity, scale: f64) -> NewSize {
    NewSize {
        cm: quantity_to_cm(qty, scale),
        degrees: quantity_to_deg(qty),
        number: qty.value,
    }
}

/// `false` when the operation has no size with this name.
pub(super) fn apply_single_parameter(
    op: &mut SurfacingOperation,
    key: &str,
    qty: Quantity,
    scale: f64,
) -> bool {
    let cm = quantity_to_cm(qty, scale);
    if let SurfacingOperation::RolledEdge { spec } = op {
        return spec.set_size(key, new_size(qty, scale));
    }
    apply_primary_parameter(op, key, qty, cm)
        || apply_square_parameter(op, key, qty, cm)
        || apply_blend_or_modify_parameter(op, key, qty, cm)
        || apply_primitive_parameter(op, key, cm)
        || apply_mesh_size(op, key, cm)
}

fn apply_skin_crown(options: &mut Option<SkinOptions>, qty: Quantity, cm: f64) {
    let opts = options.get_or_insert_with(SkinOptions::default);
    opts.crown = match (opts.crown, qty.dimension) {
        (_, Dimension::Length) | (SkinCrownMode::Absolute(_), _) => SkinCrownMode::Absolute(cm),
        _ => SkinCrownMode::Proportional(qty.value),
    };
}

fn apply_primary_parameter(op: &mut SurfacingOperation, key: &str, qty: Quantity, cm: f64) -> bool {
    match (&mut *op, key) {
        (SurfacingOperation::Skin { options, .. }, "crown" | "crownValue") => {
            apply_skin_crown(options, qty, cm);
        }
        (SurfacingOperation::Rail { crown, .. }, "crown")
        | (SurfacingOperation::Network { crown, .. }, "crown") => *crown = cm,
        (SurfacingOperation::Rail { shape, .. }, "rotation") => {
            shape.single.rotation_rad = qty.value;
        }
        (SurfacingOperation::ContourSections { planes, .. }, _) => return planes.set_size(key, cm),
        (SurfacingOperation::Revolve { .. }, _) => {
            return apply_revolve_parameter(op, key, qty, cm);
        }
        _ => return false,
    }
    true
}

fn apply_square_parameter(op: &mut SurfacingOperation, key: &str, qty: Quantity, cm: f64) -> bool {
    let SurfacingOperation::Square { crown, fill, .. } = op else {
        return false;
    };
    let side = TANGENT_ANGLES.iter().position(|name| *name == key);
    match side {
        Some(side) => fill.tangent_angles[side] = qty.value,
        None if key == "crown" => *crown = cm,
        None => return false,
    }
    true
}

fn apply_revolve_parameter(op: &mut SurfacingOperation, key: &str, qty: Quantity, cm: f64) -> bool {
    let SurfacingOperation::Revolve {
        angle_rad, turn, ..
    } = op
    else {
        return false;
    };
    match (key, turn) {
        ("angle" | "angleRad", _) => *angle_rad = qty.value,
        ("startAngle", Some(turn)) => turn.start_rad = qty.value,
        ("pitch", Some(turn)) => turn.pitch = cm,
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
    if apply_flange_or_fillet_parameter(op, key, qty, cm) {
        return true;
    }
    match (op, key) {
        (SurfacingOperation::FreeformBlend { spec }, "crown") => spec.crown = cm,
        (SurfacingOperation::FreeformBlend { spec }, "scaleA") => spec.scale_a = qty.value,
        (SurfacingOperation::FreeformBlend { spec }, "scaleB") => spec.scale_b = qty.value,
        _ => return false,
    }
    true
}

fn apply_flange_or_fillet_parameter(
    op: &mut SurfacingOperation,
    key: &str,
    qty: Quantity,
    cm: f64,
) -> bool {
    match (op, key) {
        (SurfacingOperation::Flange { spec }, "crown") => spec.crown = cm,
        (SurfacingOperation::Flange { spec }, "length" | "height") => spec.length = cm,
        (SurfacingOperation::Flange { spec }, "angle" | "draftAngleDeg" | "draftAngle") => {
            spec.draft_angle_deg = quantity_to_deg(qty);
        }
        (SurfacingOperation::SurfaceFillet { spec }, "formFactor") => spec.form_factor = qty.value,
        (SurfacingOperation::SurfaceFillet { spec }, _) => {
            return apply_crown(spec, key, qty, cm) || apply_fillet_size(spec, key, cm);
        }
        _ => return false,
    }
    true
}

fn apply_crown(spec: &mut SurfaceFilletSpec, key: &str, qty: Quantity, cm: f64) -> bool {
    let is_crown = key == "crownValue";
    if is_crown {
        spec.crown.follow(qty.value, cm);
    }
    is_crown
}

/// Only the size that the fillet uses follows its parameter.
fn apply_fillet_size(spec: &mut SurfaceFilletSpec, key: &str, cm: f64) -> bool {
    let is_section_chord = spec.mode == SurfaceFilletMode::Chordal;
    let is_used = match key {
        "radius" => spec.size == FilletSize::Radius && spec.radius_law.is_none(),
        "contactWidth" => spec.size == FilletSize::ContactWidth,
        "chordalWidth" => {
            let is_chord = [FilletSize::ChordalDistance, FilletSize::TangentLength];
            is_section_chord || is_chord.contains(&spec.size)
        }
        _ => return apply_station_radius(spec, key, cm),
    };
    if is_used {
        spec.radius = cm;
    }
    is_used
}

/// `key` is the place of a station in the arguments: `radiusStations/1/radius`.
fn apply_station_radius(spec: &mut SurfaceFilletSpec, key: &str, cm: f64) -> bool {
    let index = key
        .strip_prefix("radiusStations/")
        .and_then(|rest| rest.strip_suffix("/radius"))
        .and_then(|index| index.parse().ok());
    let law = spec.radius_law.as_mut();
    let Some(radius) = index.and_then(|index| law?.station_radius_mut(index)) else {
        return false;
    };
    *radius = cm;
    if index == Some(0) {
        spec.radius = cm;
    }
    true
}

fn apply_surface_modify_parameter(
    op: &mut SurfacingOperation,
    key: &str,
    qty: Quantity,
    cm: f64,
) -> bool {
    if apply_extend_parameter(op, key, qty, cm) {
        return true;
    }
    apply_offset_or_deform_parameter(op, key, cm)
        || apply_align_or_fair_parameter(op, key, qty.value)
}

fn apply_offset_or_deform_parameter(op: &mut SurfacingOperation, key: &str, cm: f64) -> bool {
    match (op, key) {
        // With a distance for each corner, the one distance has no effect.
        (
            SurfacingOperation::SurfaceOffset {
                distance, recipe, ..
            },
            "distance",
        ) if recipe.corners.is_none() => *distance = cm,
        (SurfacingOperation::SurfaceOffset { recipe, .. }, _) => return recipe.follow(key, cm),
        (SurfacingOperation::DeformSurface { magnitude, .. }, "magnitude") => *magnitude = cm,
        _ => return false,
    }
    true
}

fn apply_align_or_fair_parameter(op: &mut SurfacingOperation, key: &str, val: f64) -> bool {
    match (op, key) {
        (SurfacingOperation::AlignSurface { gap, .. }, "gap") => *gap = Some(val),
        (
            SurfacingOperation::FairSurface {
                smoothing_factor, ..
            },
            "smoothingFactor",
        ) => *smoothing_factor = val,
        _ => return false,
    }
    true
}

fn apply_extend_parameter(op: &mut SurfacingOperation, key: &str, qty: Quantity, cm: f64) -> bool {
    let SurfacingOperation::ExtendSurface {
        distance, percent, ..
    } = op
    else {
        return false;
    };
    match key {
        "distance" => (*distance, *percent) = (Some(cm), None),
        "percent" => (*percent, *distance) = (Some(qty.value), None),
        _ => return false,
    }
    true
}

fn apply_primitive_parameter(op: &mut SurfacingOperation, key: &str, cm: f64) -> bool {
    if apply_radial_primitive_param(op, key, cm) {
        return true;
    }
    match (op, key) {
        (SurfacingOperation::PrimitivePlane { width, .. }, "width") => *width = cm,
        (SurfacingOperation::PrimitivePlane { height, .. }, "height" | "depth")
        | (SurfacingOperation::PrimitiveCylinder { height, .. }, "height")
        | (SurfacingOperation::PrimitiveCone { height, .. }, "height") => *height = cm,
        (SurfacingOperation::PrimitiveCube { size_x, .. }, "sizeX" | "width") => *size_x = cm,
        (SurfacingOperation::PrimitiveCube { size_y, .. }, "sizeY" | "depth") => *size_y = cm,
        (SurfacingOperation::PrimitiveCube { size_z, .. }, "sizeZ" | "height") => *size_z = cm,
        _ => return false,
    }
    true
}

fn apply_radial_primitive_param(op: &mut SurfacingOperation, key: &str, cm: f64) -> bool {
    match (op, key) {
        (SurfacingOperation::PrimitiveCylinder { radius, .. }, "radius")
        | (SurfacingOperation::PrimitiveSphere { radius, .. }, "radius") => *radius = cm,
        (SurfacingOperation::PrimitiveCone { bottom_radius, .. }, "bottomRadius" | "radius") => {
            *bottom_radius = cm;
        }
        (SurfacingOperation::PrimitiveCone { top_radius, .. }, "topRadius" | "secondRadius") => {
            *top_radius = cm;
        }
        (SurfacingOperation::PrimitiveTorus { major_radius, .. }, "majorRadius") => {
            *major_radius = cm;
        }
        (SurfacingOperation::PrimitiveTorus { minor_radius, .. }, "minorRadius") => {
            *minor_radius = cm;
        }
        _ => return false,
    }
    true
}
