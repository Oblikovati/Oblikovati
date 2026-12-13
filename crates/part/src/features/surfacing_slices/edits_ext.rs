// SPDX-License-Identifier: GPL-2.0-only
//! Edit hydration, scalar extraction, and non-destructive `features.edit` callbacks for
//! curves, CV sculpt, deform, Freeform, base-feature conversion, and mesh surfacing slices.

use super::edits::{edit_scalar_cm, rebuild_surfacing};
use crate::{
    feature::{
        freeform::{FreeformDefinition, FreeformPrimitive},
        non_parametric_base::{NonParametricBaseDefinition, NonParametricBaseOutputType},
        surfacing_feature::{CurveEditRecipe, SurfacingFeatureDefinition, SurfacingOperation},
    },
    features::spec::prelude::*,
};

pub(super) fn curve_scalars(def: &PartFeatureDefinition, _: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Surfacing(s) = def else {
        return Vec::new();
    };
    let SurfacingOperation::Curve3D { curve, .. } = s.operation() else {
        return Vec::new();
    };
    let z = curve.control_points.get(1).map_or(0.0, |pt| pt[2]);
    vec![scalar(0, "Control Z", "cm", z)]
}

pub(super) fn curve_edit(
    doc: &mut PartDocument,
    _: &mut PartEvaluationService,
    current: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let val = edit_scalar_cm(doc, req, "curve.edit")?;
    let PartFeatureDefinition::Surfacing(s) = current else {
        return Err(wire_err("curve.edit", "Curve3D definition"));
    };
    let mut op = s.operation().clone();
    if let SurfacingOperation::Curve3D { curve, .. } = &mut op
        && let Some(pt) = curve.control_points.get_mut(1)
    {
        pt[2] = val;
    }
    rebuild_surfacing(s, op, "curve.edit")
}

pub(super) fn blend_curve_scalars(
    def: &PartFeatureDefinition,
    _: &ParameterSheet,
) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Surfacing(s) = def else {
        return Vec::new();
    };
    let scale = match s.curve_edit_recipe() {
        Some(CurveEditRecipe::Blend { options }) => options.start_scale.unwrap_or(1.0),
        _ => 1.0,
    };
    vec![scalar(0, "Scale A", "ul", scale)]
}

pub(super) fn blend_curve_edit(
    doc: &mut PartDocument,
    _: &mut PartEvaluationService,
    current: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let val = edit_scalar_cm(doc, req, "blendCurve.edit")?;
    let PartFeatureDefinition::Surfacing(s) = current else {
        return Err(wire_err("blendCurve.edit", "BlendCurve definition"));
    };
    let mut recipe = s.curve_edit_recipe().cloned();
    if let Some(CurveEditRecipe::Blend { options }) = &mut recipe {
        options.start_scale = Some(val);
    }
    let base =
        SurfacingFeatureDefinition::new_with_refs(s.operation().clone(), s.input_refs().clone())
            .map_err(|e| wire_err("blendCurve.edit", e))?;
    let def = recipe.map_or(base.clone(), |r| base.with_curve_edit_recipe(r));
    Ok(PartFeatureDefinition::Surfacing(Box::new(def)))
}

pub(super) fn cv_sculpt_scalars(
    def: &PartFeatureDefinition,
    _: &ParameterSheet,
) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Surfacing(s) = def else {
        return Vec::new();
    };
    let SurfacingOperation::CvSculpt { offsets, .. } = s.operation() else {
        return Vec::new();
    };
    let dn = offsets.first().map_or(0.0, |o| o.delta_uvn[2]);
    vec![scalar(0, "Normal Offset", "cm", dn)]
}

pub(super) fn cv_sculpt_edit(
    doc: &mut PartDocument,
    _: &mut PartEvaluationService,
    current: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let val = edit_scalar_cm(doc, req, "cvSculpt.edit")?;
    let PartFeatureDefinition::Surfacing(s) = current else {
        return Err(wire_err("cvSculpt.edit", "CvSculpt definition"));
    };
    let mut op = s.operation().clone();
    if let SurfacingOperation::CvSculpt { offsets, .. } = &mut op
        && let Some(first) = offsets.first_mut()
    {
        first.delta_uvn[2] = val;
    }
    rebuild_surfacing(s, op, "cvSculpt.edit")
}

pub(super) fn deform_scalars(
    def: &PartFeatureDefinition,
    _: &ParameterSheet,
) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Surfacing(s) = def else {
        return Vec::new();
    };
    let SurfacingOperation::DeformSurface { magnitude, .. } = s.operation() else {
        return Vec::new();
    };
    vec![scalar(0, "Magnitude", "ul", *magnitude)]
}

pub(super) fn deform_edit(
    doc: &mut PartDocument,
    _: &mut PartEvaluationService,
    current: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let val = edit_scalar_cm(doc, req, "deform.edit")?;
    let PartFeatureDefinition::Surfacing(s) = current else {
        return Err(wire_err("deform.edit", "Deform definition"));
    };
    let mut op = s.operation().clone();
    if let SurfacingOperation::DeformSurface { magnitude, .. } = &mut op {
        *magnitude = val;
    }
    rebuild_surfacing(s, op, "deform.edit")
}

