// SPDX-License-Identifier: GPL-2.0-only
use super::{ColumnPivotedQr, DenseMatrix, LinearAlgebraError, reflector};

impl ColumnPivotedQr {
    /// Factor without normal equations or input mutation; equal pivots retain current column order.
    /// Example: `ColumnPivotedQr::factor(&matrix, 1e-9)?`.
    pub fn factor(
        matrix: &DenseMatrix,
        relative_tolerance: f64,
    ) -> Result<Self, LinearAlgebraError> {
        let scale = matrix_scale(&matrix.rows);
        Self::factor_scaled(matrix, relative_tolerance, scale, None)
    }

    /// Factor a block-diagonal component using the parent matrix's global scale and leading pivot norm.
    pub(crate) fn factor_with_reference(
        matrix: &DenseMatrix,
        relative_tolerance: f64,
        scale: f64,
        reference_first: f64,
    ) -> Result<Self, LinearAlgebraError> {
        Self::factor_scaled(matrix, relative_tolerance, scale, Some(reference_first))
    }

    fn factor_scaled(
        matrix: &DenseMatrix,
        relative_tolerance: f64,
        scale: f64,
        reference_first: Option<f64>,
    ) -> Result<Self, LinearAlgebraError> {
        validate_rank_tolerance(relative_tolerance)?;
        let mut factor = Self {
            triangular: scale_rows(&matrix.rows, scale),
            permutation: (0..matrix.columns).collect(),
            reflectors: vec![],
            scale,
        };
        factor.reduce(relative_tolerance, reference_first)?;
        Ok(factor)
    }

    fn reduce(
        &mut self,
        tolerance: f64,
        reference_first: Option<f64>,
    ) -> Result<(), LinearAlgebraError> {
        let columns = self.permutation.len();
        let mut norms = initial_column_norms(&self.triangular, columns);
        let mut dirty = vec![false; columns];
        let mut first = reference_first;
        for pivot in 0..self.triangular.len().min(columns) {
            let norm = self.pivot_column(pivot, &mut norms);
            let leading = *first.get_or_insert(norm);
            if norm == 0.0 || leading == 0.0 || norm / leading < tolerance {
                break;
            }
            self.eliminate_pivot(pivot, norm, &mut norms, &mut dirty)?;
        }
        Ok(())
    }

    fn eliminate_pivot(
        &mut self,
        pivot: usize,
        norm: f64,
        norms: &mut [f64],
        dirty: &mut [bool],
    ) -> Result<(), LinearAlgebraError> {
        let vector = reflector::build(&self.triangular, pivot, norm);
        reflector::apply_matrix(&mut self.triangular, pivot, &vector, dirty)?;
        for row in self.triangular.iter_mut().skip(pivot + 1) {
            row[pivot] = 0.0;
        }
        self.reflectors.push(vector);
        refresh_norms(&self.triangular, pivot, norms, dirty);
        Ok(())
    }

    fn pivot_column(&mut self, pivot: usize, norms: &mut [f64]) -> f64 {
        let mut best = pivot;
        let mut norm = norms[pivot];
        for (column, &candidate) in norms.iter().enumerate().skip(pivot + 1) {
            if candidate > norm {
                best = column;
                norm = candidate;
            }
        }
        if best != pivot {
            for row in &mut self.triangular {
                row.swap(pivot, best);
            }
            self.permutation.swap(pivot, best);
            norms.swap(pivot, best);
        }
        norm
    }
}

fn scale_rows(rows: &[Vec<f64>], scale: f64) -> Vec<Vec<f64>> {
    rows.iter()
        .map(|row| row.iter().map(|entry| entry / scale).collect())
        .collect()
}

fn initial_column_norms(rows: &[Vec<f64>], columns: usize) -> Vec<f64> {
    (0..columns).map(|col| column_norm(rows, 0, col)).collect()
}

fn matrix_scale(rows: &[Vec<f64>]) -> f64 {
    let scale = rows
        .iter()
        .flatten()
        .fold(0.0_f64, |largest, entry| largest.max(entry.abs()));
    if scale == 0.0 { 1.0 } else { scale }
}

fn validate_rank_tolerance(relative_tolerance: f64) -> Result<(), LinearAlgebraError> {
    if !relative_tolerance.is_finite() || relative_tolerance <= 0.0 || relative_tolerance >= 1.0 {
        return Err(LinearAlgebraError(format!(
            "rank tolerance {relative_tolerance:?}: expected a finite value strictly between 0 and 1"
        )));
    }
    Ok(())
}

fn refresh_norms(rows: &[Vec<f64>], pivot: usize, norms: &mut [f64], dirty: &mut [bool]) {
    let pivot_row = &rows[pivot];
    for column in pivot + 1..norms.len() {
        if dirty[column] || pivot_row[column] != 0.0 {
            norms[column] = column_norm(rows, pivot + 1, column);
            dirty[column] = false;
        }
    }
    dirty[pivot] = false;
}

fn column_norm(rows: &[Vec<f64>], start: usize, column: usize) -> f64 {
    let mut norm = 0.0_f64;
    for row in &rows[start..] {
        let value = row[column];
        if value != 0.0 {
            norm = norm.hypot(value);
        }
    }
    norm
}
