// SPDX-License-Identifier: GPL-2.0-only
//! Knot layout, degree/CV-count resolution, weight/knot validation, and collocation parameter
//! selection for rational and Hermite-snapped Edit-Point curve interpolation (#4250).

use super::curves_math::{averaged_knots, greville_abscissae};
use super::curves_options::EditPointInterpRequest;
use crate::tolerances::{CURVE_PARAM_KNOT_TOL, MIN_NURBS_WEIGHT_TOL};

const MIN_DEGREE: usize = 1;

pub(super) struct RationalLayout {
    pub(super) n_cvs: usize,
    pub(super) knots: Vec<f64>,
    pub(super) natural_cubic: bool,
}

impl RationalLayout {
    /// True when the ends of the spans are as many as the points, thus they are their parameters.
    pub(super) fn has_knot_at_each_point(&self, degree: usize, points: usize) -> bool {
        self.n_cvs + 1 == points + degree
    }

    /// The parameters where the spans start and end. A point that is inserted at its place on the
    /// curve keeps the shape only with these parameters: the chord lengths of the points are
    /// different after the insertion (#4405).
    pub(super) fn span_ends(&self, degree: usize) -> Result<Vec<f64>, String> {
        let ends = &self.knots[degree..=self.n_cvs];
        match ends
            .windows(2)
            .all(|it| it[1] > it[0] + CURVE_PARAM_KNOT_TOL)
        {
            true => Ok(ends.to_vec()),
            false => Err(format!(
                "edit-point knots {ends:?}: expected a larger knot at each subsequent point"
            )),
        }
    }
}

pub(super) fn resolve_ep_eff_degree(
    req: &EditPointInterpRequest<'_>,
    ranks: (usize, usize),
) -> Result<usize, String> {
    let m = req.points.len();
    let budget = m + ranks.0 + ranks.1;
    let eff = effective_degree(req.degree, budget, req.progressive_degree);
    let eff_budget = if eff == 3 && ranks == (0, 0) {
        m + 2
    } else {
        budget
    };
    if eff_budget < eff + 1 {
        return Err(format!(
            "edit-point curve of degree {eff} needs at least {} points/constraints, got {budget}",
            eff + 1
        ));
    }
    Ok(eff)
}

fn effective_degree(degree: usize, budget: usize, progressive: bool) -> usize {
    if progressive {
        degree.min(budget.saturating_sub(1)).max(MIN_DEGREE)
    } else {
        degree
    }
}

pub(super) fn resolve_rational_layout(
    req: &EditPointInterpRequest<'_>,
    eff_deg: usize,
    ranks: (usize, usize),
    params: &[f64],
) -> Result<RationalLayout, String> {
    let m = req.points.len();
    let n_cvs = resolve_cv_count(m, eff_deg, ranks, req.weights, req.knots)?;
    check_min_cvs(eff_deg, n_cvs)?;
    if let Some(w) = req.weights {
        validate_positive_weights(w, n_cvs)?;
    }
    let knots = build_or_validate_knots(req.knots, n_cvs, m, eff_deg, ranks, params)?;
    let natural_cubic = ranks == (0, 0) && n_cvs == m + 2 && eff_deg == 3;
    Ok(RationalLayout {
        n_cvs,
        knots,
        natural_cubic,
    })
}

fn check_min_cvs(eff_deg: usize, n_cvs: usize) -> Result<(), String> {
    if n_cvs < eff_deg + 1 {
        return Err(format!(
            "edit-point curve of degree {eff_deg} needs at least {} CVs, got {n_cvs}",
            eff_deg + 1
        ));
    }
    Ok(())
}

fn build_or_validate_knots(
    knots: Option<&[f64]>,
    n_cvs: usize,
    m: usize,
    eff_deg: usize,
    ranks: (usize, usize),
    params: &[f64],
) -> Result<Vec<f64>, String> {
    if let Some(k) = knots {
        validate_clamped_knots(k, n_cvs, eff_deg)?;
        return Ok(k.to_vec());
    }
    if ranks != (0, 0) {
        return Ok(hermite_averaged_knots(params, eff_deg, ranks.0, ranks.1));
    }
    if n_cvs == m + 2 && eff_deg == 3 {
        return Ok(natural_cubic_knots(params));
    }
    Ok(averaged_knots(params, eff_deg))
}

fn resolve_cv_count(
    m: usize,
    eff_deg: usize,
    ranks: (usize, usize),
    weights: Option<&[f64]>,
    knots: Option<&[f64]>,
) -> Result<usize, String> {
    if ranks != (0, 0) {
        return Ok(m + ranks.0 + ranks.1);
    }
    if let Some(k) = knots {
        return cv_count_from_knots(k.len(), m, eff_deg);
    }
    if let Some(w) = weights {
        return cv_count_from_weights(w.len(), m, eff_deg);
    }
    Ok(m)
}

fn cv_count_from_knots(k_len: usize, m: usize, eff_deg: usize) -> Result<usize, String> {
    let base_len = m + eff_deg + 1;
    if k_len == base_len {
        return Ok(m);
    }
    if eff_deg == 3 && k_len == m + 2 + eff_deg + 1 {
        return Ok(m + 2);
    }
    Err(format!(
        "edit-point knot vector length {k_len} does not match expected {base_len} (points + degree + 1)"
    ))
}

