// SPDX-License-Identifier: GPL-2.0-only
//! Sketch constraint listing/deletion, glyph visibility, dimension edit/move/delete,
//! and auto-dimension wire handlers.

use super::{
    SketchWireContext, decode_args, encode_reply, get_sketch, ok_reply, resolve_sketch_id,
};
use crate::{
    document_sketch::DocumentSketchId,
    sketch::{
        AutoDimensionOptions, PlanarConstraint, Sketch2D, SketchConstraint, SketchConstraintId,
        SketchDimensionLimits, plan_auto_dimension,
    },
};
use oblikovati_api::{Error, types::MODEL_PARAM, wire::*};
use oblikovati_solve::nonlinear::SolveOptions;

// tol:numerical — solver DOF analysis tolerance (cm).
const DOF_TOL_CM: f64 = 1.0e-9;

pub(super) fn try_dispatch(
    ctx: &mut SketchWireContext<'_>,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    Some(match method {
        METHOD_SKETCH_CONSTRAINTS => list_constraints(ctx, request),
        METHOD_SKETCH_DELETE_CONSTRAINT => delete_constraint(ctx, request),
        METHOD_SKETCH_CONSTRAINT_GLYPH_VISIBILITY => glyph_visibility(ctx, request),
        METHOD_SKETCH_SET_ALL_CONSTRAINT_GLYPHS_VISIBILITY => set_all_glyphs(ctx, request),
        METHOD_SKETCH_SET_CONSTRAINT_GLYPH_VISIBILITY => set_single_glyph(ctx, request),
        METHOD_SKETCH_DELETE_DIMENSION => delete_dimension(ctx, request),
        METHOD_SKETCH_MOVE_DIMENSION => move_dimension(ctx, request),
        METHOD_SKETCH_DRIVE_DIMENSION => drive_dimension(ctx, request),
        METHOD_SKETCH_AUTO_DIMENSION => auto_dimension(ctx, request),
        _ => return None,
    })
}

fn list_constraints(ctx: &SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchArgs = decode_args(METHOD_SKETCH_CONSTRAINTS, request)?;
    let placed = get_sketch(ctx.sketches, args.sketch_index)?;
    let constraints = placed
        .geometry()
        .constraints()
        .iter()
        .enumerate()
        .map(|(idx, c)| constraint_info(idx, c))
        .collect();
    encode_reply(&ListConstraintsResult {
        constraints: Some(constraints),
    })
}

fn constraint_info(index: usize, constraint: &SketchConstraint) -> ConstraintInfo {
    ConstraintInfo {
        index: index as i64,
        kind: constraint_kind_name(&constraint.relation).into(),
        entities: Some(Vec::new()),
        deletable: true,
        client_id: format!("c{}", constraint.id.0),
        name: format!("Constraint{}", constraint.id.0),
    }
}

fn delete_constraint(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: DeleteConstraintArgs = decode_args(METHOD_SKETCH_DELETE_CONSTRAINT, request)?;
    let id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let mut geom = clone_geom(ctx, id)?;
    let cid = constraint_id_at(&geom, args.constraint_index)?;
    let dimensional = geom.dimensional_constraints().any(|(c, _)| c.id == cid);
    geom.remove_constraint_raw(cid.0, dimensional)
        .map_err(|e| Error(format!("delete constraint {}: {e}", cid.0)))?;
    ctx.sketches
        .replace_geometry(id, geom)
        .map_err(|e| Error(e.to_string()))?;
    ok_reply()
}

fn glyph_visibility(ctx: &SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ConstraintGlyphsVisibilityArgs =
        decode_args(METHOD_SKETCH_CONSTRAINT_GLYPH_VISIBILITY, request)?;
    let placed = get_sketch(ctx.sketches, args.sketch_index)?;
    encode_reply(&build_glyph_visibility_reply(placed))
}

