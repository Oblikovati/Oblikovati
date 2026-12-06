// SPDX-License-Identifier: GPL-2.0-only
//! Core B-spline basis evaluation, knot operations, curve interpolation, and linear solver
//! supporting Milestone M49 P1 primary Class-A surface generation (#4251).

use super::PrimarySurfaceError;

const KNOT_TOL: f64 = 1e-10;
pub(crate) const MAX_STACK_DEGREE: usize = 7;

/// Find the knot span index `i` such that `knots[i] <= t < knots[i + 1]`
/// (clamping `t == knots[n]` to `n - 1`).
pub(crate) fn find_span(n: usize, degree: usize, t: f64, knots: &[f64]) -> usize {
    let t_min = knots[degree];
    let t_max = knots[n];
    let u = t.clamp(t_min, t_max);
    if u >= t_max - KNOT_TOL {
        return n - 1;
    }
    let mut low = degree;
    let mut high = n;
    let mut mid = (low + high) / 2;
    while u < knots[mid] || u >= knots[mid + 1] {
        if u < knots[mid] {
            high = mid;
        } else {
            low = mid;
        }
        mid = (low + high) / 2;
    }
    mid
}

/// Evaluate the `degree + 1` non-vanishing B-spline basis functions into `out[..=degree]`
/// with zero heap allocations for `degree <= MAX_STACK_DEGREE` (Piegl & Tiller Algorithm A2.2).
pub(crate) fn basis_functions_into(
    span: usize,
    t: f64,
    degree: usize,
    knots: &[f64],
    out: &mut [f64],
) {
    if degree <= MAX_STACK_DEGREE {
        let mut left = [0.0; MAX_STACK_DEGREE + 1];
        let mut right = [0.0; MAX_STACK_DEGREE + 1];
        basis_functions_core(span, t, degree, knots, out, &mut left, &mut right);
    } else {
        let mut left = vec![0.0; degree + 1];
        let mut right = vec![0.0; degree + 1];
        basis_functions_core(span, t, degree, knots, out, &mut left, &mut right);
    }
}

fn basis_functions_core(
    span: usize,
    t: f64,
    degree: usize,
    knots: &[f64],
    n: &mut [f64],
    left: &mut [f64],
    right: &mut [f64],
) {
    n[0] = 1.0;
    for j in 1..=degree {
        left[j] = t - knots[span + 1 - j];
        right[j] = knots[span + j] - t;
        let mut saved = 0.0;
        for r in 0..j {
            let denom = right[r + 1] + left[j - r];
            let temp = if denom.abs() > crate::tolerances::MACHINE_GUARD_TOL {
                n[r] / denom
            } else {
                0.0
            };
            n[r] = saved + right[r + 1] * temp;
            saved = left[j - r] * temp;
        }
        n[j] = saved;
    }
}

/// Evaluate the `degree + 1` non-vanishing B-spline basis functions `N_{span-p..=span, p}(t)`
/// using Cox-de Boor (Piegl & Tiller Algorithm A2.2).
pub(crate) fn basis_functions(span: usize, t: f64, degree: usize, knots: &[f64]) -> Vec<f64> {
    let mut n = vec![0.0; degree + 1];
    basis_functions_into(span, t, degree, knots, &mut n);
    n
}

