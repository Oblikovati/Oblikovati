// SPDX-License-Identifier: GPL-2.0-only
//! Core B-spline basis evaluation, knot operations, curve interpolation, and linear solver
//! supporting Milestone M49 P1 primary Class-A surface generation (#4251).

use super::PrimarySurfaceError;

const KNOT_TOL: f64 = 1e-10;
/// Each permitted degree has its arrays on the stack.
pub(crate) const MAX_STACK_DEGREE: usize = crate::surfacing::MAX_DEGREE;

/// Find the knot span index `i` such that `knots[i] <= t < knots[i + 1]`
/// (clamping `t == knots[n]` to `n - 1`).
pub(crate) fn find_span(n: usize, degree: usize, t: f64, knots: &[f64]) -> usize {
    let u = t.clamp(knots[degree], knots[n]);
    if u >= knots[n] - KNOT_TOL {
        return n - 1;
    }
    let (mut low, mut high) = (degree, n);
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
        let (mut left, mut right) = ([0.0; MAX_STACK_DEGREE + 1], [0.0; MAX_STACK_DEGREE + 1]);
        basis_functions_core(span, t, degree, knots, out, (&mut left, &mut right));
    } else {
        let (mut left, mut right) = (vec![0.0; degree + 1], vec![0.0; degree + 1]);
        basis_functions_core(span, t, degree, knots, out, (&mut left, &mut right));
    }
}

fn basis_functions_core(
    span: usize,
    t: f64,
    degree: usize,
    knots: &[f64],
    n: &mut [f64],
    (left, right): (&mut [f64], &mut [f64]),
) {
    n[0] = 1.0;
    for j in 1..=degree {
        (left[j], right[j]) = (t - knots[span + 1 - j], knots[span + j] - t);
        let mut saved = 0.0;
        for r in 0..j {
            let temp = safe_div(n[r], right[r + 1] + left[j - r]);
            (n[r], saved) = (saved + right[r + 1] * temp, left[j - r] * temp);
        }
        n[j] = saved;
    }
}

fn safe_div(num: f64, denom: f64) -> f64 {
    if denom.abs() > crate::tolerances::MACHINE_GUARD_TOL {
        num / denom
    } else {
        0.0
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
    if degree <= MAX_STACK_DEGREE {
        basis_deriv_stack((span, t, degree), knots, vals, derivs);
    } else {
        basis_deriv_heap((span, t, degree), knots, vals, derivs);
    }
}

fn basis_deriv_stack(
    (span, t, degree): (usize, f64, usize),
    knots: &[f64],
    vals: &mut [f64],
    derivs: &mut [f64],
) {
    let s = degree + 1;
    let mut ndu = [0.0; (MAX_STACK_DEGREE + 1) * (MAX_STACK_DEGREE + 1)];
    let (mut l, mut r) = ([0.0; MAX_STACK_DEGREE + 1], [0.0; MAX_STACK_DEGREE + 1]);
    fill_ndu_flat(
        (span, t, degree),
        knots,
        &mut ndu[..s * s],
        (&mut l, &mut r),
    );
    extract_vals_and_derivs(&ndu[..s * s], degree, vals, derivs);
}

fn basis_deriv_heap(
    (span, t, degree): (usize, f64, usize),
    knots: &[f64],
    vals: &mut [f64],
    derivs: &mut [f64],
) {
    let s = degree + 1;
    let (mut ndu, mut l, mut r) = (vec![0.0; s * s], vec![0.0; s], vec![0.0; s]);
    fill_ndu_flat((span, t, degree), knots, &mut ndu, (&mut l, &mut r));
    extract_vals_and_derivs(&ndu, degree, vals, derivs);
}

fn fill_ndu_flat(
    (span, t, p): (usize, f64, usize),
    knots: &[f64],
    ndu: &mut [f64],
    (left, right): (&mut [f64], &mut [f64]),
) {
    let s = p + 1;
    ndu[0] = 1.0;
    for j in 1..=p {
        (left[j], right[j]) = (t - knots[span + 1 - j], knots[span + j] - t);
        let mut saved = 0.0;
        for r in 0..j {
            ndu[j * s + r] = right[r + 1] + left[j - r];
            let temp = safe_div(ndu[r * s + j - 1], ndu[j * s + r]);
            (ndu[r * s + j], saved) = (saved + right[r + 1] * temp, left[j - r] * temp);
        }
        ndu[j * s + j] = saved;
    }
}

fn extract_vals_and_derivs(ndu: &[f64], p: usize, vals: &mut [f64], derivs: &mut [f64]) {
    let s = p + 1;
    for j in 0..=p {
        vals[j] = ndu[j * s + p];
    }
    if p == 0 {
        derivs[0] = 0.0;
        return;
    }
    for r in 0..=p {
        let mut d = 0.0;
        if r >= 1 {
            d += safe_div(ndu[(r - 1) * s + (p - 1)], ndu[p * s + (r - 1)]);
        }
        if r < p {
            d -= safe_div(ndu[r * s + (p - 1)], ndu[p * s + r]);
        }
        derivs[r] = (p as f64) * d;
    }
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

pub(crate) use crate::surfacing::curves_math::greville_abscissae;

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
    validate_knot_counts(knots.len(), degree, pole_count, label)?;
    validate_knot_order(knots, label)?;
    if knots[pole_count] <= knots[degree] + KNOT_TOL {
        let (a, b) = (knots[degree], knots[pole_count]);
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "{label}: parameter domain [{a}, {b}] is degenerate"
        )));
    }
    Ok(())
}

