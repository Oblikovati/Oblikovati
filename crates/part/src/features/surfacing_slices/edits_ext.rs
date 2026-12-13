// SPDX-License-Identifier: GPL-2.0-only
//! Edit hydration, scalar extraction, and non-destructive `features.edit` callbacks for
//! curves, CV sculpt, deform, Freeform, base-feature conversion, and mesh surfacing slices.

use super::edits::{
    build_surfacing_def, parse_bounded_int, rebuild_surfacing, rebuild_surfacing_with_curve_recipe,
    rebuild_surfacing_with_mesh_options,
};
use crate::{
    feature::{
        FeatureId,
        freeform::{FreeformDefinition, FreeformPrimitive},
        non_parametric_base::{NonParametricBaseDefinition, NonParametricBaseOutputType},
        surfacing_feature::{
            CurveEditRecipe, CurveSnapRecipe, SurfacingFeatureDefinition, SurfacingMeshKind,
            SurfacingOperation,
        },
    },
    features::spec::prelude::*,
    surfacing::ContinuityOrder,
};

pub(super) fn curve_scalars(def: &PartFeatureDefinition, _: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Surfacing(s) = def else {
        return Vec::new();
    };
    let SurfacingOperation::Curve3D { curve, .. } = s.operation() else {
        return Vec::new();
    };
    let z = snapped_scalar_z(s.curve_edit_recipe())
        .or_else(|| curve.control_points.get(1).map(|pt| pt[2]))
        .unwrap_or(0.0);
    vec![scalar(0, "Control Z", "cm", z)]
}

pub(super) fn curve_edit(
    doc: &mut PartDocument,
    _: &mut PartEvaluationService,
    current: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let val = first_scalar_f64(req)?;
    let PartFeatureDefinition::Surfacing(s) = current else {
        return Err(wire_err("curve.edit", "Curve3D definition"));
    };
    if matches!(s.curve_edit_recipe(), Some(CurveEditRecipe::Snapped { .. })) {
        return edit_snapped_curve(doc, s, req.id, val);
    }
    let mut op = s.operation().clone();
    set_curve_cv_z(&mut op, 1, val);
    rebuild_surfacing(s, op, "curve.edit")
}

fn set_curve_cv_z(op: &mut SurfacingOperation, idx: usize, val: f64) {
    if let SurfacingOperation::Curve3D { curve, .. } = op
        && let Some(pt) = curve.control_points.get_mut(idx)
    {
        pt[2] = val;
    }
}

fn edit_snapped_curve(
    doc: &PartDocument,
    s: &SurfacingFeatureDefinition,
    feature_id: u64,
    val: f64,
) -> Result<PartFeatureDefinition, DomainError> {
    let (recipe, idx) = update_snapped_recipe_z(s.curve_edit_recipe(), val)?;
    let mut op = s.operation().clone();
    set_curve_cv_z(&mut op, idx, val);
    let def = build_surfacing_def(s, op, s.eval_options(), Some(recipe.clone()), "curve.edit")?;
    let self_id = (feature_id != 0).then_some(FeatureId(feature_id));
    let live = def
        .resolve_with_snapshot(&doc.to_eval_snapshot(), self_id)
        .map_err(|e| wire_err("curve.edit", e))?;
    let final_def = build_surfacing_def(s, live, s.eval_options(), Some(recipe), "curve.edit")?;
    Ok(PartFeatureDefinition::Surfacing(Box::new(final_def)))
}

fn update_snapped_recipe_z(
    current: Option<&CurveEditRecipe>,
    val: f64,
) -> Result<(CurveEditRecipe, usize), DomainError> {
    let mut recipe = current
        .cloned()
        .ok_or_else(|| wire_err("curve.edit", "snapped curve edit recipe"))?;
    let idx = snapped_recipe_index(&recipe)?;
    if let CurveEditRecipe::Snapped { base_points, .. } = &mut recipe {
        base_points[idx][2] = val;
    }
    Ok((recipe, idx))
}

fn snapped_scalar_z(recipe: Option<&CurveEditRecipe>) -> Option<f64> {
    let r = recipe?;
    let idx = snapped_recipe_index(r).ok()?;
    match r {
        CurveEditRecipe::Snapped { base_points, .. } => base_points.get(idx).map(|pt| pt[2]),
        _ => None,
    }
}