/// Evaluate non-vanishing B-spline basis functions and their first derivatives into
/// `vals[..=degree]` and `derivs[..=degree]` with zero heap allocations for `degree <= MAX_STACK_DEGREE`.
pub(crate) fn basis_functions_and_deriv_into(
    span: usize,
    t: f64,
    degree: usize,
    knots: &[f64],
    vals: &mut [f64],
    derivs: &mut [f64],
) {
    let p = degree;
    if p <= MAX_STACK_DEGREE {
        let mut ndu = [[0.0; MAX_STACK_DEGREE + 1]; MAX_STACK_DEGREE + 1];
        let mut left = [0.0; MAX_STACK_DEGREE + 1];
        let mut right = [0.0; MAX_STACK_DEGREE + 1];
        ndu[0][0] = 1.0;
        for j in 1..=p {
            left[j] = t - knots[span + 1 - j];
            right[j] = knots[span + j] - t;
            let mut saved = 0.0;
            for r in 0..j {
                ndu[j][r] = right[r + 1] + left[j - r];
                let temp = if ndu[j][r].abs() > crate::tolerances::MACHINE_GUARD_TOL {
                    ndu[r][j - 1] / ndu[j][r]
                } else {
                    0.0
                };
                ndu[r][j] = saved + right[r + 1] * temp;
                saved = left[j - r] * temp;
            }
            ndu[j][j] = saved;
        }
        for j in 0..=p {
            vals[j] = ndu[j][p];
        }
        if p == 0 {
            derivs[0] = 0.0;
            return;
        }
        for r in 0..=p {
            let mut d = 0.0;
            if r >= 1 {
                let denom = ndu[p][r - 1];
                if denom.abs() > crate::tolerances::MACHINE_GUARD_TOL {
                    d += ndu[r - 1][p - 1] / denom;
                }
            }
            if r < p {
                let denom = ndu[p][r];
                if denom.abs() > crate::tolerances::MACHINE_GUARD_TOL {
                    d -= ndu[r][p - 1] / denom;
                }
            }
            derivs[r] = (p as f64) * d;
        }
        return;
    }
    let (v, d) = basis_functions_and_deriv_heap(span, t, p, knots);
    vals[..=p].copy_from_slice(&v);
    derivs[..=p].copy_from_slice(&d);
}

/// Evaluate non-vanishing B-spline basis functions and their first derivatives `(N, dN/dt)`
/// at parameter `t` (Piegl & Tiller Algorithm A2.3 for `order = 1`).
pub(crate) fn basis_functions_and_deriv(
    span: usize,
    t: f64,
    degree: usize,
    knots: &[f64],
) -> (Vec<f64>, Vec<f64>) {
    let mut vals = vec![0.0; degree + 1];
    let mut derivs = vec![0.0; degree + 1];
    basis_functions_and_deriv_into(span, t, degree, knots, &mut vals, &mut derivs);
    (vals, derivs)
}

fn basis_functions_and_deriv_heap(
    span: usize,
    t: f64,
    p: usize,
    knots: &[f64],
) -> (Vec<f64>, Vec<f64>) {
    let mut ndu = vec![vec![0.0; p + 1]; p + 1];
    let mut left = vec![0.0; p + 1];
    let mut right = vec![0.0; p + 1];
    ndu[0][0] = 1.0;
    for j in 1..=p {
        left[j] = t - knots[span + 1 - j];
        right[j] = knots[span + j] - t;
        let mut saved = 0.0;
        for r in 0..j {
            ndu[j][r] = right[r + 1] + left[j - r];
            let temp = if ndu[j][r].abs() > crate::tolerances::MACHINE_GUARD_TOL {
                ndu[r][j - 1] / ndu[j][r]
            } else {
                0.0
            };
            ndu[r][j] = saved + right[r + 1] * temp;
            saved = left[j - r] * temp;
        }
        ndu[j][j] = saved;
    }
    let vals: Vec<f64> = (0..=p).map(|j| ndu[j][p]).collect();
    let mut derivs = vec![0.0; p + 1];
    if p == 0 {
        return (vals, derivs);
    }
    for r in 0..=p {
        let mut d = 0.0;
        if r >= 1 {
            let denom = ndu[p][r - 1];
            if denom.abs() > crate::tolerances::MACHINE_GUARD_TOL {
                d += ndu[r - 1][p - 1] / denom;
            }
        }
        if r < p {
            let denom = ndu[p][r];
            if denom.abs() > crate::tolerances::MACHINE_GUARD_TOL {
                d -= ndu[r][p - 1] / denom;
            }
        }
        derivs[r] = (p as f64) * d;
    }
    (vals, derivs)
}

/// Compute Greville abscissae `xi_i = (1/p) * sum_{r=1..=p} knots[i + r]` for `i = 0..n`.
pub(crate) fn greville_abscissae(n: usize, degree: usize, knots: &[f64]) -> Vec<f64> {
    (0..n)
        .map(|i| {
            let sum: f64 = knots[i + 1..=i + degree].iter().sum();
            sum / (degree as f64)
        })
        .collect()
}

/// Build an open clamped knot vector by averaging parameters (Piegl & Tiller eq. 9.8).
pub(crate) fn averaged_clamped_knots(params: &[f64], degree: usize) -> Vec<f64> {
    let n = params.len();
    let mut knots = vec![0.0; degree + 1];
    for j in 1..=(n.saturating_sub(degree + 1)) {
        let avg: f64 = params[j..j + degree].iter().sum::<f64>() / (degree as f64);
        knots.push(avg);
    }
    knots.extend(std::iter::repeat_n(1.0, degree + 1));
    knots
}

