// SPDX-License-Identifier: GPL-2.0-only
//! Approximate inverse candidates; only the subsequent interval check can accept them.
use super::krawczyk::RootRow;

pub(super) fn from_rows(rows: &[RootRow]) -> Result<Vec<Vec<f64>>, String> {
    let n = rows.len();
    if n == 0 || rows.iter().any(|row| row.jacobian.len() != n) {
        return Err(format!(
            "Jacobian with {n} rows: expected a nonempty square matrix"
        ));
    }
    let mut matrix = midpoint_matrix(rows)?;
    let mut inverse: Vec<Vec<f64>> = (0..n)
        .map(|i| (0..n).map(|j| f64::from(i == j)).collect())
        .collect();
    for column in 0..n {
        eliminate_column(&mut matrix, &mut inverse, column)?;
    }
    Ok(inverse)
}
fn midpoint_matrix(rows: &[RootRow]) -> Result<Vec<Vec<f64>>, String> {
    rows.iter()
        .map(|row| {
            row.jacobian
                .iter()
                .map(|&[lo, hi]| {
                    if !lo.is_finite() || !hi.is_finite() || lo > hi {
                        return Err(format!(
                            "Jacobian interval [{lo:?}, {hi:?}]: expected finite ordered bounds"
                        ));
                    }
                    Ok(lo / 2.0 + hi / 2.0)
                })
                .collect()
        })
        .collect()
}
fn eliminate_column(
    matrix: &mut [Vec<f64>],
    inverse: &mut [Vec<f64>],
    column: usize,
) -> Result<(), String> {
    let n = matrix.len();
    let pivot = (column..n)
        .max_by(|&a, &b| matrix[a][column].abs().total_cmp(&matrix[b][column].abs()))
        .unwrap();
    matrix.swap(column, pivot);
    inverse.swap(column, pivot);
    let divisor = matrix[column][column];
    if divisor == 0.0 || !divisor.is_finite() {
        return Err(format!(
            "Jacobian pivot {divisor:?} at column {column}: expected a finite nonzero pivot"
        ));
    }
    for j in 0..n {
        matrix[column][j] /= divisor;
        inverse[column][j] /= divisor;
    }
    for i in 0..n {
        if i == column {
            continue;
        }
        let factor = matrix[i][column];
        for j in 0..n {
            matrix[i][j] -= factor * matrix[column][j];
            inverse[i][j] -= factor * inverse[column][j];
        }
    }
    if matrix
        .iter()
        .chain(inverse.iter())
        .flatten()
        .any(|value| !value.is_finite())
    {
        return Err(format!(
            "Jacobian elimination at column {column}: expected finite arithmetic"
        ));
    }
    Ok(())
}

#[cfg(test)]
#[path = "preconditioner_tests.rs"]
mod tests;