fn snapped_recipe_index(recipe: &CurveEditRecipe) -> Result<usize, DomainError> {
    let CurveEditRecipe::Snapped {
        is_edit_point,
        base_points,
        start_snap,
        end_snap,
        ..
    } = recipe
    else {
        return Err(wire_err(
            "curve.edit",
            format!("got {recipe:?}; expected CurveEditRecipe::Snapped"),
        ));
    };
    snapped_edit_index(*is_edit_point, base_points.len(), *start_snap, *end_snap)
}

fn snapped_edit_index(
    is_edit_point: bool,
    len: usize,
    start: Option<CurveSnapRecipe>,
    end: Option<CurveSnapRecipe>,
) -> Result<usize, DomainError> {
    if len == 0 {
        return Err(wire_err(
            "curve.edit",
            "non-empty snapped curve, got 0 points",
        ));
    }
    if is_edit_point {
        return unlocked_edit_point_index(len, start, end);
    }
    unlocked_cv_index(len, start, end)
}

fn unlocked_edit_point_index(
    len: usize,
    start: Option<CurveSnapRecipe>,
    end: Option<CurveSnapRecipe>,
) -> Result<usize, DomainError> {
    let s_lock = usize::from(start.is_some());
    let e_lock = usize::from(end.is_some());
    let hi = len.saturating_sub(e_lock);
    if s_lock >= hi {
        let msg = format!("unlocked edit point; snaps lock {s_lock}+{e_lock} of {len} edit points");
        return Err(wire_err("curve.edit", msg));
    }
    Ok(if 1 >= s_lock && 1 < hi { 1 } else { s_lock })
}

fn unlocked_cv_index(
    len: usize,
    start: Option<CurveSnapRecipe>,
    end: Option<CurveSnapRecipe>,
) -> Result<usize, DomainError> {
    let s_lock = start.map_or(0, snap_cv_lock_count);
    let e_lock = end.map_or(0, snap_cv_lock_count);
    let idx = s_lock.max(1);
    if idx < len.saturating_sub(e_lock) {
        return Ok(idx);
    }
    let msg = format!("unlocked interior CV; snaps lock {s_lock}+{e_lock} of {len} CVs");
    Err(wire_err("curve.edit", msg))
}

fn snap_cv_lock_count(snap: CurveSnapRecipe) -> usize {
    if snap.continuity == ContinuityOrder::FreeBoundary {
        return 0;
    }
    (snap.continuity.minimum_cross_degree() / 2) as usize + 1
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
    _: &mut PartDocument,
    _: &mut PartEvaluationService,
    current: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let val = first_scalar_f64(req)?;
    let PartFeatureDefinition::Surfacing(s) = current else {
        return Err(wire_err("blendCurve.edit", "BlendCurve definition"));
    };
    let mut recipe = s.curve_edit_recipe().cloned();
    if let Some(CurveEditRecipe::Blend { options }) = &mut recipe {
        options.start_scale = Some(val);
    }
    rebuild_surfacing_with_curve_recipe(s, s.operation().clone(), recipe, "blendCurve.edit")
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
    _: &mut PartDocument,
    _: &mut PartEvaluationService,
    current: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let val = first_scalar_f64(req)?;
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
    _: &mut PartDocument,
    _: &mut PartEvaluationService,
    current: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let val = first_scalar_f64(req)?;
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
    _: &mut PartDocument,
    _: &mut PartEvaluationService,
    current: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let val = first_scalar_f64(req)?;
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
            vec![scalar(
                0,
                "Output Type",
                "ul",
                npb_output_code(npb.output_type()),
            )]
        }
        PartFeatureDefinition::Surfacing(s) => subd_level_scalars(s.operation()),
        _ => Vec::new(),
    }
}

fn subd_level_scalars(op: &SurfacingOperation) -> Vec<FeatureScalar> {
    let SurfacingOperation::SubdSurface { subdiv_levels, .. } = op else {
        return Vec::new();
    };
    vec![scalar(0, "Subdiv Levels", "ul", *subdiv_levels as f64)]
}

const fn npb_output_code(out: NonParametricBaseOutputType) -> f64 {
    match out {
        NonParametricBaseOutputType::Surface => 0.0,
        NonParametricBaseOutputType::Solid => 1.0,
        NonParametricBaseOutputType::Composite => 2.0,
    }
}

pub(super) fn convert_base_edit(
    _: &mut PartDocument,
    _: &mut PartEvaluationService,
    current: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let raw = first_scalar_f64(req)?;
    match current {
        PartFeatureDefinition::NonParametricBase(npb) => edit_npb_output(npb, raw),
        PartFeatureDefinition::Surfacing(s) => edit_subd_levels(s, raw),
        _ => Err(wire_err(
            "convertToBaseFeature.edit",
            "NonParametricBase or SubD",
        )),
    }
}