/// Validate an open clamped knot vector for `pole_count` poles and `degree`.
pub(crate) fn validate_clamped_knots(
    knots: &[f64],
    degree: usize,
    pole_count: usize,
    label: &str,
) -> Result<(), PrimarySurfaceError> {
    if degree == 0 {
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "{label}: degree must be >= 1, got 0"
        )));
    }
    if pole_count < degree + 1 {
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "{label}: pole count {pole_count} must be >= degree + 1 ({})",
            degree + 1
        )));
    }
    let expected = pole_count + degree + 1;
    if knots.len() != expected {
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "{label}: expected {expected} knots, got {}",
            knots.len()
        )));
    }
    if knots.iter().any(|k| !k.is_finite()) {
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "{label}: knots must be finite"
        )));
    }
    for w in knots.windows(2) {
        if w[1] < w[0] - KNOT_TOL {
            return Err(PrimarySurfaceError::InvalidInput(format!(
                "{label}: knots must be non-decreasing ({} followed by {})",
                w[0], w[1]
            )));
        }
    }
    if knots[pole_count] <= knots[degree] + KNOT_TOL {
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "{label}: parameter domain [{}, {}] is degenerate",
            knots[degree], knots[pole_count]
        )));
    }
    Ok(())
}

/// Insert knot `u` once into a homogeneous 4D B-spline curve `(degree, knots, pw)` (Boehm's algorithm).
pub(crate) fn insert_knot_4d(
    degree: usize,
    knots: &[f64],
    pw: &[[f64; 4]],
    u: f64,
) -> (Vec<f64>, Vec<[f64; 4]>) {
    let n = pw.len();
    let k = find_span(n, degree, u, knots);
    let mut new_knots = Vec::with_capacity(knots.len() + 1);
    new_knots.extend_from_slice(&knots[..=k]);
    new_knots.push(u);
    new_knots.extend_from_slice(&knots[k + 1..]);

    let mut new_pw = Vec::with_capacity(n + 1);
    for i in 0..=n {
        if i <= k - degree {
            new_pw.push(pw[i]);
        } else if i > k {
            new_pw.push(pw[i - 1]);
        } else {
            let denom = knots[i + degree] - knots[i];
            let alpha = if denom.abs() > crate::tolerances::MACHINE_GUARD_TOL {
                (u - knots[i]) / denom
            } else {
                0.0
            };
            let mut pt = [0.0; 4];
            for c in 0..4 {
                pt[c] = (1.0 - alpha) * pw[i - 1][c] + alpha * pw[i][c];
            }
            new_pw.push(pt);
        }
    }
    (new_knots, new_pw)
}

/// Degree-elevate a clamped homogeneous 4D B-spline curve by `t` degrees (exact Bezier decomposition).
pub(crate) fn elevate_degree_4d(
    degree: usize,
    knots: &[f64],
    pw: &[[f64; 4]],
    t: usize,
) -> (usize, Vec<f64>, Vec<[f64; 4]>) {
    if t == 0 {
        return (degree, knots.to_vec(), pw.to_vec());
    }
    // Step 1: Collect unique knots and their multiplicities.
    let (unique, mults) = compress_knots(knots);
    // Step 2: Insert interior knots up to multiplicity `degree` to decompose into Bezier segments.
    let mut cur_knots = knots.to_vec();
    let mut cur_pw = pw.to_vec();
    for (&uk, &m) in unique.iter().zip(&mults).skip(1).take(unique.len() - 2) {
        for _ in m..degree {
            let (nk, np) = insert_knot_4d(degree, &cur_knots, &cur_pw, uk);
            cur_knots = nk;
            cur_pw = np;
        }
    }
    let num_segs = unique.len() - 1;
    let new_deg = degree + t;
    let mut elev_pw: Vec<[f64; 4]> = Vec::new();
    for seg in 0..num_segs {
        let start = seg * degree;
        let bez = &cur_pw[start..=start + degree];
        let elevated = elevate_bezier_4d(bez, degree, t);
        if seg == 0 {
            elev_pw.extend_from_slice(&elevated);
        } else {
            elev_pw.extend_from_slice(&elevated[1..]);
        }
    }
    // Step 3: Build new knot vector with multiplicities increased by `t` at interior Bezier junctions.
    let mut elev_knots = Vec::new();
    for (idx, &uk) in unique.iter().enumerate() {
        let mult = if idx == 0 || idx == unique.len() - 1 {
            new_deg + 1
        } else {
            new_deg
        };
        elev_knots.extend(std::iter::repeat_n(uk, mult));
    }
    (new_deg, elev_knots, elev_pw)
}

