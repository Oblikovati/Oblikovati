// SPDX-License-Identifier: GPL-2.0-only
//! Reduced Lagrangian Hessian assembly and deterministic Jacobi eigen-certification (#4171).

use super::{SolveError, checked};
use crate::residual::{ResidualBlock, evaluate_residuals};

const JACOBI_MAX_SWEEPS: usize = 64;
const JACOBI_ZERO_TOL: f64 = 1e-14; // tol:numeric — off-diagonal convergence floor for Jacobi sweeps.

/// Assemble the symmetric `d x d` reduced Hessian `H_Z = Z^T (H_f + sum_k lambda_k H_ck) Z`.
/// Uses central differences of exact AD constraint Jacobians along each orthonormal `Z` column.
pub(super) fn reduced_lagrangian_hessian(
    x: &[f64],
    blocks: &[ResidualBlock<'_>],
    preferences: &[(usize, f64)],
    multipliers: &[f64],
    basis: &[Vec<f64>],
    step: f64,
) -> Result<Vec<Vec<f64>>, SolveError> {
    let mut hessian = objective_reduced_hessian(preferences, basis);
    if multipliers.is_empty() || basis.is_empty() {
        return Ok(hessian);
    }
    let dir_grads = directional_constraint_hessian(x, blocks, multipliers, basis, step)?;
    add_constraint_curvature(&mut hessian, basis, &dir_grads)?;
    Ok(hessian)
}

fn add_constraint_curvature(
    hessian: &mut [Vec<f64>],
    basis: &[Vec<f64>],
    dir_grads: &[Vec<f64>],
) -> Result<(), SolveError> {
    let d = basis.len();
    for i in 0..d {
        for j in i..d {
            let c_ij = 0.5 * (dot(&basis[i], &dir_grads[j]) + dot(&basis[j], &dir_grads[i]));
            let val = checked(hessian[i][j] + c_ij, "reduced Hessian")?;
            hessian[i][j] = val;
            hessian[j][i] = val;
        }
    }
    Ok(())
}

fn objective_reduced_hessian(preferences: &[(usize, f64)], basis: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let d = basis.len();
    let mut out = vec![vec![0.0; d]; d];
    for i in 0..d {
        for j in i..d {
            let sum = preference_inner_product(preferences, &basis[i], &basis[j]);
            out[i][j] = sum;
            out[j][i] = sum;
        }
    }
    out
}

fn preference_inner_product(preferences: &[(usize, f64)], a: &[f64], b: &[f64]) -> f64 {
    preferences.iter().map(|&(idx, _)| a[idx] * b[idx]).sum()
}

fn directional_constraint_hessian(
    x: &[f64],
    blocks: &[ResidualBlock<'_>],
    multipliers: &[f64],
    basis: &[Vec<f64>],
    step: f64,
) -> Result<Vec<Vec<f64>>, SolveError> {
    basis
        .iter()
        .map(|z| directional_hessian_column(x, blocks, multipliers, z, step))
        .collect()
}

fn directional_hessian_column(
    x: &[f64],
    blocks: &[ResidualBlock<'_>],
    multipliers: &[f64],
    direction: &[f64],
    step: f64,
) -> Result<Vec<f64>, SolveError> {
    let plus = shift_probe(x, direction, step, "Hessian probe +")?;
    let minus = shift_probe(x, direction, -step, "Hessian probe -")?;
    let j_plus = evaluate_residuals(&plus, blocks)?;
    let j_minus = evaluate_residuals(&minus, blocks)?;
    accumulate_weighted_diff(
        j_plus.jacobian(),
        j_minus.jacobian(),
        multipliers,
        0.5 / step,
    )
}

fn shift_probe(
    x: &[f64],
    dir: &[f64],
    signed_step: f64,
    label: &str,
) -> Result<Vec<f64>, SolveError> {
    x.iter()
        .zip(dir)
        .map(|(&xk, &zk)| checked(xk + signed_step * zk, label))
        .collect()
}

fn accumulate_weighted_diff(
    j_plus: &[Vec<f64>],
    j_minus: &[Vec<f64>],
    multipliers: &[f64],
    inv_2h: f64,
) -> Result<Vec<f64>, SolveError> {
    let n = j_plus.first().map_or(0, Vec::len);
    let mut grad = vec![0.0; n];
    for (row_idx, &lam) in multipliers.iter().enumerate() {
        if lam != 0.0 {
            add_scaled_row_diff(&mut grad, &j_plus[row_idx], &j_minus[row_idx], lam * inv_2h)?;
        }
    }
    Ok(grad)
}

fn add_scaled_row_diff(
    grad: &mut [f64],
    rp: &[f64],
    rm: &[f64],
    scale: f64,
) -> Result<(), SolveError> {
    for ((g, &p), &m) in grad.iter_mut().zip(rp).zip(rm) {
        *g = checked(*g + scale * (p - m), "Hessian diff")?;
    }
    Ok(())
}

/// Deterministic cyclic Jacobi eigendecomposition returning `(min_eigenvalue, unit_eigenvector)`.
pub(super) fn min_eigenpair_jacobi(matrix: &[Vec<f64>]) -> Result<(f64, Vec<f64>), SolveError> {
    let d = matrix.len();
    if d == 0 {
        return Err(SolveError::Options("empty reduced Hessian".into()));
    }
    if d == 1 {
        return Ok((checked(matrix[0][0], "scalar Hessian")?, vec![1.0]));
    }
    let mut a = matrix.to_vec();
    let mut v = identity(d);
    for _ in 0..JACOBI_MAX_SWEEPS {
        if run_jacobi_sweep(&mut a, &mut v)? <= JACOBI_ZERO_TOL {
            break;
        }
    }
    select_min_eigenpair(&a, &v)
}

fn identity(d: usize) -> Vec<Vec<f64>> {
    (0..d)
        .map(|i| {
            let mut row = vec![0.0; d];
            row[i] = 1.0;
            row
        })
        .collect()
}

fn run_jacobi_sweep(a: &mut [Vec<f64>], v: &mut [Vec<f64>]) -> Result<f64, SolveError> {
    let d = a.len();
    let mut max_off = 0.0_f64;
    for p in 0..d {
        max_off = max_off.max(sweep_jacobi_row(a, v, p)?);
    }
    Ok(max_off)
}

fn sweep_jacobi_row(a: &mut [Vec<f64>], v: &mut [Vec<f64>], p: usize) -> Result<f64, SolveError> {
    let mut max_off = 0.0_f64;
    for q in (p + 1)..a.len() {
        let abs_apq = a[p][q].abs();
        max_off = max_off.max(abs_apq);
        if abs_apq > JACOBI_ZERO_TOL {
            apply_jacobi_rotation(a, v, p, q)?;
        }
    }
    Ok(max_off)
}

fn apply_jacobi_rotation(
    a: &mut [Vec<f64>],
    v: &mut [Vec<f64>],
    p: usize,
    q: usize,
) -> Result<(), SolveError> {
    let tau = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
    let root = (1.0 + tau * tau).sqrt();
    let t = if tau >= 0.0 {
        1.0 / (tau + root)
    } else {
        -1.0 / (-tau + root)
    };
    let c = 1.0 / (1.0 + t * t).sqrt();
    let s = t * c;
    rotate_diagonal(a, p, q, c, s)?;
    rotate_off_diagonal_and_vecs(a, v, p, q, c, s)
}

fn rotate_diagonal(
    a: &mut [Vec<f64>],
    p: usize,
    q: usize,
    c: f64,
    s: f64,
) -> Result<(), SolveError> {
    let (app, aqq, apq) = (a[p][p], a[q][q], a[p][q]);
    a[p][p] = checked(c * c * app - 2.0 * s * c * apq + s * s * aqq, "Jacobi app")?;
    a[q][q] = checked(s * s * app + 2.0 * s * c * apq + c * c * aqq, "Jacobi aqq")?;
    a[p][q] = 0.0;
    a[q][p] = 0.0;
    Ok(())
}

fn rotate_off_diagonal_and_vecs(
    a: &mut [Vec<f64>],
    v: &mut [Vec<f64>],
    p: usize,
    q: usize,
    c: f64,
    s: f64,
) -> Result<(), SolveError> {
    for (k, v_row) in v.iter_mut().enumerate().take(a.len()) {
        if k != p && k != q {
            rotate_symmetric_pair(a, k, p, q, c, s)?;
        }
        rotate_vector_row(v_row, p, q, c, s)?;
    }
    Ok(())
}

fn rotate_symmetric_pair(
    a: &mut [Vec<f64>],
    k: usize,
    p: usize,
    q: usize,
    c: f64,
    s: f64,
) -> Result<(), SolveError> {
    let (akp, akq) = (a[k][p], a[k][q]);
    a[k][p] = checked(c * akp - s * akq, "Jacobi off")?;
    a[p][k] = a[k][p];
    a[k][q] = checked(s * akp + c * akq, "Jacobi off")?;
    a[q][k] = a[k][q];
    Ok(())
}

fn rotate_vector_row(
    row: &mut [f64],
    p: usize,
    q: usize,
    c: f64,
    s: f64,
) -> Result<(), SolveError> {
    let (vkp, vkq) = (row[p], row[q]);
    row[p] = checked(c * vkp - s * vkq, "Jacobi vec")?;
    row[q] = checked(s * vkp + c * vkq, "Jacobi vec")?;
    Ok(())
}

fn select_min_eigenpair(a: &[Vec<f64>], v: &[Vec<f64>]) -> Result<(f64, Vec<f64>), SolveError> {
    let d = a.len();
    let best = (0..d)
        .min_by(|&i, &j| a[i][i].total_cmp(&a[j][j]))
        .unwrap_or(0);
    let vec: Vec<f64> = (0..d).map(|row| v[row][best]).collect();
    Ok((checked(a[best][best], "min eigenvalue")?, vec))
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}
