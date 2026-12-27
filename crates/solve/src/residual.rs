// SPDX-License-Identifier: GPL-2.0-only

//! Residual values and Jacobian rows from one immutable automatic-differentiation pass.
mod error;
use crate::ad::DualNumber;
pub use error::{EvaluationError, ResidualError};
use std::ops::Range;

/// The physical domain used for satisfaction, separate from numerical step conditioning.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResidualTolerance {
    /// Gradient-normalized displacement retained for existing sources.
    ModelRelative,
    /// A working-unit length divided by the frozen model scale.
    ModelLength,
    /// A direct angular or dimensionless equation value.
    Unitless,
}

/// Physical unit of a raw equation value; it is not a certified error bound.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ResidualValueUnit {
    Length,
    Radians,
    Dimensionless,
    #[default]
    Unknown,
}

/// A constraint's equations, expressed with the shared derivative primitives.
pub trait ResidualSource {
    /// Declare the convergence domain; example: a radian error returns `ResidualTolerance::Unitless`.
    fn tolerance_kind(&self) -> ResidualTolerance {
        ResidualTolerance::ModelRelative
    }

    /// Select a row's convergence domain; example: a mixed source declares row 0 unitless and row 1 model-relative.
    fn equation_tolerance(&self, _row: usize) -> ResidualTolerance {
        self.tolerance_kind()
    }

    /// Describe the raw row's physical unit; example: an unknown equation returns `Unknown`.
    fn equation_unit(&self, _row: usize) -> ResidualValueUnit {
        ResidualValueUnit::Unknown
    }

    /// Evaluate local variables in declared order, returning the declared number of equations.
    /// Example: `Ok(vec![variables[1].minus(&variables[0])?.shifted(-2.0)?])`.
    fn evaluate(&self, variables: &[DualNumber]) -> Result<Vec<DualNumber>, ResidualError>;
}

/// One source's local-to-global variable mapping and stable equation count.
pub struct ResidualBlock<'a> {
    pub source: &'a dyn ResidualSource,
    pub variables: &'a [usize],
    pub equations: usize,
}

/// Owned evaluation in source/equation order; each row has one column per global variable.
#[derive(Clone, Debug, PartialEq)]
pub struct ResidualEvaluation {
    values: Vec<f64>,
    jacobian: Vec<Vec<f64>>,
    sparse_jacobian: Vec<Vec<(usize, f64)>>,
    source_rows: Vec<Range<usize>>,
    variables: usize,
}
impl ResidualEvaluation {
    /// Inspect equation values; example: `evaluation.values()`.
    pub fn values(&self) -> &[f64] {
        &self.values
    }
    /// Inspect partial derivatives in global variable order; example: `evaluation.jacobian()`.
    pub fn jacobian(&self) -> &[Vec<f64>] {
        &self.jacobian
    }
    /// Inspect non-zero `(column, partial)` entries per row in ascending column order.
    pub(crate) fn sparse_jacobian(&self) -> &[Vec<(usize, f64)>] {
        &self.sparse_jacobian
    }
    /// Map diagnostics back to source blocks, including empty sources; example: `evaluation.source_rows()[0].clone()`.
    pub fn source_rows(&self) -> &[Range<usize>] {
        &self.source_rows
    }
    /// Retain the column count even for an empty equation system; example: `evaluation.variable_count()`.
    pub fn variable_count(&self) -> usize {
        self.variables
    }
}