fn elevate_bezier_4d(bez: &[[f64; 4]], p: usize, t: usize) -> Vec<[f64; 4]> {
    let mut cur = bez.to_vec();
    for deg in p..(p + t) {
        let mut next = Vec::with_capacity(deg + 2);
        next.push(cur[0]);
        for i in 1..=deg {
            let alpha = (i as f64) / ((deg + 1) as f64);
            let mut pt = [0.0; 4];
            for c in 0..4 {
                pt[c] = alpha * cur[i - 1][c] + (1.0 - alpha) * cur[i][c];
            }
            next.push(pt);
        }
        next.push(cur[deg]);
        cur = next;
    }
    cur
}

/// Compress a non-decreasing knot vector into `(unique_knots, multiplicities)`.
pub(crate) fn compress_knots(knots: &[f64]) -> (Vec<f64>, Vec<usize>) {
    let mut unique: Vec<f64> = Vec::new();
    let mut mults: Vec<usize> = Vec::new();
    for &k in knots {
        if let Some(&last) = unique.last()
            && (k - last).abs() <= KNOT_TOL
        {
            if let Some(m) = mults.last_mut() {
                *m += 1;
            }
        } else {
            unique.push(k);
            mults.push(1);
        }
    }
    (unique, mults)
}

/// Solve a dense linear system `A x = B` (with `rhs` columns) using Gaussian elimination
/// with partial pivoting. Returns one solution vector per column of `rhs`.
pub(crate) fn solve_linear_system<const D: usize>(
    mut a: Vec<Vec<f64>>,
    mut rhs: Vec<[f64; D]>,
) -> Result<Vec<[f64; D]>, PrimarySurfaceError> {
    let n = a.len();
    for col in 0..n {
        let mut pivot_row = col;
        let mut max_val = a[col][col].abs();
        for (r, row) in a.iter().enumerate().skip(col + 1) {
            if row[col].abs() > max_val {
                max_val = row[col].abs();
                pivot_row = r;
            }
        }
        if max_val < crate::tolerances::ULTRA_FINE_TOL {
            return Err(PrimarySurfaceError::DegenerateGeometry(
                "singular B-spline interpolation matrix".into(),
            ));
        }
        if pivot_row != col {
            a.swap(col, pivot_row);
            rhs.swap(col, pivot_row);
        }
        let pivot = a[col][col];
        let pivot_row_vals = a[col].clone();
        let pivot_rhs = rhs[col];
        for r in (col + 1)..n {
            let factor = a[r][col] / pivot;
            if factor.abs() < crate::tolerances::SQUARED_LENGTH_TOL {
                continue;
            }
            for (dst, &src) in a[r][col..n].iter_mut().zip(&pivot_row_vals[col..n]) {
                *dst -= factor * src;
            }
            for (dst, &src) in rhs[r].iter_mut().zip(&pivot_rhs) {
                *dst -= factor * src;
            }
        }
    }
    let mut x = vec![[0.0; D]; n];
    for r in (0..n).rev() {
        let mut sum = rhs[r];
        for c in (r + 1)..n {
            let a_rc = a[r][c];
            for d in 0..D {
                sum[d] -= a_rc * x[c][d];
            }
        }
        let diag = a[r][r];
        for d in 0..D {
            x[r][d] = sum[d] / diag;
        }
    }
    Ok(x)
}

/// Build the `n x n` B-spline collocation matrix `M[k][i] = N_{i,p}(params[k])`.
pub(crate) fn collocation_matrix(params: &[f64], degree: usize, knots: &[f64]) -> Vec<Vec<f64>> {
    let n = params.len();
    let mut mat = vec![vec![0.0; n]; n];
    for (k, &t) in params.iter().enumerate() {
        let span = find_span(n, degree, t, knots);
        let basis = basis_functions(span, t, degree, knots);
        for (j, &val) in basis.iter().enumerate() {
            mat[k][span - degree + j] = val;
        }
    }
    mat
}
