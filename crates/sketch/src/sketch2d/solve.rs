// SPDX-License-Identifier: GPL-2.0-only
//! Nonlinear constraint solver bridge using `oblikovati-solve` and `oblikovati-parameters`.

use super::{Sketch2D, SketchConstraint, SketchEntity};
use crate::error::SketchError;
use oblikovati_parameters::ParameterSheet;
use oblikovati_solve::{
    ad::DualNumber,
    nonlinear::{NonlinearResult, SolveOptions, SolveTermination, solve_constraints},
    residual::{ResidualBlock, ResidualError, ResidualSource, ResidualTolerance},
};
use std::collections::BTreeMap;

/// Outcome of solving a [`Sketch2D`]'s constraints with `oblikovati-solve`.
#[derive(Clone, Debug, PartialEq)]
pub struct SketchSolveReport {
    pub converged: bool,
    pub degrees_of_freedom: usize,
    pub iterations: usize,
    pub max_residual: f64,
    pub conflicting_constraints: Vec<u64>,
}

enum ResidualOp {
    Fix([f64; 2]),
    Coincident,
    Horizontal,
    Vertical,
    Distance(f64),
    Parallel,
    Perpendicular,
}

impl ResidualSource for ResidualOp {
    fn tolerance_kind(&self) -> ResidualTolerance {
        ResidualTolerance::ModelLength
    }

    fn evaluate(&self, vars: &[DualNumber]) -> Result<Vec<DualNumber>, ResidualError> {
        match self {
            Self::Fix([tx, ty]) => Ok(vec![vars[0].shifted(-tx)?, vars[1].shifted(-ty)?]),
            Self::Coincident => Ok(vec![vars[0].minus(&vars[2])?, vars[1].minus(&vars[3])?]),
            Self::Horizontal => Ok(vec![vars[1].minus(&vars[3])?]),
            Self::Vertical => Ok(vec![vars[0].minus(&vars[2])?]),
            Self::Distance(target) => eval_distance(vars, *target),
            Self::Parallel => eval_parallel(vars),
            Self::Perpendicular => eval_perpendicular(vars),
        }
    }
}

fn eval_distance(vars: &[DualNumber], target: f64) -> Result<Vec<DualNumber>, ResidualError> {
    let dx = vars[2].minus(&vars[0])?;
    let dy = vars[3].minus(&vars[1])?;
    Ok(vec![dx.hypot(&dy)?.shifted(-target)?])
}

fn eval_parallel(vars: &[DualNumber]) -> Result<Vec<DualNumber>, ResidualError> {
    let dx1 = vars[2].minus(&vars[0])?;
    let dy1 = vars[3].minus(&vars[1])?;
    let dx2 = vars[6].minus(&vars[4])?;
    let dy2 = vars[7].minus(&vars[5])?;
    Ok(vec![dx1.product(&dy2)?.minus(&dy1.product(&dx2)?)?])
}

fn eval_perpendicular(vars: &[DualNumber]) -> Result<Vec<DualNumber>, ResidualError> {
    let dx1 = vars[2].minus(&vars[0])?;
    let dy1 = vars[3].minus(&vars[1])?;
    let dx2 = vars[6].minus(&vars[4])?;
    let dy2 = vars[7].minus(&vars[5])?;
    Ok(vec![dx1.product(&dx2)?.plus(&dy1.product(&dy2)?)?])
}

type OpEntry = (u64, ResidualOp, Vec<usize>, usize);

struct CompiledSystem {
    values: Vec<f64>,
    point_slots: BTreeMap<u64, usize>,
    ops: Vec<OpEntry>,
}

pub(super) fn solve_sketch(
    sketch: &mut Sketch2D,
    parameters: Option<&ParameterSheet>,
) -> Result<SketchSolveReport, SketchError> {
    let system = compile_system(sketch, parameters)?;
    if system.values.is_empty() || system.ops.is_empty() {
        return Ok(unconstrained_report(system.values.len()));
    }
    let blocks = make_blocks(&system.ops);
    let result = solve_constraints(&system.values, &blocks, SolveOptions::default(), || false)?;
    apply_solved_positions(sketch, &system.point_slots, &result.values);
    Ok(build_report(&result, &system.ops))
}

fn make_blocks(ops: &[OpEntry]) -> Vec<ResidualBlock<'_>> {
    ops.iter()
        .map(|(_, op, vars, eqs)| ResidualBlock {
            source: op,
            variables: vars,
            equations: *eqs,
        })
        .collect()
}

