// SPDX-License-Identifier: GPL-2.0-only
//! Sketch constraint listing/deletion, glyph visibility, dimension edit/move/delete,
//! and auto-dimension wire handlers.

use super::{
    SketchWireContext, decode_args, encode_reply, get_sketch, ok_reply, parse_length_cm,
    resolve_sketch_id,
};
use crate::sketch::{
    AutoDimensionOptions, PlanarConstraint, SketchConstraint, SketchConstraintId,
    SketchDimensionLimits, plan_auto_dimension,
};
use oblikovati_api::{Error, wire::*};
use oblikovati_parameters::ParameterCollection;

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
    let mut geom = ctx
        .sketches
        .get(id)
        .map_err(|e| Error(e.to_string()))?
        .geometry()
        .clone();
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
    let relation_ids = placed
        .geometry()
        .constraints()
        .iter()
        .map(|c| c.id.0)
        .collect();
    let hidden_ids = placed
        .hidden_constraint_glyphs()
        .iter()
        .map(|id| id.0)
        .collect();
    encode_reply(&ConstraintGlyphsVisibilityResult {
        shown: placed.constraints_shown(),
        relation_i_ds: Some(relation_ids),
        hidden_i_ds: Some(hidden_ids),
    })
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
    let mut geom = ctx
        .sketches
        .get(id)
        .map_err(|e| Error(e.to_string()))?
        .geometry()
        .clone();
    let cid = dimension_id_at(&geom, args.dimension_index)?;
    geom.remove_dimensional_constraint(cid)
        .map_err(|e| Error(format!("delete dimension {}: {e}", cid.0)))?;
    let dof = analyze_dof(&geom, &ctx.units);
    ctx.sketches
        .replace_geometry(id, geom)
        .map_err(|e| Error(e.to_string()))?;
    encode_reply(&DeleteSketchDimensionResult { dof })
}

fn move_dimension(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: MoveSketchDimensionArgs = decode_args(METHOD_SKETCH_MOVE_DIMENSION, request)?;
    let id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let cid = {
        let placed = ctx.sketches.get(id).map_err(|e| Error(e.to_string()))?;
        dimension_id_at(placed.geometry(), args.dimension_index)?
    };
    let pos = extract_point_2d(args.text_point.as_deref())?;
    ctx.sketches
        .set_dimension_text_point(id, cid, pos)
        .map_err(|e| Error(e.to_string()))?;
    ok_reply()
}

fn drive_dimension(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: DriveDimensionArgs = decode_args(METHOD_SKETCH_DRIVE_DIMENSION, request)?;
    let id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let cid = {
        let placed = ctx.sketches.get(id).map_err(|e| Error(e.to_string()))?;
        dimension_id_at(placed.geometry(), args.dimension_index)?
    };
    apply_dimension_drive_flags(ctx, id, cid, &args)?;
    ok_reply()
}

fn apply_dimension_drive_flags(
    ctx: &mut SketchWireContext<'_>,
    id: crate::document_sketch::DocumentSketchId,
    cid: SketchConstraintId,
    args: &DriveDimensionArgs,
) -> Result<(), Error> {
    if args.set_driven {
        ctx.sketches
            .set_dimension_reference(id, cid, args.driven)
            .map_err(|e| Error(e.to_string()))?;
    }
    if args.set_limits {
        let limits = SketchDimensionLimits {
            lower: args.min,
            upper: args.max,
        };
        ctx.sketches
            .set_dimension_limits(id, cid, limits)
            .map_err(|e| Error(e.to_string()))?;
    }
    if !args.expression.trim().is_empty() {
        let _ = parse_length_cm(&args.expression, &ctx.units, 0.0)?;
    }
    Ok(())
}

fn auto_dimension(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchArgs = decode_args(METHOD_SKETCH_AUTO_DIMENSION, request)?;
    let id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let placed = ctx.sketches.get(id).map_err(|e| Error(e.to_string()))?;
    let opts = AutoDimensionOptions {
        curves: Vec::new(),
        dimensions: true,
        constraints: true,
    };
    let plan = plan_auto_dimension(placed.geometry(), &opts, &ctx.units)
        .map_err(|e| Error(format!("autoDimension sketch {}: {e}", id.0)))?;
    let dof = analyze_dof(placed.geometry(), &ctx.units);
    encode_reply(&AutoDimensionResult {
        added: plan.dimensions.len() as i64,
        dof,
    })
}

fn analyze_dof(
    geom: &crate::sketch::Sketch2D,
    units: &oblikovati_foundation::UnitsOfMeasure,
) -> i64 {
    let params = ParameterCollection::<u64>::new(units.clone());
    geom.analyze(&params, DOF_TOL_CM)
        .map(|a| a.degrees_of_freedom as i64)
        .unwrap_or(0)
}

fn constraint_id_at(
    geom: &crate::sketch::Sketch2D,
    index: i64,
) -> Result<SketchConstraintId, Error> {
    if index < 0 {
        return Err(Error(format!(
            "constraintIndex {index}: expected non-negative"
        )));
    }
    geom.constraints()
        .get(index as usize)
        .map(|c| c.id)
        .ok_or_else(|| Error(format!("constraintIndex {index}: out of range")))
}

fn dimension_id_at(
    geom: &crate::sketch::Sketch2D,
    index: i64,
) -> Result<SketchConstraintId, Error> {
    if index < 0 {
        return Err(Error(format!(
            "dimensionIndex {index}: expected non-negative"
        )));
    }
    geom.dimensional_constraints()
        .nth(index as usize)
        .map(|(c, _)| c.id)
        .ok_or_else(|| Error(format!("dimensionIndex {index}: out of range")))
}

fn extract_point_2d(raw: Option<&[f64]>) -> Result<[f64; 2], Error> {
    match raw {
        Some([x, y, ..]) => Ok([*x, *y]),
        _ => Err(Error("textPoint: expected [x, y] coordinates".into())),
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