fn validate_knot_order(knots: &[f64], label: &str) -> Result<(), PrimarySurfaceError> {
    if knots.iter().any(|k| !k.is_finite()) {
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "{label}: knots must be finite"
        )));
    }
    for w in knots.windows(2) {
        if w[1] < w[0] - KNOT_TOL {
            let (a, b) = (w[0], w[1]);
            return Err(PrimarySurfaceError::InvalidInput(format!(
                "{label}: knots must be non-decreasing ({a} followed by {b})"
            )));
        }
    }
    Ok(())
}

fn validate_knot_counts(
    knot_len: usize,
    degree: usize,
    poles: usize,
    label: &str,
) -> Result<(), PrimarySurfaceError> {
    let min_p = degree + 1;
    let exp = poles + min_p;
    let msg = if degree == 0 {
        format!("{label}: degree must be >= 1, got 0")
    } else if poles < min_p {
        format!("{label}: pole count {poles} must be >= degree + 1 ({min_p})")
    } else if knot_len != exp {
        format!("{label}: expected {exp} knots, got {knot_len}")
    } else {
        return Ok(());
    };
    Err(PrimarySurfaceError::InvalidInput(msg))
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
    let new_pw = (0..=n)
        .map(|i| inserted_pole_4d(i, (k, degree), knots, pw, u))
        .collect();
    (new_knots, new_pw)
}

fn inserted_pole_4d(
    i: usize,
    (k, degree): (usize, usize),
    knots: &[f64],
    pw: &[[f64; 4]],
    u: f64,
) -> [f64; 4] {
    if i <= k - degree {
        return pw[i];
    }
    if i > k {
        return pw[i - 1];
    }
    let alpha = safe_div(u - knots[i], knots[i + degree] - knots[i]);
    [0, 1, 2, 3].map(|c| (1.0 - alpha) * pw[i - 1][c] + alpha * pw[i][c])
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
    let (unique, mults) = compress_knots(knots);
    let cur_pw = decompose_to_bezier_4d(degree, knots, pw, (&unique, &mults));
    let elev_pw = elevate_bezier_segments_4d(&cur_pw, unique.len() - 1, degree, t);
    let new_deg = degree + t;
    let elev_knots = build_elevated_knots(&unique, new_deg);
    (new_deg, elev_knots, elev_pw)
}

fn decompose_to_bezier_4d(
    degree: usize,
    knots: &[f64],
    pw: &[[f64; 4]],
    (unique, mults): (&[f64], &[usize]),
) -> Vec<[f64; 4]> {
    let (mut cur_knots, mut cur_pw) = (knots.to_vec(), pw.to_vec());
    for (&uk, &m) in unique.iter().zip(mults).skip(1).take(unique.len() - 2) {
        for _ in m..degree {
            (cur_knots, cur_pw) = insert_knot_4d(degree, &cur_knots, &cur_pw, uk);
        }
    }
    cur_pw
}

fn elevate_bezier_segments_4d(
    cur_pw: &[[f64; 4]],
    num_segs: usize,
    degree: usize,
    t: usize,
) -> Vec<[f64; 4]> {
    let mut elev_pw = Vec::new();
    for seg in 0..num_segs {
        let start = seg * degree;
        let elevated = elevate_bezier_4d(&cur_pw[start..=start + degree], degree, t);
        elev_pw.extend_from_slice(if seg == 0 { &elevated } else { &elevated[1..] });
    }
    elev_pw
}

