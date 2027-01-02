// SPDX-License-Identifier: GPL-2.0-only
use super::{LinearAlgebraError, finite};

pub(super) fn build(rows: &[Vec<f64>], pivot: usize, norm: f64) -> Vec<f64> {
    // Normalize before the signed update so v*v cannot overflow (#3701).
    let mut vector: Vec<f64> = rows
        .iter()
        .skip(pivot)
        .map(|row| row[pivot] / norm)
        .collect();
    vector[0] += if vector[0] >= 0.0 { 1.0 } else { -1.0 };
    let length = vector
        .iter()
        .fold(0.0_f64, |norm, entry| norm.hypot(*entry));
    for entry in &mut vector {
        *entry /= length;
    }
    vector
}

pub(super) fn apply_matrix(
    rows: &mut [Vec<f64>],
    pivot: usize,
    vector: &[f64],
    dirty: &mut [bool],
) -> Result<(), LinearAlgebraError> {
    let nonzero = nonzero_entries(pivot, vector);
    if nonzero.is_empty() {
        return Ok(());
    }
    let width = rows[pivot].len();
    for (column, modified) in dirty.iter_mut().enumerate().take(width).skip(pivot) {
        if apply_column(rows, column, &nonzero)? {
            *modified = true;
        }
    }
    Ok(())
}

fn nonzero_entries(pivot: usize, vector: &[f64]) -> Vec<(usize, f64)> {
    vector
        .iter()
        .enumerate()
        .filter_map(|(offset, &coeff)| (coeff != 0.0).then_some((pivot + offset, coeff)))
        .collect()
}

fn apply_column(
    rows: &mut [Vec<f64>],
    column: usize,
    nonzero: &[(usize, f64)],
) -> Result<bool, LinearAlgebraError> {
    let scale = column_scale(rows, column, nonzero);
    if scale == 0.0 {
        return Ok(false);
    }
    let dot = scaled_dot(rows, column, scale, nonzero);
    if dot == 0.0 {
        return Ok(false);
    }
    for &(row, coeff) in nonzero {
        reflect_entry(&mut rows[row][column], dot, coeff, scale)?;
    }
    Ok(true)
}

fn scaled_dot(rows: &[Vec<f64>], column: usize, scale: f64, nonzero: &[(usize, f64)]) -> f64 {
    nonzero
        .iter()
        .map(|&(row, coeff)| (rows[row][column] / scale) * coeff)
        .sum()
}

fn column_scale(rows: &[Vec<f64>], column: usize, nonzero: &[(usize, f64)]) -> f64 {
    nonzero.iter().fold(0.0_f64, |largest, &(row, _)| {
        largest.max(rows[row][column].abs())
    })
}

fn reflect_entry(
    entry: &mut f64,
    dot: f64,
    coeff: f64,
    scale: f64,
) -> Result<(), LinearAlgebraError> {
    // Two subtractions avoid overflowing 2*projection when the result is finite.
    let projection = finite((dot * coeff) * scale, "Householder projection")?;
    *entry = finite((*entry - projection) - projection, "Householder update")?;
    Ok(())
}

pub(super) fn apply(values: &mut [f64], vector: &[f64]) -> Result<(), LinearAlgebraError> {
    let scale = values
        .iter()
        .fold(0.0_f64, |largest, value| largest.max(value.abs()));
    if scale == 0.0 {
        return Ok(());
    }
    let dot: f64 = values
        .iter()
        .zip(vector)
        .map(|(value, coefficient)| (value / scale) * coefficient)
        .sum();
    for (value, &coefficient) in values.iter_mut().zip(vector) {
        reflect_entry(value, dot, coefficient, scale)?;
    }
    Ok(())
}