fn build_glyph_visibility_reply(
    placed: &crate::document_sketch::PlacedSketch,
) -> ConstraintGlyphsVisibilityResult {
    let rel = placed
        .geometry()
        .constraints()
        .iter()
        .map(|c| c.id.0)
        .collect();
    let hid = placed
        .hidden_constraint_glyphs()
        .iter()
        .map(|id| id.0)
        .collect();
    ConstraintGlyphsVisibilityResult {
        shown: placed.constraints_shown(),
        relation_i_ds: Some(rel),
        hidden_i_ds: Some(hid),
    }
}

fn set_all_glyphs(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: AllConstraintGlyphsVisibilityArgs =
        decode_args(METHOD_SKETCH_SET_ALL_CONSTRAINT_GLYPHS_VISIBILITY, request)?;
    let id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    ctx.sketches
        .set_constraints_shown(id, args.visible)
        .map_err(|e| Error(e.to_string()))?;
    ok_reply()
}

fn set_single_glyph(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ConstraintGlyphVisibilityArgs =
        decode_args(METHOD_SKETCH_SET_CONSTRAINT_GLYPH_VISIBILITY, request)?;
    let id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    ctx.sketches
        .set_constraint_glyph_visible(id, SketchConstraintId(args.constraint_id), args.visible)
        .map_err(|e| Error(e.to_string()))?;
    ok_reply()
}

fn delete_dimension(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: DeleteSketchDimensionArgs = decode_args(METHOD_SKETCH_DELETE_DIMENSION, request)?;
    let id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let mut geom = clone_geom(ctx, id)?;
    let (cid, _) = dimension_entry_at(&geom, args.dimension_index)?;
    geom.remove_dimensional_constraint(cid)
        .map_err(|e| Error(format!("delete dimension {}: {e}", cid.0)))?;
    let dof = analyze_dof(ctx, &geom);
    ctx.sketches
        .replace_geometry(id, geom)
        .map_err(|e| Error(e.to_string()))?;
    encode_reply(&DeleteSketchDimensionResult { dof })
}

fn move_dimension(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: MoveSketchDimensionArgs = decode_args(METHOD_SKETCH_MOVE_DIMENSION, request)?;
    let id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let (cid, _) = lookup_sketch_dimension(ctx, id, args.dimension_index)?;
    let pos = extract_point_2d(args.text_point.as_deref())?;
    ctx.sketches
        .set_dimension_text_point(id, cid, pos)
        .map_err(|e| Error(e.to_string()))?;
    ok_reply()
}

fn lookup_sketch_dimension(
    ctx: &SketchWireContext<'_>,
    id: DocumentSketchId,
    dimension_index: i64,
) -> Result<(SketchConstraintId, u64), Error> {
    let placed = ctx.sketches.get(id).map_err(|e| Error(e.to_string()))?;
    dimension_entry_at(placed.geometry(), dimension_index)
}

fn drive_dimension(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: DriveDimensionArgs = decode_args(METHOD_SKETCH_DRIVE_DIMENSION, request)?;
    let id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let (cid, param_id) = lookup_sketch_dimension(ctx, id, args.dimension_index)?;
    apply_dimension_drive_flags(ctx, id, cid, &args)?;
    let expr = args.expression.trim();
    if !expr.is_empty() && is_reference_dimension(ctx, id, cid)? {
        return Err(Error(format!(
            "dimensionIndex {} ({expr:?}): cannot drive a read-only reference dimension",
            args.dimension_index
        )));
    }
    apply_dimension_expression(ctx, id, param_id, expr)?;
    ok_reply()
}

fn is_reference_dimension(
    ctx: &SketchWireContext<'_>,
    id: DocumentSketchId,
    cid: SketchConstraintId,
) -> Result<bool, Error> {
    ctx.sketches
        .get(id)
        .map_err(|e| Error(e.to_string()))?
        .geometry()
        .dimension_is_reference(cid)
        .map_err(|e| Error(e.to_string()))
}