fn build_elevated_knots(unique: &[f64], new_deg: usize) -> Vec<f64> {
    let mut out = Vec::new();
    for (idx, &uk) in unique.iter().enumerate() {
        let mult = if idx == 0 || idx == unique.len() - 1 {
            new_deg + 1
        } else {
            new_deg
        };
        out.extend(std::iter::repeat_n(uk, mult));
    }
    out
}

fn elevate_bezier_4d(bez: &[[f64; 4]], p: usize, t: usize) -> Vec<[f64; 4]> {
    let mut cur = bez.to_vec();
    for deg in p..(p + t) {
        let mut next = Vec::with_capacity(deg + 2);
        next.push(cur[0]);
        for i in 1..=deg {
            let a = (i as f64) / ((deg + 1) as f64);
            next.push([0, 1, 2, 3].map(|c| a * cur[i - 1][c] + (1.0 - a) * cur[i][c]));
        }
        next.push(cur[deg]);
        cur = next;
    }
    cur
}

/// Compress a non-decreasing knot vector into `(unique_knots, multiplicities)`.
pub(crate) fn compress_knots(knots: &[f64]) -> (Vec<f64>, Vec<usize>) {
    let (mut unique, mut mults): (Vec<f64>, Vec<usize>) = (Vec::new(), Vec::new());
    for &k in knots {
        if unique
            .last()
            .is_some_and(|&last| (k - last).abs() <= KNOT_TOL)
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
    for col in 0..a.len() {
        eliminate_column(&mut a, &mut rhs, col)?;
    }
    Ok(back_substitute(&a, &rhs))
}

fn eliminate_column<const D: usize>(
    a: &mut [Vec<f64>],
    rhs: &mut [[f64; D]],
    col: usize,
) -> Result<(), PrimarySurfaceError> {
    let (pivot_row, max_val) = a[col..]
        .iter()
        .enumerate()
        .map(|(i, r)| (col + i, r[col].abs()))
        .max_by(|x, y| x.1.total_cmp(&y.1))
        .unwrap_or((col, 0.0));
    if max_val < crate::tolerances::ULTRA_FINE_TOL {
        let msg = "singular B-spline interpolation matrix".into();
        return Err(PrimarySurfaceError::DegenerateGeometry(msg));
    }
    a.swap(col, pivot_row);
    rhs.swap(col, pivot_row);
    eliminate_below(a, rhs, col);
    Ok(())
}

fn eliminate_below<const D: usize>(a: &mut [Vec<f64>], rhs: &mut [[f64; D]], col: usize) {
    let n = a.len();
    let (pivot, pivot_row, pivot_rhs) = (a[col][col], a[col].clone(), rhs[col]);
    for r in (col + 1)..n {
        let factor = a[r][col] / pivot;
        if factor.abs() < crate::tolerances::SQUARED_LENGTH_TOL {
            continue;
        }
        for (dst, &src) in a[r][col..n].iter_mut().zip(&pivot_row[col..n]) {
            *dst -= factor * src;
        }
        for (dst, &src) in rhs[r].iter_mut().zip(&pivot_rhs) {
            *dst -= factor * src;
        }
    }
}

fn back_substitute<const D: usize>(a: &[Vec<f64>], rhs: &[[f64; D]]) -> Vec<[f64; D]> {
    let n = a.len();
    let mut x = vec![[0.0; D]; n];
    for r in (0..n).rev() {
        let mut sum = rhs[r];
        for c in (r + 1)..n {
            for d in 0..D {
                sum[d] -= a[r][c] * x[c][d];
            }
        }
        for d in 0..D {
            x[r][d] = sum[d] / a[r][r];
        }
    }
    x
}

/// Build the `n x n` B-spline collocation matrix `M[k][i] = N_{i,p}(params[k])`.
pub(crate) fn collocation_matrix(params: &[f64], degree: usize, knots: &[f64]) -> Vec<Vec<f64>> {
    let n = params.len();
    let mut mat = vec![vec![0.0; n]; n];
    for (k, &t) in params.iter().enumerate() {
        let span = find_span(n, degree, t, knots);
        for (j, &val) in basis_functions(span, t, degree, knots).iter().enumerate() {
            mat[k][span - degree + j] = val;
        }
    }
    mat
}
