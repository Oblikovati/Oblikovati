// SPDX-License-Identifier: GPL-2.0-only

//! Local Jacobian structure; these results do not establish nonlinear convergence.
use crate::{
    linalg::{
        ColumnPivotedQr, DenseMatrix, LinearAlgebraError,
        components::{
            partition_sparse_components, sparse_leading_column_norm, sparse_matrix_scale,
        },
    },
    residual::ResidualEvaluation,
};
use std::{collections::BTreeSet, fmt};
mod freedom;
pub use freedom::coordinate_freedoms;

/// Go-compatible structural status; redundant rows take precedence over free variables.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConstraintStatus {
    WellConstrained,
    UnderConstrained,
    OverConstrained,
}
impl fmt::Display for ConstraintStatus {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        output.write_str(match self {
            Self::WellConstrained => "well-constrained",
            Self::UnderConstrained => "under-constrained",
            Self::OverConstrained => "over-constrained",
        })
    }
}

/// Numerical freedom and row dependence at the captured evaluation point.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConstraintStructure {
    pub variables: usize,
    pub equations: usize,
    pub rank: usize,
    pub degrees_of_freedom: usize,
    pub redundant_equations: usize,
    pub status: ConstraintStatus,
}

/// Analyze unit-normalized Jacobian rows at an explicit relative pivot tolerance.
/// Example: `let structure = analyze_structure(&evaluation, 1e-9)?;`.
pub fn analyze_structure(
    evaluation: &ResidualEvaluation,
    tolerance: f64,
) -> Result<ConstraintStructure, LinearAlgebraError> {
    let normalized = normalized_sparse_jacobian(evaluation);
    let rank = sparse_block_rank(&normalized, evaluation.variable_count(), tolerance)?;
    Ok(structure(
        evaluation.variable_count(),
        evaluation.values().len(),
        rank,
    ))
}

/// Identify sources whose individual removal preserves the full numerical rank.
/// These are alternative removals, not a set that can safely be deleted together.
/// Example: `let candidates = redundant_sources(&evaluation, 1e-9)?;`.
pub fn redundant_sources(
    evaluation: &ResidualEvaluation,
    tolerance: f64,
) -> Result<Vec<usize>, LinearAlgebraError> {
    let columns = evaluation.variable_count();
    let normalized = normalized_sparse_jacobian(evaluation);
    let rank = sparse_block_rank(&normalized, columns, tolerance)?;
    if normalized.len() == rank {
        return Ok(vec![]);
    }
    let mut candidates = Vec::new();
    for (source, range) in evaluation.source_rows().iter().enumerate() {
        if !range.is_empty() && source_is_redundant(&normalized, columns, range, rank, tolerance)? {
            candidates.push(source);
        }
    }
    Ok(candidates)
}

fn source_is_redundant(
    normalized: &[Vec<(usize, f64)>],
    columns: usize,
    range: &std::ops::Range<usize>,
    full_rank: usize,
    tolerance: f64,
) -> Result<bool, LinearAlgebraError> {
    let retained: Vec<Vec<(usize, f64)>> = normalized
        .iter()
        .enumerate()
        .filter(|(row, _)| !range.contains(row))
        .map(|(_, row)| row.clone())
        .collect();
    Ok(sparse_block_rank(&retained, columns, tolerance)? == full_rank)
}

fn sparse_block_rank(
    rows: &[Vec<(usize, f64)>],
    columns: usize,
    tolerance: f64,
) -> Result<usize, LinearAlgebraError> {
    let components = partition_sparse_components(rows, columns, &BTreeSet::new());
    if components.is_empty() {
        return Ok(ColumnPivotedQr::factor(&DenseMatrix::new(0, vec![])?, tolerance)?.rank());
    }
    let scale = sparse_matrix_scale(rows);
    let first = sparse_leading_column_norm(rows, columns, scale);
    let mut rank = 0;
    for component in &components {
        let sub = component.extract_sparse(rows)?;
        rank += ColumnPivotedQr::factor_with_reference(&sub, tolerance, scale, first)?.rank();
    }
    Ok(rank)
}

fn normalized_sparse_jacobian(evaluation: &ResidualEvaluation) -> Vec<Vec<(usize, f64)>> {
    evaluation
        .sparse_jacobian()
        .iter()
        .map(|row| crate::row_scaling::RowScale::new_sparse(row).sparse_row(row))
        .collect()
}

fn structure(variables: usize, equations: usize, rank: usize) -> ConstraintStructure {
    let degrees_of_freedom = variables - rank;
    let redundant_equations = equations - rank;
    let status = if redundant_equations > 0 {
        ConstraintStatus::OverConstrained
    } else if degrees_of_freedom > 0 {
        ConstraintStatus::UnderConstrained
    } else {
        ConstraintStatus::WellConstrained
    };
    ConstraintStructure {
        variables,
        equations,
        rank,
        degrees_of_freedom,
        redundant_equations,
        status,
    }
}