pub(super) fn freeform_scalars(
    def: &PartFeatureDefinition,
    _: &ParameterSheet,
) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Freeform(ff) = def else {
        return Vec::new();
    };
    let Some(prim) = ff.primitives().first() else {
        return Vec::new();
    };
    let (label, val) = match prim {
        FreeformPrimitive::Box(b) => ("Length", b.length_cm),
        FreeformPrimitive::Plane(p) => ("Length", p.length_cm),
        FreeformPrimitive::Quadball(q) => ("Radius", q.radius_cm),
        FreeformPrimitive::Sphere(s) => ("Radius", s.radius_cm),
        FreeformPrimitive::Cylinder(c) => ("Radius", c.radius_cm),
        FreeformPrimitive::Torus(t) => ("Radius", t.radius_cm),
    };
    vec![scalar(0, label, "cm", val)]
}

pub(super) fn freeform_edit(
    doc: &mut PartDocument,
    _: &mut PartEvaluationService,
    current: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let val = edit_scalar_cm(doc, req, "freeform.edit")?;
    let PartFeatureDefinition::Freeform(ff) = current else {
        return Err(wire_err("freeform.edit", "Freeform definition"));
    };
    let mut recipe = ff.recipe();
    if let Some(prim) = recipe.primitives.first_mut() {
        mutate_freeform_prim(prim, val);
    }
    let updated =
        FreeformDefinition::from_recipe(recipe).map_err(|e| wire_err("freeform.edit", e))?;
    Ok(PartFeatureDefinition::Freeform(Box::new(updated)))
}

fn mutate_freeform_prim(prim: &mut FreeformPrimitive, val: f64) {
    match prim {
        FreeformPrimitive::Box(b) => b.length_cm = val,
        FreeformPrimitive::Plane(p) => p.length_cm = val,
        FreeformPrimitive::Quadball(q) => q.radius_cm = val,
        FreeformPrimitive::Sphere(s) => s.radius_cm = val,
        FreeformPrimitive::Cylinder(c) => c.radius_cm = val,
        FreeformPrimitive::Torus(t) => t.radius_cm = val,
    }
}

pub(super) fn convert_base_scalars(
    def: &PartFeatureDefinition,
    _: &ParameterSheet,
) -> Vec<FeatureScalar> {
    match def {
        PartFeatureDefinition::NonParametricBase(npb) => {
            let code = match npb.output_type() {
                NonParametricBaseOutputType::Surface => 0.0,
                NonParametricBaseOutputType::Solid => 1.0,
                NonParametricBaseOutputType::Composite => 2.0,
            };
            vec![scalar(0, "Output Type", "ul", code)]
        }
        PartFeatureDefinition::Surfacing(s) => match s.operation() {
            SurfacingOperation::SubdSurface { subdiv_levels, .. } => {
                vec![scalar(0, "Subdiv Levels", "ul", *subdiv_levels as f64)]
            }
            _ => Vec::new(),
        },
        _ => Vec::new(),
    }
}

pub(super) fn convert_base_edit(
    doc: &mut PartDocument,
    _: &mut PartEvaluationService,
    current: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let val = edit_scalar_cm(doc, req, "convertToBaseFeature.edit")?.round() as usize;
    match current {
        PartFeatureDefinition::NonParametricBase(npb) => edit_npb_output(npb, val),
        PartFeatureDefinition::Surfacing(s) => edit_subd_levels(s, val),
        _ => Err(wire_err(
            "convertToBaseFeature.edit",
            "NonParametricBase or SubD",
        )),
    }
}

fn edit_npb_output(
    npb: &NonParametricBaseDefinition,
    val: usize,
) -> Result<PartFeatureDefinition, DomainError> {
    let out = match val {
        1 => NonParametricBaseOutputType::Solid,
        2 => NonParametricBaseOutputType::Composite,
        _ => NonParametricBaseOutputType::Surface,
    };
    let def = NonParametricBaseDefinition::new(npb.body_definition().clone(), out)
        .map_err(|e| wire_err("convertToBaseFeature.edit", e))?;
    Ok(PartFeatureDefinition::NonParametricBase(Box::new(def)))
}

fn edit_subd_levels(
    s: &SurfacingFeatureDefinition,
    val: usize,
) -> Result<PartFeatureDefinition, DomainError> {
    let mut op = s.operation().clone();
    if let SurfacingOperation::SubdSurface { subdiv_levels, .. } = &mut op {
        *subdiv_levels = val.clamp(0, 4);
    }
    rebuild_surfacing(s, op, "convertToBaseFeature.edit")
}

pub(super) fn mesh_scalars(def: &PartFeatureDefinition, _: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Surfacing(s) = def else {
        return Vec::new();
    };
    let SurfacingOperation::MeshSurface { iterations, .. } = s.operation() else {
        return Vec::new();
    };
    vec![scalar(0, "Iterations", "ul", f64::from(*iterations))]
}

pub(super) fn mesh_edit(
    doc: &mut PartDocument,
    _: &mut PartEvaluationService,
    current: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let iters = (edit_scalar_cm(doc, req, "mesh.edit")?.round() as u32).clamp(0, 200);
    let PartFeatureDefinition::Surfacing(s) = current else {
        return Err(wire_err("mesh.edit", "Mesh definition"));
    };
    let mut op = s.operation().clone();
    if let SurfacingOperation::MeshSurface { iterations, .. } = &mut op {
        *iterations = iters;
    }
    rebuild_surfacing(s, op, "mesh.edit")
}

/// Shared panel hydrator for surfacing slices with one selector and one primary scalar quantity.
pub(super) fn hydrate_single_scalar(
    sel_id: &str,
    qty_id: &str,
    unit: &str,
    scalars: Vec<FeatureScalar>,
) -> InitialPanelValues {
    let val = scalars.first().map_or(1.0, |s| s.value);
    panel_map([
        (sel_id, sel_val(vec!["target:0".into()])),
        (qty_id, expr_val(val, unit)),
    ])
}
