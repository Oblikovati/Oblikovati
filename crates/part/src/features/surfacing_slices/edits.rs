// SPDX-License-Identifier: GPL-2.0-only
//! Edit scalar extraction and non-destructive `features.edit` callbacks for primary surfacing
//! slices (`BoundaryPatch`, `RuledSurface`, `NetworkSurface`, `FillSurface`, `FitSurface`,
//! `BridgeSurface`, `SurfaceOffset`).

use crate::{
    feature::{
        boundary_patch::BoundaryPatchDefinition,
        ruled_surface::RuledSurfaceDefinition,
        surfacing_feature::{
            CurveEditRecipe, MeshFeatureOptions, SurfacingEvalOptions, SurfacingFeatureDefinition,
            SurfacingOperation,
        },
    },
    features::{arg_edit::edit_with_args, spec::prelude::*},
    surfacing::NurbsCurve3D,
    surfacing::primary_surfaces::{SkinCrownMode, SkinOptions},
    vec3::{add, norm, scale, sub},
};

use super::{edits_network::edit_network_curves, surface_offset::edit_surface_offset};

pub(super) fn rebuild_surfacing(
    base: &SurfacingFeatureDefinition,
    op: SurfacingOperation,
    label: &str,
) -> Result<PartFeatureDefinition, DomainError> {
    rebuild_surfacing_with_eval_options(base, op, base.eval_options(), label)
}

pub(super) fn rebuild_surfacing_with_mesh_options(
    base: &SurfacingFeatureDefinition,
    op: SurfacingOperation,
    mesh_options: Option<MeshFeatureOptions>,
    label: &str,
) -> Result<PartFeatureDefinition, DomainError> {
    let eval_options = SurfacingEvalOptions {
        mesh_options,
        boundary_options: base.boundary_options().cloned(),
    };
    rebuild_surfacing_with_eval_options(base, op, eval_options, label)
}

pub(super) fn rebuild_surfacing_with_curve_recipe(
    base: &SurfacingFeatureDefinition,
    op: SurfacingOperation,
    curve_recipe: Option<CurveEditRecipe>,
    label: &str,
) -> Result<PartFeatureDefinition, DomainError> {
    let def = build_surfacing_def(base, op, base.eval_options(), curve_recipe, label)?;
    Ok(PartFeatureDefinition::Surfacing(Box::new(def)))
}

fn rebuild_surfacing_with_eval_options(
    base: &SurfacingFeatureDefinition,
    op: SurfacingOperation,
    eval_options: SurfacingEvalOptions,
    label: &str,
) -> Result<PartFeatureDefinition, DomainError> {
    let def = build_surfacing_def(
        base,
        op,
        eval_options,
        base.curve_edit_recipe().cloned(),
        label,
    )?;
    Ok(PartFeatureDefinition::Surfacing(Box::new(def)))
}

pub(super) fn build_surfacing_def(
    base: &SurfacingFeatureDefinition,
    op: SurfacingOperation,
    eval_options: SurfacingEvalOptions,
    curve_recipe: Option<CurveEditRecipe>,
    label: &str,
) -> Result<SurfacingFeatureDefinition, DomainError> {
    let mut def = SurfacingFeatureDefinition::new_with_eval_options(
        op,
        base.input_refs().clone(),
        eval_options,
    )
    .map_err(|e| wire_err(label, e))?
    .with_tool(base.tool());
    if let Some(recipe) = curve_recipe {
        def = def.with_curve_edit_recipe(recipe);
    }
    Ok(def)
}

pub(super) fn boundary_patch_scalars(
    def: &PartFeatureDefinition,
    _: &ParameterSheet,
) -> Vec<FeatureScalar> {
    match def {
        PartFeatureDefinition::BoundaryPatch(bp) => {
            let w = bp.edge_sets().first().map_or(1.0, |s| s.weight);
            vec![scalar(0, "Tangent Weight", "ul", w)]
        }
        PartFeatureDefinition::Surfacing(s) => surfacing_boundary_patch_scalars(s.operation()),
        _ => Vec::new(),
    }
}

