// SPDX-License-Identifier: GPL-2.0-only
//! Internal B-spline basis, knot-vector, and linear-solver math for 3D NURBS curves (#4250).

use super::align_rebuild::elevate_curve_degree;
use super::curves::NurbsCurve3D;
use crate::tolerances::{CONFUSION_TOL, MIN_NURBS_WEIGHT_TOL, SINGULARITY_TOL};
use crate::vec3;
use serde::Deserialize;

const KNOT_EPS: f64 = 1e-12;
const PIVOT_EPS: f64 = 1e-14;

/// Serde wire representation for `NurbsCurve3D` that defaults omitted/empty `knots` to
/// a canonical clamped uniform knot vector and normalizes empty `weights` to `None` (G33).
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct NurbsCurve3DRaw {
    degree: usize,
    control_points: Vec<[f64; 3]>,
    #[serde(default)]
    weights: Option<Vec<f64>>,
    #[serde(default)]
    knots: Vec<f64>,
    #[serde(default)]
    periodic: bool,
}

impl From<NurbsCurve3DRaw> for NurbsCurve3D {
    fn from(raw: NurbsCurve3DRaw) -> Self {
        let knots =
            if raw.knots.is_empty() && raw.degree >= 1 && raw.control_points.len() > raw.degree {
                clamped_uniform_knots(raw.control_points.len(), raw.degree)
            } else {
                raw.knots
            };
        let weights = raw.weights.filter(|w| !w.is_empty());
        Self {
            degree: raw.degree,
            control_points: raw.control_points,
            weights,
            knots,
            periodic: raw.periodic,
        }
    }
}

/// Five-point Gauss-Legendre nodes and weights on `[-1, 1]`.
pub(crate) const GAUSS5_NODES: [f64; 5] = [
    -0.906_179_845_938_664,
    -0.538_469_310_105_683_1,
    0.0,
    0.538_469_310_105_683_1,
    0.906_179_845_938_664,
];

pub(crate) const GAUSS5_WEIGHTS: [f64; 5] = [
    0.236_926_885_056_189_1,
    0.478_628_670_499_366_5,
    0.568_888_888_888_888_9,
    0.478_628_670_499_366_5,
    0.236_926_885_056_189_1,
];

/// Build an open clamped uniform knot vector on `[0.0, 1.0]` for `num_poles` and `degree`.
pub(crate) fn clamped_uniform_knots(num_poles: usize, degree: usize) -> Vec<f64> {
    let num_spans = num_poles - degree;
    let mut knots = Vec::with_capacity(num_poles + degree + 1);
    knots.extend(std::iter::repeat_n(0.0, degree + 1));
    for i in 1..num_spans {
        knots.push(i as f64 / num_spans as f64);
    }
    knots.extend(std::iter::repeat_n(1.0, degree + 1));
    knots
}

/// Build an averaged clamped knot vector from parameter values (Piegl & Tiller eq. 9.8).
pub(crate) fn averaged_knots(params: &[f64], degree: usize) -> Vec<f64> {
    let n = params.len();
    let mut knots = Vec::with_capacity(n + degree + 1);
    knots.extend(std::iter::repeat_n(0.0, degree + 1));
    for j in 1..(n - degree) {
        let sum: f64 = params[j..(j + degree)].iter().sum();
        knots.push(sum / degree as f64);
    }
    knots.extend(std::iter::repeat_n(1.0, degree + 1));
    knots
}