fn apply_dimension_drive_flags(
    ctx: &mut SketchWireContext<'_>,
    id: DocumentSketchId,
    cid: SketchConstraintId,
    args: &DriveDimensionArgs,
) -> Result<(), Error> {
    if args.set_driven {
        ctx.sketches
            .set_dimension_reference(id, cid, args.driven)
            .map_err(|e| Error(e.to_string()))?;
    }
    if args.set_limits {
        apply_dimension_limits(ctx, id, cid, args.min, args.max)?;
    }
    Ok(())
}

fn apply_dimension_limits(
    ctx: &mut SketchWireContext<'_>,
    id: DocumentSketchId,
    cid: SketchConstraintId,
    lower: f64,
    upper: f64,
) -> Result<(), Error> {
    let lim = SketchDimensionLimits { lower, upper };
    ctx.sketches
        .set_dimension_limits(id, cid, lim)
        .map_err(|e| Error(e.to_string()))
}

fn apply_dimension_expression(
    ctx: &mut SketchWireContext<'_>,
    sk_id: DocumentSketchId,
    param_id: u64,
    expr: &str,
) -> Result<(), Error> {
    if expr.is_empty() {
        return Ok(());
    }
    ctx.host
        .parameters
        .set_expression(param_id, expr)
        .map_err(|e| Error(format!("expression {expr:?} for parameter {param_id}: {e}")))?;
    ctx.host
        .updated_expressions
        .push((param_id, expr.to_owned()));
    solve_and_replace_sketch(ctx, sk_id)
}

fn solve_and_replace_sketch(
    ctx: &mut SketchWireContext<'_>,
    sk_id: DocumentSketchId,
) -> Result<(), Error> {
    let geom = clone_geom(ctx, sk_id)?;
    let outcome = geom
        .solve(&ctx.host.parameters, SolveOptions::default(), || false)
        .map_err(|e| Error(format!("driveDimension solve sketch {}: {e}", sk_id.0)))?;
    ctx.sketches
        .replace_geometry(sk_id, outcome.into_candidate())
        .map_err(|e| Error(e.to_string()))
}

fn auto_dimension(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchArgs = decode_args(METHOD_SKETCH_AUTO_DIMENSION, request)?;
    let id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let mut geom = clone_geom(ctx, id)?;
    let opts = AutoDimensionOptions {
        curves: Vec::new(),
        dimensions: true,
        constraints: true,
    };
    let plan = plan_auto_dimension(&geom, &opts, &ctx.units)
        .map_err(|e| Error(format!("autoDimension sketch {}: {e}", id.0)))?;
    let added = apply_auto_dimension_plan(ctx, &mut geom, &plan)?;
    let dof = analyze_dof(ctx, &geom);
    ctx.sketches
        .replace_geometry(id, geom)
        .map_err(|e| Error(e.to_string()))?;
    encode_reply(&AutoDimensionResult { added, dof })
}

fn apply_auto_dimension_plan(
    ctx: &mut SketchWireContext<'_>,
    geom: &mut Sketch2D,
    plan: &crate::sketch::AutoDimensionPlan,
) -> Result<i64, Error> {
    let mut added: i64 = 0;
    for constraint in &plan.constraints {
        let cid = alloc_constraint_id(ctx)?;
        if constraint.append(geom, cid).is_ok() {
            added += 1;
        }
    }
    for dim in &plan.dimensions {
        if append_auto_dimension(ctx, geom, dim)? {
            added += 1;
        }
    }
    Ok(added)
}

fn append_auto_dimension(
    ctx: &mut SketchWireContext<'_>,
    geom: &mut Sketch2D,
    dim: &crate::sketch::AutoDimensionEntry,
) -> Result<bool, Error> {
    let (param_id, name) = allocate_auto_parameter(ctx, &dim.expression)?;
    let cid = alloc_constraint_id(ctx)?;
    if dim.operands.append(geom, cid, param_id).is_err() {
        let _ = ctx.host.parameters.remove(param_id);
        return Ok(false);
    }
    ctx.host.added_parameters.push((
        param_id,
        name,
        dim.expression.clone(),
        dim.operands.dimension(),
    ));
    Ok(true)
}