fn cv_count_from_weights(w_len: usize, m: usize, eff_deg: usize) -> Result<usize, String> {
    if w_len == m {
        return Ok(m);
    }
    if eff_deg == 3 && w_len == m + 2 {
        return Ok(m + 2);
    }
    Err(format!(
        "edit-point weights length {w_len} does not match point count {m}"
    ))
}

fn validate_positive_weights(weights: &[f64], expected: usize) -> Result<(), String> {
    if weights.len() != expected {
        return Err(format!(
            "weights length {} does not match control point count {expected}",
            weights.len()
        ));
    }
    for (idx, &w) in weights.iter().enumerate() {
        if !w.is_finite() || w < MIN_NURBS_WEIGHT_TOL {
            return Err(format!(
                "weight {idx} ({w}) must be finite and >= {MIN_NURBS_WEIGHT_TOL}"
            ));
        }
    }
    Ok(())
}

fn validate_clamped_knots(knots: &[f64], n_cvs: usize, degree: usize) -> Result<(), String> {
    let expected = n_cvs + degree + 1;
    if knots.len() != expected {
        return Err(format!(
            "knot vector length {} does not match expected {expected} (CVs + degree + 1)",
            knots.len()
        ));
    }
    if knots.iter().any(|k| !k.is_finite()) {
        return Err("knot vector contains non-finite value".into());
    }
    check_knot_monotonicity(knots)?;
    check_end_clamping(knots, n_cvs, degree)
}

fn check_knot_monotonicity(knots: &[f64]) -> Result<(), String> {
    for pair in knots.windows(2) {
        if pair[1] < pair[0] - CURVE_PARAM_KNOT_TOL {
            return Err(format!(
                "knot vector must be non-decreasing ({} followed by {})",
                pair[0], pair[1]
            ));
        }
    }
    Ok(())
}

fn check_end_clamping(knots: &[f64], n_cvs: usize, degree: usize) -> Result<(), String> {
    let (t0, t1) = (knots[degree], knots[n_cvs]);
    if t1 <= t0 + CURVE_PARAM_KNOT_TOL {
        return Err(format!("knot domain [{t0}, {t1}] is degenerate"));
    }
    if knots[..=degree]
        .iter()
        .any(|&k| (k - t0).abs() > CURVE_PARAM_KNOT_TOL)
    {
        return Err(format!("knot vector must be clamped at start {t0}"));
    }
    if knots[n_cvs..]
        .iter()
        .any(|&k| (k - t1).abs() > CURVE_PARAM_KNOT_TOL)
    {
        return Err(format!("knot vector must be clamped at end {t1}"));
    }
    Ok(())
}

fn natural_cubic_knots(params: &[f64]) -> Vec<f64> {
    let mut knots = Vec::with_capacity(params.len() + 6);
    knots.extend(std::iter::repeat_n(0.0, 4));
    if params.len() > 2 {
        knots.extend_from_slice(&params[1..(params.len() - 1)]);
    }
    knots.extend(std::iter::repeat_n(1.0, 4));
    knots
}

fn hermite_averaged_knots(params: &[f64], degree: usize, r_start: usize, r_end: usize) -> Vec<f64> {
    let m = params.len();
    let mut nodes = Vec::with_capacity(m + r_start + r_end);
    nodes.push(params[0]);
    let start_step = 0.5 * (params[1] - params[0]) / (r_start + 1) as f64;
    for k in 1..=r_start {
        nodes.push(params[0] + start_step * k as f64);
    }
    nodes.extend_from_slice(&params[1..(m - 1)]);
    let end_step = 0.5 * (params[m - 1] - params[m - 2]) / (r_end + 1) as f64;
    for k in (1..=r_end).rev() {
        nodes.push(params[m - 1] - end_step * k as f64);
    }
    nodes.push(params[m - 1]);
    averaged_knots(&nodes, degree)
}

pub(super) fn choose_collocation_params(
    norm_params: &[f64],
    knots: &[f64],
    degree: usize,
    n_cvs: usize,
    allow_greville: bool,
) -> Result<Vec<f64>, String> {
    let (t0, t1) = (knots[degree], knots[n_cvs]);
    let mapped = map_params_to_domain(norm_params, t0, t1);
    if !allow_greville || schoenberg_whitney_ok(&mapped, knots, degree) {
        return Ok(mapped);
    }
    let grev = greville_abscissae(n_cvs, degree, knots);
    if grev.windows(2).all(|w| w[1] > w[0] + CURVE_PARAM_KNOT_TOL) {
        return Ok(grev);
    }
    Err("custom knot vector cannot form strictly increasing collocation parameters".into())
}

fn map_params_to_domain(norm_params: &[f64], t0: f64, t1: f64) -> Vec<f64> {
    let span = t1 - t0;
    let last = norm_params.len() - 1;
    norm_params
        .iter()
        .enumerate()
        .map(|(idx, &p)| match idx {
            0 => t0,
            i if i == last => t1,
            _ => t0 + p * span,
        })
        .collect()
}

fn schoenberg_whitney_ok(params: &[f64], knots: &[f64], degree: usize) -> bool {
    let last = params.len() - 1;
    for (i, &u) in params.iter().enumerate() {
        let out_of_span = u <= knots[i] + CURVE_PARAM_KNOT_TOL
            || u >= knots[i + degree + 1] - CURVE_PARAM_KNOT_TOL;
        if i > 0 && i < last && out_of_span {
            return false;
        }
    }
    true
}