/// Find knot span index `i` in `[degree, n_last]` such that `knots[i] <= u < knots[i + 1]`.
pub(crate) fn find_span(n_last: usize, degree: usize, u: f64, knots: &[f64]) -> usize {
    if u >= knots[n_last + 1] - KNOT_EPS {
        return n_last;
    }
    if u <= knots[degree] + KNOT_EPS {
        return degree;
    }
    let mut low = degree;
    let mut high = n_last + 1;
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

/// Evaluate non-vanishing B-spline basis functions and derivatives up to `max_order`
/// (Piegl & Tiller Algorithm A2.3 `DersBasisFuns`).
/// Returns `ders[k][j] = N_{span - degree + j, degree}^{(k)}(u)`.
pub(crate) fn basis_funs_ders(
    span: usize,
    u: f64,
    degree: usize,
    max_order: usize,
    knots: &[f64],
) -> Vec<Vec<f64>> {
    let order = max_order.min(degree);
    let ndu = build_ndu_table(span, u, degree, knots);
    let mut ders = vec![vec![0.0; degree + 1]; max_order + 1];
    for j in 0..=degree {
        ders[0][j] = ndu[j][degree];
    }
    let mut a = vec![vec![0.0; degree + 1]; 2];
    for r in 0..=degree {
        compute_basis_deriv_col(&ndu, degree, order, r, &mut a, &mut ders);
    }
    scale_basis_ders(&mut ders, degree, order);
    ders
}

fn build_ndu_table(span: usize, u: f64, degree: usize, knots: &[f64]) -> Vec<Vec<f64>> {
    let p1 = degree + 1;
    let mut ndu = vec![vec![0.0; p1]; p1];
    let (mut left, mut right) = (vec![0.0; p1], vec![0.0; p1]);
    ndu[0][0] = 1.0;
    for j in 1..=degree {
        left[j] = u - knots[span + 1 - j];
        right[j] = knots[span + j] - u;
        let mut saved = 0.0;
        for r in 0..j {
            ndu[j][r] = right[r + 1] + left[j - r];
            let temp = ndu[r][j - 1] / ndu[j][r];
            ndu[r][j] = saved + right[r + 1] * temp;
            saved = left[j - r] * temp;
        }
        ndu[j][j] = saved;
    }
    ndu
}

fn compute_basis_deriv_col(
    ndu: &[Vec<f64>],
    degree: usize,
    order: usize,
    r: usize,
    a: &mut [Vec<f64>],
    ders: &mut [Vec<f64>],
) {
    let (mut s1, mut s2) = (0usize, 1usize);
    a[0][0] = 1.0;
    for (k, row) in ders.iter_mut().enumerate().take(order + 1).skip(1) {
        row[r] = eval_basis_deriv_step(ndu, (degree, r, k), a, (s1, s2));
        std::mem::swap(&mut s1, &mut s2);
    }
}

fn eval_basis_deriv_step(
    ndu: &[Vec<f64>],
    (degree, r, k): (usize, usize, usize),
    a: &mut [Vec<f64>],
    (s1, s2): (usize, usize),
) -> f64 {
    let (rk, pk) = (r as isize - k as isize, (degree - k) as isize);
    let mut d = deriv_step_start(ndu, a, (s1, s2), (r, k, rk, pk));
    let j1 = if rk >= -1 { 1 } else { (-rk) as usize };
    let j2 = (k - 1).min(degree - r);
    for j in j1..=j2 {
        let idx = (rk + j as isize) as usize;
        a[s2][j] = (a[s1][j] - a[s1][j - 1]) / ndu[(pk + 1) as usize][idx];
        d += a[s2][j] * ndu[idx][pk as usize];
    }
    d + deriv_step_end(ndu, a, (s1, s2), (r, k, pk))
}

fn deriv_step_start(
    ndu: &[Vec<f64>],
    a: &mut [Vec<f64>],
    (s1, s2): (usize, usize),
    (r, k, rk, pk): (usize, usize, isize, isize),
) -> f64 {
    if r >= k {
        a[s2][0] = a[s1][0] / ndu[(pk + 1) as usize][rk as usize];
        a[s2][0] * ndu[rk as usize][pk as usize]
    } else {
        0.0
    }
}

fn deriv_step_end(
    ndu: &[Vec<f64>],
    a: &mut [Vec<f64>],
    (s1, s2): (usize, usize),
    (r, k, pk): (usize, usize, isize),
) -> f64 {
    if r <= pk as usize {
        a[s2][k] = -a[s1][k - 1] / ndu[(pk + 1) as usize][r];
        a[s2][k] * ndu[r][pk as usize]
    } else {
        0.0
    }
}

fn scale_basis_ders(ders: &mut [Vec<f64>], degree: usize, order: usize) {
    let mut factor = degree as f64;
    for (k, row) in ders.iter_mut().enumerate().take(order + 1).skip(1) {
        for val in row.iter_mut().take(degree + 1) {
            *val *= factor;
        }
        factor *= (degree - k) as f64;
    }
}

/// Binomial coefficient `C(n, k)` for small `n <= 7`.
pub(crate) fn binomial(n: usize, k: usize) -> f64 {
    if k > n {
        return 0.0;
    }
    let k = k.min(n - k);
    let mut acc = 1.0;
    for i in 0..k {
        acc = acc * (n - i) as f64 / (i + 1) as f64;
    }
    acc
}

/// Solve `A * X = B` for 3D point rows using Gaussian elimination with partial pivoting.
pub(crate) fn solve_linear_system_3d(
    mut a: Vec<Vec<f64>>,
    mut b: Vec<[f64; 3]>,
) -> Result<Vec<[f64; 3]>, String> {
    let n = a.len();
    if n == 0 || b.len() != n {
        return Err(format!(
            "linear system dimension mismatch: matrix {n}, rhs {}",
            b.len()
        ));
    }
    for col in 0..n {
        eliminate_column(&mut a, &mut b, col)?;
    }
    Ok(back_substitute_3d(&a, &b))
}

fn eliminate_column(a: &mut [Vec<f64>], b: &mut [[f64; 3]], col: usize) -> Result<(), String> {
    let pivot_row = find_pivot_row(a, col);
    let pivot_val = a[pivot_row][col];
    if !pivot_val.is_finite() || pivot_val.abs() <= PIVOT_EPS {
        return Err(format!(
            "singular interpolation matrix at column {col} (pivot {pivot_val})"
        ));
    }
    a.swap(col, pivot_row);
    b.swap(col, pivot_row);
    eliminate_tail_rows(a, b, col);
    Ok(())
}

fn eliminate_tail_rows(a: &mut [Vec<f64>], b: &mut [[f64; 3]], col: usize) {
    let (head, tail) = a.split_at_mut(col + 1);
    let (pivot_vals, pivot_rhs) = (&head[col], b[col]);
    for (offset, row_vals) in tail.iter_mut().enumerate() {
        let factor = row_vals[col] / pivot_vals[col];
        if factor == 0.0 {
            continue;
        }
        row_vals[col] = 0.0;
        for (dst, &src) in row_vals[(col + 1)..]
            .iter_mut()
            .zip(&pivot_vals[(col + 1)..])
        {
            *dst -= factor * src;
        }
        for (dst, &src) in b[col + 1 + offset].iter_mut().zip(&pivot_rhs) {
            *dst -= factor * src;
        }
    }
}

fn back_substitute_3d(a: &[Vec<f64>], b: &[[f64; 3]]) -> Vec<[f64; 3]> {
    let n = a.len();
    let mut x = vec![[0.0; 3]; n];
    for row in (0..n).rev() {
        let mut rhs = b[row];
        for j in (row + 1)..n {
            let coeff = a[row][j];
            for c in 0..3 {
                rhs[c] -= coeff * x[j][c];
            }
        }
        let diag = a[row][row];
        for c in 0..3 {
            x[row][c] = rhs[c] / diag;
        }
    }
    x
}

fn find_pivot_row(a: &[Vec<f64>], col: usize) -> usize {
    let mut best_row = col;
    let mut best_abs = a[col][col].abs();
    for (row, r_vals) in a.iter().enumerate().skip(col + 1) {
        let v = r_vals[col].abs();
        if v > best_abs {
            best_abs = v;
            best_row = row;
        }
    }
    best_row
}

/// Compute Greville abscissae `xi_i = (1/p) * sum_{r=1..=p} knots[i + r]` for `i = 0..n`.
pub(crate) fn greville_abscissae(n: usize, degree: usize, knots: &[f64]) -> Vec<f64> {
    (0..n)
        .map(|i| {
            let sum: f64 = knots[(i + 1)..=(i + degree)].iter().sum();
            sum / degree as f64
        })
        .collect()
}

/// Return `true` when matching endpoint pair `b` in reverse against `a` is strictly closer
/// by more than `CONFUSION_TOL`.
pub(crate) fn endpoints_prefer_reversed(a: ([f64; 3], [f64; 3]), b: ([f64; 3], [f64; 3])) -> bool {
    let fwd = vec3::dist(a.0, b.0) + vec3::dist(a.1, b.1);
    let rev = vec3::dist(a.0, b.1) + vec3::dist(a.1, b.0);
    rev + CONFUSION_TOL < fwd
}

/// Join one or more head-to-tail NURBS curves into an exact `C^0` piecewise NURBS curve,
/// returning the joined curve and each segment's normalized parameter sub-interval `[t_j, t_{j+1}]`.
pub(crate) fn join_nurbs_curves_exact(
    curves: &[NurbsCurve3D],
) -> Result<(NurbsCurve3D, Vec<[f64; 2]>), String> {
    if curves.is_empty() {
        return Err("join_nurbs_curves_exact requires at least one curve".into());
    }
    if curves.len() == 1 {
        return Ok((curves[0].normalized_domain(), vec![[0.0, 1.0]]));
    }
    let max_deg = curves.iter().map(|c| c.degree).max().unwrap_or(1);
    let elevated = elevate_chain_to_degree(curves, max_deg)?;
    let ranges = arc_length_ranges(&elevated);
    let cvs = concat_chain_cvs(&elevated);
    let weights = concat_chain_weights(&elevated);
    let knots = concat_chain_knots(&elevated, &ranges, max_deg);
    let curve = NurbsCurve3D::from_explicit(max_deg, cvs, weights, knots)?;
    Ok((curve, ranges))
}

fn elevate_chain_to_degree(
    curves: &[NurbsCurve3D],
    target_deg: usize,
) -> Result<Vec<NurbsCurve3D>, String> {
    curves
        .iter()
        .map(|c| {
            let norm = c.normalized_domain();
            if norm.degree < target_deg {
                elevate_curve_degree(&norm, target_deg)
            } else {
                Ok(norm)
            }
        })
        .collect()
}

fn arc_length_ranges(curves: &[NurbsCurve3D]) -> Vec<[f64; 2]> {
    let lens: Vec<f64> = curves.iter().map(approx_curve_length).collect();
    let total: f64 = lens.iter().sum();
    let k = curves.len();
    if total <= CONFUSION_TOL || lens.iter().any(|&l| l <= CONFUSION_TOL) {
        return (0..k)
            .map(|j| [j as f64 / k as f64, (j + 1) as f64 / k as f64])
            .collect();
    }
    let mut acc = 0.0;
    lens.iter()
        .enumerate()
        .map(|(j, &len)| {
            let t0 = acc / total;
            acc += len;
            let t1 = if j + 1 == k { 1.0 } else { acc / total };
            [t0, t1]
        })
        .collect()
}

fn approx_curve_length(curve: &NurbsCurve3D) -> f64 {
    let (a, b) = curve.domain();
    let steps = 16usize;
    let mut prev = curve.eval(a);
    let mut sum = 0.0;
    for i in 1..=steps {
        let cur = curve.eval(a + (b - a) * (i as f64 / steps as f64));
        sum += vec3::dist(prev, cur);
        prev = cur;
    }
    sum
}

fn concat_chain_cvs(curves: &[NurbsCurve3D]) -> Vec<[f64; 3]> {
    let mut cvs = curves[0].control_points.clone();
    for c in &curves[1..] {
        cvs.extend_from_slice(&c.control_points[1..]);
    }
    cvs
}

fn concat_chain_weights(curves: &[NurbsCurve3D]) -> Option<Vec<f64>> {
    if !curves.iter().any(|c| c.weights.is_some()) {
        return None;
    }
    let mut ws = curve_weights(&curves[0]);
    for c in &curves[1..] {
        let cw = curve_weights(c);
        let prev = *ws.last().unwrap_or(&1.0);
        let scale = if cw[0].abs() > MIN_NURBS_WEIGHT_TOL {
            prev / cw[0]
        } else {
            1.0
        };
        ws.extend(cw[1..].iter().map(|&w| w * scale));
    }
    Some(ws)
}

fn curve_weights(c: &NurbsCurve3D) -> Vec<f64> {
    c.weights
        .clone()
        .unwrap_or_else(|| vec![1.0; c.control_points.len()])
}

fn concat_chain_knots(curves: &[NurbsCurve3D], ranges: &[[f64; 2]], deg: usize) -> Vec<f64> {
    let mut knots = vec![0.0; deg + 1];
    for (j, (c, &[t0, t1])) in curves.iter().zip(ranges).enumerate() {
        let (a, b) = c.domain();
        let span = (b - a).max(SINGULARITY_TOL);
        let interior = &c.knots[(deg + 1)..c.control_points.len()];
        knots.extend(interior.iter().map(|&u| t0 + ((u - a) / span) * (t1 - t0)));
        let mult = if j + 1 < curves.len() { deg } else { deg + 1 };
        knots.extend(std::iter::repeat_n(t1, mult));
    }
    knots
}