/// Evaluate all sources once without writing or perturbing input values.
/// Example: `let evaluation = evaluate_residuals(&[1.5, 4.0], &blocks)?;`.
pub fn evaluate_residuals(
    values: &[f64],
    blocks: &[ResidualBlock<'_>],
) -> Result<ResidualEvaluation, EvaluationError> {
    validate_indices(values.len(), blocks)?;
    validate_values(values)?;
    let mut result = ResidualEvaluation {
        values: vec![],
        jacobian: vec![],
        sparse_jacobian: vec![],
        source_rows: vec![],
        variables: values.len(),
    };
    for (index, block) in blocks.iter().enumerate() {
        evaluate_block(values, block, index, &mut result)?;
    }
    Ok(result)
}

fn validate_values(values: &[f64]) -> Result<(), EvaluationError> {
    for &value in values {
        DualNumber::constant(value).map_err(EvaluationError::Input)?;
    }
    Ok(())
}

fn seed_local_variables(
    values: &[f64],
    variables: &[usize],
) -> Result<Vec<DualNumber>, EvaluationError> {
    // Extra trailing slot stays 0.0 in every seed so untouched columns retain exact signed-zero bits.
    let width = variables.len() + 1;
    variables
        .iter()
        .enumerate()
        .map(|(local, &global)| {
            DualNumber::variable(values[global], local, width).map_err(EvaluationError::Input)
        })
        .collect()
}

fn validate_indices(count: usize, blocks: &[ResidualBlock<'_>]) -> Result<(), EvaluationError> {
    for (block, source) in blocks.iter().enumerate() {
        if let Some((local, &global)) = source
            .variables
            .iter()
            .enumerate()
            .find(|(_, global)| **global >= count)
        {
            return Err(EvaluationError::Variable {
                block,
                local,
                global,
                count,
            });
        }
    }
    Ok(())
}

fn evaluate_block(
    values: &[f64],
    block: &ResidualBlock<'_>,
    index: usize,
    result: &mut ResidualEvaluation,
) -> Result<(), EvaluationError> {
    let equations = evaluate_source_equations(values, block, index)?;
    let start = result.values.len();
    for (row, value) in equations.iter().enumerate() {
        append_equation(result, value, block.variables, index, row)?;
    }
    result.source_rows.push(start..result.values.len());
    Ok(())
}

fn evaluate_source_equations(
    values: &[f64],
    block: &ResidualBlock<'_>,
    index: usize,
) -> Result<Vec<DualNumber>, EvaluationError> {
    let local = seed_local_variables(values, block.variables)?;
    let equations = block
        .source
        .evaluate(&local)
        .map_err(|cause| EvaluationError::Source {
            block: index,
            cause,
        })?;
    check_equation_count(index, block.equations, equations.len())?;
    Ok(equations)
}

fn check_equation_count(
    block: usize,
    expected: usize,
    actual: usize,
) -> Result<(), EvaluationError> {
    if actual != expected {
        return Err(EvaluationError::Rows {
            block,
            expected,
            actual,
        });
    }
    Ok(())
}

fn append_equation(
    result: &mut ResidualEvaluation,
    value: &DualNumber,
    variables: &[usize],
    block: usize,
    row: usize,
) -> Result<(), EvaluationError> {
    let gradient = value.gradient();
    check_gradient_width(gradient.len(), variables, result.variables, block, row)?;
    result.values.push(value.value());
    let (dense, sparse) = scatter_gradient(gradient, variables, result.variables);
    result.jacobian.push(dense);
    result.sparse_jacobian.push(sparse);
    Ok(())
}

fn check_gradient_width(
    actual: usize,
    variables: &[usize],
    expected_global: usize,
    block: usize,
    row: usize,
) -> Result<(), EvaluationError> {
    if actual != 0 && actual != expected_local_width(variables) {
        return Err(EvaluationError::Columns {
            block,
            row,
            expected: expected_global,
            actual,
        });
    }
    Ok(())
}

fn expected_local_width(variables: &[usize]) -> usize {
    if variables.is_empty() {
        0
    } else {
        variables.len() + 1
    }
}

fn scatter_gradient(
    gradient: &[f64],
    variables: &[usize],
    total: usize,
) -> (Vec<f64>, Vec<(usize, f64)>) {
    if gradient.is_empty() {
        return (vec![0.0; total], Vec::new());
    }
    let mut row = vec![gradient[variables.len()]; total];
    let mut touched = accumulate_local_gradient(gradient, variables, &mut row);
    touched.sort_unstable();
    let sparse = touched
        .into_iter()
        .filter_map(|col| (row[col] != 0.0).then_some((col, row[col])))
        .collect();
    (row, sparse)
}

fn accumulate_local_gradient(gradient: &[f64], variables: &[usize], row: &mut [f64]) -> Vec<usize> {
    let mut touched = Vec::with_capacity(variables.len());
    for (local, &global) in variables.iter().enumerate() {
        if variables[..local].contains(&global) {
            row[global] += gradient[local];
        } else {
            row[global] = gradient[local];
            touched.push(global);
        }
    }
    touched
}
