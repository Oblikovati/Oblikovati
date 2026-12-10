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
    let d = basis.len();
    let mut hessian = objective_reduced_hessian(preferences, basis);
    let authored_rows = multipliers.len();
    if authored_rows == 0 || d == 0 {
        return Ok(hessian);
    }
    let dir_grads = directional_constraint_hessian(x, blocks, multipliers, basis, step)?;
    for i in 0..d {
        for j in i..d {
            let c_ij = 0.5 * (dot(&basis[i], &dir_grads[j]) + dot(&basis[j], &dir_grads[i]));
            let val = checked(hessian[i][j] + c_ij, "reduced Hessian")?;
            hessian[i][j] = val;
            hessian[j][i] = val;
        }
    }
    Ok(hessian)
}

fn objective_reduced_hessian(preferences: &[(usize, f64)], basis: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let d = basis.len();
    let mut out = vec![vec![0.0; d]; d];
    for i in 0..d {
        for j in i..d {
            let mut sum = 0.0;
            for &(idx, _) in preferences {
                sum += basis[i][idx] * basis[j][idx];
            }
            out[i][j] = sum;
            out[j][i] = sum;
        }
    }
    out
}

fn directional_constraint_hessian(
    x: &[f64],
    blocks: &[ResidualBlock<'_>],
    multipliers: &[f64],
    basis: &[Vec<f64>],
    step: f64,
) -> Result<Vec<Vec<f64>>, SolveError> {
    let n = x.len();
    let mut result = Vec::with_capacity(basis.len());
    let mut plus = vec![0.0; n];
    let mut minus = vec![0.0; n];
    for z in basis {
        for k in 0..n {
            plus[k] = checked(x[k] + step * z[k], "Hessian probe +")?;
            minus[k] = checked(x[k] - step * z[k], "Hessian probe -")?;
        }
        let j_plus = evaluate_residuals(&plus, blocks)?;
        let j_minus = evaluate_residuals(&minus, blocks)?;
        let inv_2h = 0.5 / step;
        let mut grad = vec![0.0; n];
        for (row_idx, &lam) in multipliers.iter().enumerate() {
            if lam == 0.0 {
                continue;
            }
            let rp = &j_plus.jacobian()[row_idx];
            let rm = &j_minus.jacobian()[row_idx];
            for k in 0..n {
                grad[k] = checked(grad[k] + lam * (rp[k] - rm[k]) * inv_2h, "Hessian diff")?;
            }
        }
        result.push(grad);
    }
    Ok(result)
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
        let max_off = run_jacobi_sweep(&mut a, &mut v)?;
        if max_off <= JACOBI_ZERO_TOL {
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
        for q in (p + 1)..d {
            let apq = a[p][q];
            max_off = max_off.max(apq.abs());
            if apq.abs() <= JACOBI_ZERO_TOL {
                continue;
            }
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
    let apq = a[p][q];
    let tau = (a[q][q] - a[p][p]) / (2.0 * apq);
    let t = if tau >= 0.0 {
        1.0 / (tau + (1.0 + tau * tau).sqrt())
    } else {
        -1.0 / (-tau + (1.0 + tau * tau).sqrt())
    };
    let c = 1.0 / (1.0 + t * t).sqrt();
    let s = t * c;
    rotate_matrix_entries(a, v, p, q, c, s)
}

fn rotate_matrix_entries(
    a: &mut [Vec<f64>],
    v: &mut [Vec<f64>],
    p: usize,
    q: usize,
    c: f64,
    s: f64,
) -> Result<(), SolveError> {
    let d = a.len();
    let app = a[p][p];
    let aqq = a[q][q];
    let apq = a[p][q];
    a[p][p] = checked(c * c * app - 2.0 * s * c * apq + s * s * aqq, "Jacobi app")?;
    a[q][q] = checked(s * s * app + 2.0 * s * c * apq + c * c * aqq, "Jacobi aqq")?;
    a[p][q] = 0.0;
    a[q][p] = 0.0;
    for k in 0..d {
        if k != p && k != q {
            let akp = a[k][p];
            let akq = a[k][q];
            a[k][p] = checked(c * akp - s * akq, "Jacobi off")?;
            a[p][k] = a[k][p];
            a[k][q] = checked(s * akp + c * akq, "Jacobi off")?;
            a[q][k] = a[k][q];
        }
        let vkp = v[k][p];
        let vkq = v[k][q];
        v[k][p] = checked(c * vkp - s * vkq, "Jacobi vec")?;
        v[k][q] = checked(s * vkp + c * vkq, "Jacobi vec")?;
    }
    Ok(())
}

fn select_min_eigenpair(a: &[Vec<f64>], v: &[Vec<f64>]) -> Result<(f64, Vec<f64>), SolveError> {
    let d = a.len();
    let mut best = 0;
    for i in 1..d {
        if a[i][i] < a[best][best] {
            best = i;
        }
    }
    let vec: Vec<f64> = (0..d).map(|row| v[row][best]).collect();
    Ok((checked(a[best][best], "min eigenvalue")?, vec))
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}