fn surfacing_boundary_patch_scalars(op: &SurfacingOperation) -> Vec<FeatureScalar> {
    match op {
        SurfacingOperation::SetPlanar { planarity_tol, .. } => {
            vec![scalar(0, "Tolerance", "cm", *planarity_tol)]
        }
        SurfacingOperation::Square { crown, .. } => vec![scalar(0, "Crown", "cm", *crown)],
        _ => Vec::new(),
    }
}

/// The arguments of `features.add`, for example other curves or surfaces, or the first number.
pub(super) fn boundary_patch_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    current: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    if !req.args.is_empty() {
        return edit_with_args(doc, eval, req, &[]);
    }
    let val = first_scalar_f64(req)?;
    match current {
        PartFeatureDefinition::BoundaryPatch(bp) => edit_native_boundary_patch(bp, val),
        PartFeatureDefinition::Surfacing(s) => edit_surfacing_boundary_patch(s, val),
        _ => Err(wire_err("boundaryPatch.edit", "BoundaryPatch definition")),
    }
}

fn edit_native_boundary_patch(
    bp: &BoundaryPatchDefinition,
    weight: f64,
) -> Result<PartFeatureDefinition, DomainError> {
    let mut recipe = bp.recipe();
    recipe.edge_sets[0].weight = weight;
    let updated = BoundaryPatchDefinition::from_recipe(recipe)
        .map_err(|e| wire_err("boundaryPatch.edit", e))?;
    Ok(PartFeatureDefinition::BoundaryPatch(Box::new(updated)))
}

fn edit_surfacing_boundary_patch(
    s: &SurfacingFeatureDefinition,
    val: f64,
) -> Result<PartFeatureDefinition, DomainError> {
    let mut op = s.operation().clone();
    match &mut op {
        SurfacingOperation::SetPlanar { planarity_tol, .. } => {
            *planarity_tol = positive_finite(val, "boundaryPatch.edit", "tolerance")?;
        }
        SurfacingOperation::Square { crown, .. } => {
            *crown = finite_scalar(val, "boundaryPatch.edit", "crown")?;
        }
        _ => return Err(wire_err("boundaryPatch.edit", "SetPlanar or Square op")),
    }
    rebuild_surfacing(s, op, "boundaryPatch.edit")
}

fn positive_finite(val: f64, subject: &str, name: &str) -> Result<f64, DomainError> {
    if !val.is_finite() || val <= 0.0 {
        return Err(wire_err(
            subject,
            format!("positive finite {name}, got {val}"),
        ));
    }
    Ok(val)
}

fn finite_scalar(val: f64, subject: &str, name: &str) -> Result<f64, DomainError> {
    if !val.is_finite() {
        return Err(wire_err(subject, format!("finite {name}, got {val}")));
    }
    Ok(val)
}

pub(super) fn ruled_scalars(def: &PartFeatureDefinition, _: &ParameterSheet) -> Vec<FeatureScalar> {
    match def {
        PartFeatureDefinition::RuledSurface(r) => {
            vec![scalar(0, "Distance", "cm", r.recipe().distance)]
        }
        PartFeatureDefinition::Surfacing(s) => match s.operation() {
            SurfacingOperation::Flange { spec } => {
                vec![scalar(0, "Distance", "cm", spec.length)]
            }
            SurfacingOperation::Rail { rail_1, .. } => {
                vec![scalar(0, "Distance", "cm", norm(rail_step(rail_1)))]
            }
            _ => Vec::new(),
        },
        _ => Vec::new(),
    }
}

/// The arguments of `features.add`, for example other curves or surfaces, or the first number.
pub(super) fn ruled_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    current: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    if !req.args.is_empty() {
        return edit_with_args(doc, eval, req, &[]);
    }
    let val = first_scalar_f64(req)?;
    match current {
        PartFeatureDefinition::RuledSurface(r) => edit_ruled_distance(r, val),
        PartFeatureDefinition::Surfacing(s) => edit_ruled_surfacing(s, val),
        _ => Err(wire_err("ruledSurface.edit", "RuledSurface definition")),
    }
}