fn edit_npb_output(
    npb: &NonParametricBaseDefinition,
    raw: f64,
) -> Result<PartFeatureDefinition, DomainError> {
    let out = match parse_bounded_int(raw, 0, 2, "convertToBaseFeature.outputType")? {
        0 => NonParametricBaseOutputType::Surface,
        1 => NonParametricBaseOutputType::Solid,
        2 => NonParametricBaseOutputType::Composite,
        other => {
            return Err(wire_err(
                "convertToBaseFeature.outputType",
                format!("integer in 0..=2, got {other}"),
            ));
        }
    };
    let def = NonParametricBaseDefinition::new(npb.body_definition().clone(), out)
        .map_err(|e| wire_err("convertToBaseFeature.edit", e))?;
    Ok(PartFeatureDefinition::NonParametricBase(Box::new(def)))
}

fn edit_subd_levels(
    s: &SurfacingFeatureDefinition,
    raw: f64,
) -> Result<PartFeatureDefinition, DomainError> {
    let level = parse_bounded_int(raw, 0, 4, "convertToBaseFeature.level")? as usize;
    let mut op = s.operation().clone();
    if let SurfacingOperation::SubdSurface { subdiv_levels, .. } = &mut op {
        *subdiv_levels = level;
    }
    rebuild_surfacing(s, op, "convertToBaseFeature.edit")
}

pub(super) fn mesh_scalars(def: &PartFeatureDefinition, _: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Surfacing(s) = def else {
        return Vec::new();
    };
    let SurfacingOperation::MeshSurface {
        kind, iterations, ..
    } = s.operation()
    else {
        return Vec::new();
    };
    if *kind == SurfacingMeshKind::NurbsToMesh {
        let solid = s.mesh_options().is_some_and(|o| o.solid);
        return vec![scalar(0, "Solid", "ul", f64::from(u8::from(solid)))];
    }
    vec![scalar(0, "Iterations", "ul", f64::from(*iterations))]
}

pub(super) fn mesh_edit(
    _: &mut PartDocument,
    _: &mut PartEvaluationService,
    current: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::Surfacing(s) = current else {
        return Err(wire_err("mesh.edit", "Mesh definition"));
    };
    let SurfacingOperation::MeshSurface { kind, .. } = s.operation() else {
        return Err(wire_err("mesh.edit", "MeshSurface operation"));
    };
    if *kind == SurfacingMeshKind::NurbsToMesh {
        return edit_mesh_solid_mode(s, req);
    }
    edit_mesh_iterations(s, req)
}

fn edit_mesh_iterations(
    s: &SurfacingFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let iters = parse_bounded_int(first_scalar_f64(req)?, 0, 200, "mesh.iterations")? as u32;
    let mut op = s.operation().clone();
    if let SurfacingOperation::MeshSurface { iterations, .. } = &mut op {
        *iterations = iters;
    }
    rebuild_surfacing(s, op, "mesh.edit")
}

fn edit_mesh_solid_mode(
    s: &SurfacingFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let solid = parse_mesh_solid_edit(req)?;
    let mut opts = s.mesh_options().unwrap_or_default();
    opts.solid = solid;
    rebuild_surfacing_with_mesh_options(s, s.operation().clone(), Some(opts), "mesh.edit")
}

fn parse_mesh_solid_edit(req: &EditFeatureArgs) -> Result<bool, DomainError> {
    if let Some(raw) = req.args.0.as_ref().filter(|v| !v.is_null()) {
        reject_unknown_mesh_keys(raw)?;
        let parsed: featureargs::Mesh =
            serde_json::from_value(raw.clone()).map_err(|e| wire_err("mesh.edit", e))?;
        if raw.get("solid").is_some_and(|v| !v.is_null()) {
            return Ok(parsed.solid);
        }
    }
    let flag = parse_bounded_int(first_scalar_f64(req)?, 0, 1, "mesh.solid")?;
    Ok(flag != 0)
}

fn reject_unknown_mesh_keys(raw: &Value) -> Result<(), DomainError> {
    let Some(obj) = raw.as_object() else {
        return Ok(());
    };
    if let Some(bad) = obj.keys().find(|k| !matches!(k.as_str(), "path" | "solid")) {
        return Err(wire_err(
            "mesh.edit",
            format!("featureargs::Mesh fields (path, solid), got unknown key {bad:?}"),
        ));
    }
    Ok(())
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