fn build_report(result: &NonlinearResult, ops: &[OpEntry]) -> SketchSolveReport {
    let conflicting = result
        .conflicts
        .iter()
        .filter_map(|&idx| ops.get(idx).map(|(id, ..)| *id))
        .collect();
    SketchSolveReport {
        converged: result.termination == SolveTermination::Converged,
        degrees_of_freedom: result.structure.degrees_of_freedom,
        iterations: result.iterations,
        max_residual: result.relative_residual,
        conflicting_constraints: conflicting,
    }
}

fn unconstrained_report(variables: usize) -> SketchSolveReport {
    SketchSolveReport {
        converged: true,
        degrees_of_freedom: variables,
        iterations: 0,
        max_residual: 0.0,
        conflicting_constraints: Vec::new(),
    }
}

struct IndexedEntities {
    values: Vec<f64>,
    slots: BTreeMap<u64, usize>,
    lines: BTreeMap<u64, (u64, u64)>,
}

fn compile_system(
    sketch: &Sketch2D,
    parameters: Option<&ParameterSheet>,
) -> Result<CompiledSystem, SketchError> {
    let idx = index_entities(sketch);
    let ops = compile_constraints(sketch, parameters, &idx.slots, &idx.lines)?;
    Ok(CompiledSystem {
        values: idx.values,
        point_slots: idx.slots,
        ops,
    })
}

fn index_entities(sketch: &Sketch2D) -> IndexedEntities {
    let (mut values, mut slots, mut lines) = (Vec::new(), BTreeMap::new(), BTreeMap::new());
    for entity in sketch.entities() {
        match entity {
            SketchEntity::Point { id, position, .. } => {
                slots.insert(*id, values.len());
                values.extend_from_slice(position);
            }
            SketchEntity::Line { id, start, end, .. } => {
                lines.insert(*id, (*start, *end));
            }
            _ => {}
        }
    }
    IndexedEntities {
        values,
        slots,
        lines,
    }
}

fn compile_constraints(
    sketch: &Sketch2D,
    parameters: Option<&ParameterSheet>,
    slots: &BTreeMap<u64, usize>,
    lines: &BTreeMap<u64, (u64, u64)>,
) -> Result<Vec<OpEntry>, SketchError> {
    let mut ops = Vec::new();
    for constraint in sketch.constraints() {
        if let Some(entry) = compile_one(constraint, parameters, slots, lines)? {
            ops.push(entry);
        }
    }
    Ok(ops)
}

fn compile_one(
    c: &SketchConstraint,
    params: Option<&ParameterSheet>,
    slots: &BTreeMap<u64, usize>,
    lines: &BTreeMap<u64, (u64, u64)>,
) -> Result<Option<OpEntry>, SketchError> {
    if let Some(op) = compile_point_constraint(c, slots)? {
        return Ok(Some(op));
    }
    compile_line_or_dim(c, params, slots, lines)
}

fn compile_point_constraint(
    c: &SketchConstraint,
    slots: &BTreeMap<u64, usize>,
) -> Result<Option<OpEntry>, SketchError> {
    use SketchConstraint as C;
    match *c {
        C::Fix {
            id,
            point,
            position,
        } => fix_op(id, point, position, slots),
        C::Coincident {
            id,
            first_point: a,
            second_point: b,
        } => point_pair_op(id, ResidualOp::Coincident, (a, b), 2, slots),
        _ => compile_axis_constraint(c, slots),
    }
}

fn compile_axis_constraint(
    c: &SketchConstraint,
    slots: &BTreeMap<u64, usize>,
) -> Result<Option<OpEntry>, SketchError> {
    use SketchConstraint as C;
    match *c {
        C::Horizontal {
            id,
            first_point: a,
            second_point: b,
        } => point_pair_op(id, ResidualOp::Horizontal, (a, b), 1, slots),
        C::Vertical {
            id,
            first_point: a,
            second_point: b,
        } => point_pair_op(id, ResidualOp::Vertical, (a, b), 1, slots),
        _ => Ok(None),
    }
}

fn fix_op(
    id: u64,
    point: u64,
    position: [f64; 2],
    slots: &BTreeMap<u64, usize>,
) -> Result<Option<OpEntry>, SketchError> {
    Ok(Some((
        id,
        ResidualOp::Fix(position),
        point_vars(slots, point)?,
        2,
    )))
}

fn compile_line_or_dim(
    c: &SketchConstraint,
    params: Option<&ParameterSheet>,
    slots: &BTreeMap<u64, usize>,
    lines: &BTreeMap<u64, (u64, u64)>,
) -> Result<Option<OpEntry>, SketchError> {
    if let SketchConstraint::DistanceDimension {
        id,
        first_point: a,
        second_point: b,
        value,
        parameter_id,
        driven,
    } = *c
    {
        return compile_distance(id, (a, b), value, parameter_id, driven, params, slots);
    }
    compile_line_pair(c, slots, lines)
}