fn edit_ruled_distance(
    ruled: &RuledSurfaceDefinition,
    distance: f64,
) -> Result<PartFeatureDefinition, DomainError> {
    let mut recipe = ruled.recipe();
    recipe.distance = distance;
    let made = RuledSurfaceDefinition::from_recipe(recipe);
    let made = made.map_err(|e| wire_err("ruledSurface.edit", e))?;
    Ok(PartFeatureDefinition::RuledSurface(Box::new(made)))
}

fn rail_step(rail: &NurbsCurve3D) -> [f64; 3] {
    match rail.control_points.as_slice() {
        [start, .., end] => sub(*end, *start),
        _ => [0.0; 3],
    }
}

/// The rail of a wall is a line from the profile; its length is the distance of the wall.
fn set_rail_length(rail: &mut NurbsCurve3D, length: f64) -> Result<(), DomainError> {
    let length = positive_finite(length, "ruledSurface.edit", "distance")?;
    let current = norm(rail_step(rail));
    let factor = positive_finite(length / current, "ruledSurface.edit", "distance")?;
    let start = rail.control_points[0];
    for point in &mut rail.control_points {
        *point = add(start, scale(sub(*point, start), factor));
    }
    Ok(())
}

fn edit_ruled_surfacing(
    s: &SurfacingFeatureDefinition,
    val: f64,
) -> Result<PartFeatureDefinition, DomainError> {
    let mut op = s.operation().clone();
    match &mut op {
        SurfacingOperation::Flange { spec } => spec.length = val,
        SurfacingOperation::Rail { rail_1, .. } => set_rail_length(rail_1, val)?,
        _ => return Err(wire_err("ruledSurface.edit", "Flange or Rail op")),
    }
    rebuild_surfacing(s, op, "ruledSurface.edit")
}

pub(super) fn network_scalar_value(op: &SurfacingOperation) -> f64 {
    match op {
        SurfacingOperation::Skin { options, .. } => match options.as_ref().map(|o| o.crown) {
            Some(SkinCrownMode::Absolute(v) | SkinCrownMode::Proportional(v)) => v,
            _ => 0.0,
        },
        SurfacingOperation::Network { crown, .. } => *crown,
        SurfacingOperation::Revolve { angle_rad, .. } => *angle_rad,
        SurfacingOperation::PrimitivePlane { width, .. } => *width,
        SurfacingOperation::PrimitiveCylinder { radius, .. }
        | SurfacingOperation::PrimitiveSphere { radius, .. } => *radius,
        _ => 0.0,
    }
}

pub(crate) fn network_scalars(
    def: &PartFeatureDefinition,
    _: &ParameterSheet,
) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Surfacing(s) = def else {
        return Vec::new();
    };
    vec![scalar(
        0,
        "Crown",
        "cm",
        network_scalar_value(s.operation()),
    )]
}

/// Other curves, or the first number.
pub(crate) fn network_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    current: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::Surfacing(s) = current else {
        return Err(wire_err("networkSurface.edit", "NetworkSurface definition"));
    };
    if !req.args.is_empty() {
        return edit_network_curves(doc, eval, s, req);
    }
    let val = first_scalar_f64(req)?;
    let mut op = s.operation().clone();
    mutate_network_op(&mut op, val);
    rebuild_surfacing(s, op, "networkSurface.edit")
}

pub(super) fn mutate_network_op(op: &mut SurfacingOperation, val: f64) {
    match op {
        SurfacingOperation::Skin { options, .. } => {
            options.get_or_insert_with(SkinOptions::default).crown = SkinCrownMode::Absolute(val);
        }
        SurfacingOperation::Network { crown, .. } => *crown = val,
        SurfacingOperation::Revolve { angle_rad, .. } => *angle_rad = val,
        SurfacingOperation::PrimitivePlane { width, .. } => *width = val,
        SurfacingOperation::PrimitiveCylinder { radius, .. }
        | SurfacingOperation::PrimitiveSphere { radius, .. } => *radius = val,
        _ => {}
    }
}

pub(super) fn fill_scalars(def: &PartFeatureDefinition, _: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Surfacing(s) = def else {
        return Vec::new();
    };
    let SurfacingOperation::Square { crown, .. } = s.operation() else {
        return Vec::new();
    };
    vec![scalar(0, "Crown", "cm", *crown)]
}

