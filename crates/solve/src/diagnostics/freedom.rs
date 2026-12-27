// SPDX-License-Identifier: GPL-2.0-only
use super::{ColumnPivotedQr, LinearAlgebraError, ResidualEvaluation, normalized_sparse_jacobian};
use crate::linalg::{
    DenseMatrix,
    components::{MatrixComponent, partition_sparse_components, sparse_matrix_scale},
};
use std::collections::BTreeSet;

/// Classify local coordinate freedom using the normalized Jacobian row space.
/// Rank and squared projection thresholds are explicit; this does not prove finite motion.
/// Example: `let movable = coordinate_freedoms(&evaluation, 1e-9, 1e-6)?;`.
pub fn coordinate_freedoms(
    evaluation: &ResidualEvaluation,
    rank_tolerance: f64,
    squared_freedom_tolerance: f64,
) -> Result<Vec<bool>, LinearAlgebraError> {
    validate_freedom_tolerance(squared_freedom_tolerance)?;
    let normalized = normalized_sparse_jacobian(evaluation);
    let columns = evaluation.variable_count();
    let components = partition_sparse_components(&normalized, columns, &BTreeSet::new());
    let mut movable = vec![true; columns];
    if components.is_empty() {
        ColumnPivotedQr::factor(&DenseMatrix::new(0, vec![])?, rank_tolerance)?;
        return Ok(movable);
    }
    let tolerances = (rank_tolerance, squared_freedom_tolerance);
    classify_all_components(&normalized, &components, tolerances, &mut movable)?;
    Ok(movable)
}

fn classify_all_components(
    normalized: &[Vec<(usize, f64)>],
    components: &[MatrixComponent],
    (rank_tolerance, squared_freedom_tolerance): (f64, f64),
    movable: &mut [bool],
) -> Result<(), LinearAlgebraError> {
    let scale = sparse_matrix_scale(normalized);
    let first = leading_sparse_row_norm(normalized, scale);
    let params = (rank_tolerance, squared_freedom_tolerance, scale, first);
    for component in components {
        classify_component(normalized, component, params, movable)?;
    }
    Ok(())
}

fn classify_component(
    normalized: &[Vec<(usize, f64)>],
    component: &MatrixComponent,
    params: (f64, f64, f64, f64),
    movable: &mut [bool],
) -> Result<(), LinearAlgebraError> {
    let (rank_tolerance, squared_freedom_tolerance, scale, first) = params;
    let sub_t = component.extract_sparse(normalized)?.transpose();
    let qr = ColumnPivotedQr::factor_with_reference(&sub_t, rank_tolerance, scale, first)?;
    for (&column, residual) in component
        .columns
        .iter()
        .zip(qr.coordinate_projection_residuals()?)
    {
        movable[column] = residual > squared_freedom_tolerance;
    }
    Ok(())
}

fn leading_sparse_row_norm(rows: &[Vec<(usize, f64)>], scale: f64) -> f64 {
    rows.iter().fold(0.0_f64, |best, row| {
        best.max(scaled_sparse_row_norm(row, scale))
    })
}

fn scaled_sparse_row_norm(row: &[(usize, f64)], scale: f64) -> f64 {
    let mut norm = 0.0_f64;
    for &(_, value) in row {
        if value != 0.0 {
            norm = norm.hypot(value / scale);
        }
    }
    norm
}

fn validate_freedom_tolerance(tolerance: f64) -> Result<(), LinearAlgebraError> {
    if !tolerance.is_finite() || tolerance <= 0.0 || tolerance >= 1.0 {
        return Err(LinearAlgebraError(format!(
            "squared coordinate-freedom tolerance {tolerance:?}: expected a finite value strictly between 0 and 1"
        )));
    }
    Ok(())
}