fn compile_line_pair(
    c: &SketchConstraint,
    slots: &BTreeMap<u64, usize>,
    lines: &BTreeMap<u64, (u64, u64)>,
) -> Result<Option<OpEntry>, SketchError> {
    use SketchConstraint as C;
    match *c {
        C::Parallel {
            id,
            first_line: a,
            second_line: b,
        } => line_pair_op(id, ResidualOp::Parallel, (a, b), slots, lines),
        C::Perpendicular {
            id,
            first_line: a,
            second_line: b,
        } => line_pair_op(id, ResidualOp::Perpendicular, (a, b), slots, lines),
        _ => Ok(None),
    }
}

fn point_pair_op(
    id: u64,
    op: ResidualOp,
    pts: (u64, u64),
    eqs: usize,
    slots: &BTreeMap<u64, usize>,
) -> Result<Option<OpEntry>, SketchError> {
    Ok(Some((id, op, pair_vars(slots, pts.0, pts.1)?, eqs)))
}

fn line_pair_op(
    id: u64,
    op: ResidualOp,
    pair: (u64, u64),
    slots: &BTreeMap<u64, usize>,
    lines: &BTreeMap<u64, (u64, u64)>,
) -> Result<Option<OpEntry>, SketchError> {
    Ok(Some((
        id,
        op,
        line_pair_vars(slots, lines, pair.0, pair.1)?,
        1,
    )))
}

fn compile_distance(
    id: u64,
    points: (u64, u64),
    value: f64,
    parameter_id: Option<u64>,
    driven: bool,
    parameters: Option<&ParameterSheet>,
    slots: &BTreeMap<u64, usize>,
) -> Result<Option<OpEntry>, SketchError> {
    if driven {
        return Ok(None);
    }
    let resolved = resolve_dimension_value(value, parameter_id, parameters)?;
    Ok(Some((
        id,
        ResidualOp::Distance(resolved),
        pair_vars(slots, points.0, points.1)?,
        1,
    )))
}

fn resolve_dimension_value(
    fallback: f64,
    parameter_id: Option<u64>,
    parameters: Option<&ParameterSheet>,
) -> Result<f64, SketchError> {
    let target = lookup_parameter_value(fallback, parameter_id, parameters)?;
    if !target.is_finite() || target <= 0.0 {
        return Err(SketchError::Definition(format!(
            "dimension target {target}: expected a finite positive length"
        )));
    }
    Ok(target)
}

fn lookup_parameter_value(
    fallback: f64,
    parameter_id: Option<u64>,
    parameters: Option<&ParameterSheet>,
) -> Result<f64, SketchError> {
    match (parameter_id, parameters) {
        (Some(id), Some(sheet)) => sheet
            .get(id)
            .and_then(|s| s.current_value())
            .map(|q| q.value)
            .ok_or_else(|| SketchError::InvalidReference(format!("unknown parameter {id}"))),
        _ => Ok(fallback),
    }
}

fn point_vars(slots: &BTreeMap<u64, usize>, point_id: u64) -> Result<Vec<usize>, SketchError> {
    let &slot = slots
        .get(&point_id)
        .ok_or_else(|| SketchError::InvalidReference(format!("unknown point {point_id}")))?;
    Ok(vec![slot, slot + 1])
}

fn pair_vars(
    slots: &BTreeMap<u64, usize>,
    first: u64,
    second: u64,
) -> Result<Vec<usize>, SketchError> {
    let mut vars = point_vars(slots, first)?;
    vars.extend(point_vars(slots, second)?);
    Ok(vars)
}

fn line_pair_vars(
    slots: &BTreeMap<u64, usize>,
    lines: &BTreeMap<u64, (u64, u64)>,
    first_line: u64,
    second_line: u64,
) -> Result<Vec<usize>, SketchError> {
    let &(a0, a1) = lines
        .get(&first_line)
        .ok_or_else(|| SketchError::InvalidReference(format!("unknown line {first_line}")))?;
    let &(b0, b1) = lines
        .get(&second_line)
        .ok_or_else(|| SketchError::InvalidReference(format!("unknown line {second_line}")))?;
    let mut vars = pair_vars(slots, a0, a1)?;
    vars.extend(pair_vars(slots, b0, b1)?);
    Ok(vars)
}

fn apply_solved_positions(sketch: &mut Sketch2D, slots: &BTreeMap<u64, usize>, values: &[f64]) {
    for entity in sketch.entities_mut() {
        if let SketchEntity::Point { id, position, .. } = entity
            && let Some(&slot) = slots.get(id)
        {
            *position = [values[slot], values[slot + 1]];
        }
    }
}