fn allocate_auto_parameter(
    ctx: &mut SketchWireContext<'_>,
    expr: &str,
) -> Result<(u64, String), Error> {
    let param_id = ctx
        .allocator
        .allocate()
        .map_err(|e| Error(format!("allocate parameter id: {e}")))?;
    let name = next_unused_param_name(&ctx.host.parameters, param_id);
    ctx.host
        .parameters
        .insert_expression(param_id, &name, MODEL_PARAM, expr)
        .map_err(|e| Error(format!("autoDimension parameter {name:?} = {expr:?}: {e}")))?;
    Ok((param_id, name))
}

fn next_unused_param_name(
    params: &oblikovati_parameters::ParameterCollection<u64>,
    seed: u64,
) -> String {
    let mut ord = seed;
    while params.find(&format!("d{ord}")).is_some() {
        ord += 1;
    }
    format!("d{ord}")
}

fn alloc_constraint_id(ctx: &mut SketchWireContext<'_>) -> Result<SketchConstraintId, Error> {
    ctx.allocator
        .allocate()
        .map(SketchConstraintId)
        .map_err(|e| Error(format!("allocate constraint id: {e}")))
}

fn clone_geom(ctx: &SketchWireContext<'_>, id: DocumentSketchId) -> Result<Sketch2D, Error> {
    Ok(ctx
        .sketches
        .get(id)
        .map_err(|e| Error(e.to_string()))?
        .geometry()
        .clone())
}

fn analyze_dof(ctx: &SketchWireContext<'_>, geom: &Sketch2D) -> i64 {
    geom.analyze(&ctx.host.parameters, DOF_TOL_CM)
        .map(|a| a.degrees_of_freedom as i64)
        .unwrap_or(0)
}

fn constraint_id_at(geom: &Sketch2D, index: i64) -> Result<SketchConstraintId, Error> {
    let idx = usize::try_from(index).map_err(|_| {
        Error(format!(
            "constraintIndex {index}: expected non-negative integer"
        ))
    })?;
    geom.constraints().get(idx).map(|c| c.id).ok_or_else(|| {
        Error(format!(
            "constraintIndex {index}: expected index in 0..{}",
            geom.constraints().len()
        ))
    })
}

fn dimension_entry_at(geom: &Sketch2D, index: i64) -> Result<(SketchConstraintId, u64), Error> {
    let count = geom.dimensional_constraints().count();
    let idx = usize::try_from(index).map_err(|_| {
        Error(format!(
            "dimensionIndex {index}: expected index in 0..{count}"
        ))
    })?;
    geom.dimensional_constraints()
        .nth(idx)
        .map(|(c, param_id)| (c.id, param_id))
        .ok_or_else(|| {
            Error(format!(
                "dimensionIndex {index}: expected index in 0..{count}"
            ))
        })
}

fn extract_point_2d(raw: Option<&[f64]>) -> Result<[f64; 2], Error> {
    match raw {
        Some([x, y, ..]) if x.is_finite() && y.is_finite() => Ok([*x, *y]),
        other => Err(Error(format!(
            "textPoint {other:?}: expected finite [x, y] coordinates"
        ))),
    }
}

fn constraint_kind_name(relation: &PlanarConstraint) -> &'static str {
    match relation {
        PlanarConstraint::Coincident { .. } => "coincident",
        PlanarConstraint::Ground { .. } => "fix",
        PlanarConstraint::Horizontal { .. } => "horizontal",
        PlanarConstraint::Vertical { .. } => "vertical",
        PlanarConstraint::EqualRadius { .. } => "equal",
        PlanarConstraint::Concentric { .. } => "concentric",
        _ => "constraint",
    }
}