/// The arguments of `features.add`, for example other curves or surfaces, or the first number.
pub(super) fn fill_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    current: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    if !req.args.is_empty() {
        return edit_with_args(doc, eval, req, &[]);
    }
    let val = finite_scalar(first_scalar_f64(req)?, "fillSurface.edit", "crown")?;
    let PartFeatureDefinition::Surfacing(s) = current else {
        return Err(wire_err("fillSurface.edit", "FillSurface definition"));
    };
    let mut op = s.operation().clone();
    if let SurfacingOperation::Square { crown, .. } = &mut op {
        *crown = val;
    }
    rebuild_surfacing(s, op, "fillSurface.edit")
}

pub(super) fn fit_scalars(def: &PartFeatureDefinition, _: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Surfacing(s) = def else {
        return Vec::new();
    };
    let SurfacingOperation::MeshSurface { iterations, .. } = s.operation() else {
        return Vec::new();
    };
    vec![scalar(0, "Degree", "ul", f64::from(*iterations))]
}

/// The arguments of `features.add`, for example other curves or surfaces, or the first number.
pub(super) fn fit_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    current: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    if !req.args.is_empty() {
        return edit_with_args(doc, eval, req, &[]);
    }
    let deg = parse_bounded_int(first_scalar_f64(req)?, 1, 5, "fitSurface.degree")? as u32;
    let PartFeatureDefinition::Surfacing(s) = current else {
        return Err(wire_err("fitSurface.edit", "FitSurface definition"));
    };
    edit_fit_degree(s, deg)
}

fn edit_fit_degree(
    s: &SurfacingFeatureDefinition,
    deg: u32,
) -> Result<PartFeatureDefinition, DomainError> {
    let mut op = s.operation().clone();
    if let SurfacingOperation::MeshSurface {
        iterations, factor, ..
    } = &mut op
    {
        (*iterations, *factor) = (deg, f64::from(deg));
    }
    rebuild_surfacing(s, op, "fitSurface.edit")
}

pub(super) fn parse_bounded_int(
    raw: f64,
    min: i64,
    max: i64,
    label: &str,
) -> Result<i64, DomainError> {
    crate::tolerances::checked_bounded_int(raw, min, max).map_err(|e| wire_err(label, e))
}

pub(super) fn bridge_scalars(
    def: &PartFeatureDefinition,
    _: &ParameterSheet,
) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Surfacing(s) = def else {
        return Vec::new();
    };
    let SurfacingOperation::FreeformBlend { spec } = s.operation() else {
        return Vec::new();
    };
    vec![scalar(0, "Scale A", "ul", spec.scale_a)]
}

/// The arguments of `features.add`, for example other curves or surfaces, or the first number.
pub(super) fn bridge_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    current: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    if !req.args.is_empty() {
        return edit_with_args(doc, eval, req, &[]);
    }
    let val = first_scalar_f64(req)?;
    let PartFeatureDefinition::Surfacing(s) = current else {
        return Err(wire_err("bridgeSurface.edit", "BridgeSurface definition"));
    };
    let mut op = s.operation().clone();
    if let SurfacingOperation::FreeformBlend { spec } = &mut op {
        spec.scale_a = val;
    }
    rebuild_surfacing(s, op, "bridgeSurface.edit")
}

pub(super) fn offset_scalars(
    def: &PartFeatureDefinition,
    _: &ParameterSheet,
) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Surfacing(s) = def else {
        return Vec::new();
    };
    let SurfacingOperation::SurfaceOffset { distance, .. } = s.operation() else {
        return Vec::new();
    };
    vec![scalar(0, "Distance", "cm", *distance)]
}

/// The arguments of `features.add`, for example other curves or surfaces, or the first number.
pub(super) fn offset_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    current: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    if !req.args.is_empty() {
        return edit_surface_offset(doc, eval, req);
    }
    let val = first_scalar_f64(req)?;
    let PartFeatureDefinition::Surfacing(s) = current else {
        return Err(wire_err("surfaceOffset.edit", "SurfaceOffset definition"));
    };
    let mut op = s.operation().clone();
    if let SurfacingOperation::SurfaceOffset { distance, .. } = &mut op {
        *distance = val;
    }
    rebuild_surfacing(s, op, "surfaceOffset.edit")
}
