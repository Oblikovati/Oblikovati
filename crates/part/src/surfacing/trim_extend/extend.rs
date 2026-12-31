// SPDX-License-Identifier: GPL-2.0-only
//! Class-A NURBS surface edge extension (`Linear`, `Extrapolate`, `Merge`) along any natural
//! boundary (`UMin`, `UMax`, `VMin`, `VMax`) preserving position, tangent/curvature continuity,
//! and valid clamped knot vectors (Milestone M49 P2, #4253).

use super::{
    TrimExtendError,
    extend_helpers::{
        extend_u_max_along_edge, extend_u_max_circular, reverse_u_preserving_domain,
        transpose_patch,
    },
    extend_merge::extend_u_max_merge,
};
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use crate::surfacing::symmetry::SurfaceBoundaryEdge;
use crate::vec3;
use serde::{Deserialize, Serialize};

const MIN_EXTEND_DIST: f64 = 1e-9;
const MAX_EXTEND_DIST: f64 = 10_000.0;
pub(super) const TANGENT_EPS: f64 = 1e-12;

/// Strategy for extending a NURBS surface patch beyond a natural boundary edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ExtendMode {
    /// Append a ruled G1-continuous linear span of length `distance` along the boundary tangent.
    Linear,
    /// Append a curvature-preserving (G2/C2) polynomial span of length `distance`.
    Extrapolate,
    /// Extend the existing patch smoothly without adding an interior knot seam (same pole count).
    Merge,
    /// Extend along the interpolated direction of the two lateral boundary edges (S21).
    AlongEdge,
    /// Append a curved circular-arc span continuing tangent/curvature from the boundary (5o).
    Circular,
}

impl ExtendMode {
    /// The mode for an extension that becomes a part of its surface. An extrapolation continues the
    /// polynomials of the surface, thus it needs no knot at the old edge. Each other shape needs one,
    /// and it stays the shape that the user selected.
    ///
    /// # Example
    /// ```ignore
    /// assert_eq!(ExtendMode::Linear.merged(), ExtendMode::Linear);
    /// ```
    pub fn merged(self) -> Self {
        match self {
            Self::Extrapolate => Self::Merge,
            other => other,
        }
    }
}

/// Extend a NURBS surface patch along `edge_side` (`UMin`, `UMax`, `VMin`, `VMax`) by `distance`
/// (database units `cm`) using `mode`, preserving boundary position, tangent continuity, and
/// valid clamped knot vectors.
///
/// Example:
/// ```ignore
/// let extended = extend_surface_edge(&patch, SurfaceBoundaryEdge::UMax, 3.0, ExtendMode::Linear)?;
/// ```ignore
pub fn extend_surface_edge(
    patch: &NurbsSurfacePatch,
    edge_side: SurfaceBoundaryEdge,
    distance: f64,
    mode: ExtendMode,
) -> Result<NurbsSurfacePatch, TrimExtendError> {
    validate_extend_distance(distance)?;
    on_u_max(patch, edge_side, |side| extend_u_max(side, distance, mode))
}

/// The part that [`extend_surface_edge`] adds, as a surface of its own. The surface keeps its shape.
/// The part has the old edge as a side and the same continuity to the surface as the extension.
///
/// Example:
/// ```ignore
/// let part = extension_of_edge(&patch, SurfaceBoundaryEdge::UMax, 3.0, ExtendMode::Linear)?;
/// ```
pub fn extension_of_edge(
    patch: &NurbsSurfacePatch,
    edge_side: SurfaceBoundaryEdge,
    distance: f64,
    mode: ExtendMode,
) -> Result<NurbsSurfacePatch, TrimExtendError> {
    validate_extend_distance(distance)?;
    if mode == ExtendMode::Merge {
        let msg = "extend mode merge: expected linear, extrapolate, circular, or alongEdge for a \
                   separate surface";
        return Err(TrimExtendError::InvalidInput(msg.to_owned()));
    }
    on_u_max(patch, edge_side, |side| {
        last_u_span(&extend_u_max(side, distance, mode)?)
    })
}

/// The last span along U. The knot before it occurs as often as the degree, thus the last
/// `degree + 1` rows are its control points.
fn last_u_span(patch: &NurbsSurfacePatch) -> Result<NurbsSurfacePatch, TrimExtendError> {
    let (degree, first) = (patch.u_degree, patch.poles_u() - patch.u_degree - 1);
    let (start, end) = (patch.u_knots[patch.poles_u() - 1], patch.u_domain().1);
    let u_knots = [vec![start; degree + 1], vec![end; degree + 1]].concat();
    let weights = patch.weights.as_ref().map(|rows| rows[first..].to_vec());
    let poles = patch.cv_grid[first..].to_vec();
    let (v_degree, v_knots) = (patch.v_degree, patch.v_knots.clone());
    Ok(NurbsSurfacePatch::new(
        degree, v_degree, u_knots, v_knots, poles, weights,
    )?)
}

/// Do `change` at the last U side of the patch, which is turned until `edge_side` is that side.
fn on_u_max(
    patch: &NurbsSurfacePatch,
    edge_side: SurfaceBoundaryEdge,
    change: impl Fn(&NurbsSurfacePatch) -> Result<NurbsSurfacePatch, TrimExtendError>,
) -> Result<NurbsSurfacePatch, TrimExtendError> {
    match edge_side {
        SurfaceBoundaryEdge::UMax => change(patch),
        SurfaceBoundaryEdge::UMin => on_reversed(patch, change),
        SurfaceBoundaryEdge::VMax => transpose_patch(&change(&transpose_patch(patch)?)?),
        SurfaceBoundaryEdge::VMin => {
            transpose_patch(&on_reversed(&transpose_patch(patch)?, change)?)
        }
    }
}

fn validate_extend_distance(distance: f64) -> Result<(), TrimExtendError> {
    if !distance.is_finite() || distance <= MIN_EXTEND_DIST || distance > MAX_EXTEND_DIST {
        let msg = format!(
            "extend distance {distance} must be finite, > {MIN_EXTEND_DIST:.1e}, and <= {MAX_EXTEND_DIST}"
        );
        return Err(TrimExtendError::InvalidInput(msg));
    }
    Ok(())
}

fn on_reversed(
    patch: &NurbsSurfacePatch,
    change: impl Fn(&NurbsSurfacePatch) -> Result<NurbsSurfacePatch, TrimExtendError>,
) -> Result<NurbsSurfacePatch, TrimExtendError> {
    let (u0, u1) = patch.u_domain();
    let changed = change(&reverse_u_preserving_domain(patch, u0 + u1)?)?;
    reverse_u_preserving_domain(&changed, u0 + u1)
}

fn extend_u_max(
    patch: &NurbsSurfacePatch,
    distance: f64,
    mode: ExtendMode,
) -> Result<NurbsSurfacePatch, TrimExtendError> {
    match mode {
        ExtendMode::Linear => extend_u_max_linear(patch, distance),
        ExtendMode::Extrapolate => extend_u_max_extrapolate(patch, distance),
        ExtendMode::Merge => extend_u_max_merge(patch, distance),
        ExtendMode::AlongEdge => extend_along_edge_dispatch(patch, distance),
        ExtendMode::Circular => extend_circular_dispatch(patch, distance),
    }
}

fn extend_along_edge_dispatch(
    patch: &NurbsSurfacePatch,
    distance: f64,
) -> Result<NurbsSurfacePatch, TrimExtendError> {
    let (d0, _) = column_end_derivatives(patch, 0);
    let (d1, _) = column_end_derivatives(patch, patch.poles_v() - 1);
    extend_u_max_along_edge(
        patch,
        distance,
        (d0, vec3::norm(d0)),
        (d1, vec3::norm(d1)),
        append_boundary_weights,
        append_clamped_span,
    )
}

fn extend_circular_dispatch(
    patch: &NurbsSurfacePatch,
    distance: f64,
) -> Result<NurbsSurfacePatch, TrimExtendError> {
    let derivs: Vec<_> = (0..patch.poles_v())
        .map(|iv| column_end_derivatives(patch, iv))
        .collect();
    extend_u_max_circular(
        patch,
        distance,
        &derivs,
        append_boundary_weights,
        append_clamped_span,
    )
}

pub(super) fn column_end_derivatives(patch: &NurbsSurfacePatch, iv: usize) -> ([f64; 3], [f64; 3]) {
    let (nu, p, u) = (patch.poles_u(), patch.u_degree, &patch.u_knots);
    let du1 = (u[nu] - u[nu - 1]).max(TANGENT_EPS);
    let (p_last, p_prev) = (patch.cv_grid[nu - 1][iv], patch.cv_grid[nu - 2][iv]);
    let w_ratio = patch
        .weights
        .as_ref()
        .map_or(1.0, |w| w[nu - 2][iv] / w[nu - 1][iv].max(TANGENT_EPS));
    let mut d1 = vec3::scale(vec3::sub(p_last, p_prev), (p as f64 / du1) * w_ratio);
    if vec3::norm(d1) < TANGENT_EPS {
        let chord = vec3::sub(p_last, patch.cv_grid[0][iv]);
        if vec3::norm(chord) >= TANGENT_EPS {
            d1 = vec3::scale(chord, 1.0 / (u[nu] - u[p]).max(TANGENT_EPS));
        }
    }
    (d1, column_second_deriv(patch, iv, du1))
}

fn column_second_deriv(patch: &NurbsSurfacePatch, iv: usize, du1: f64) -> [f64; 3] {
    let (nu, p, u) = (patch.poles_u(), patch.u_degree, &patch.u_knots);
    if p < 2 || nu < 3 {
        return [0.0; 3];
    }
    let du2 = (u[nu] - u[nu - 2]).max(TANGENT_EPS);
    let (p_last, p_prev, p_prev2) = (
        patch.cv_grid[nu - 1][iv],
        patch.cv_grid[nu - 2][iv],
        patch.cv_grid[nu - 3][iv],
    );
    let term1 = vec3::scale(vec3::sub(p_last, p_prev), 1.0 / du1);
    let term2 = vec3::scale(vec3::sub(p_prev, p_prev2), 1.0 / du2);
    vec3::scale(vec3::sub(term1, term2), (p * (p - 1)) as f64 / du1)
}

fn extend_u_max_linear(
    patch: &NurbsSurfacePatch,
    distance: f64,
) -> Result<NurbsSurfacePatch, TrimExtendError> {
    let (nu, p) = (patch.poles_u(), patch.u_degree);
    let (dirs, avg_speed) = linear_boundary_dirs(patch)?;
    let mut cv_grid = patch.cv_grid.clone();
    for k in 1..=p {
        let dk = distance * (k as f64 / p as f64);
        let row = dirs
            .iter()
            .enumerate()
            .map(|(iv, &d)| vec3::add(patch.cv_grid[nu - 1][iv], vec3::scale(d, dk)))
            .collect();
        cv_grid.push(row);
    }
    build_extended_u_patch(patch, cv_grid, distance / avg_speed)
}

fn build_extended_u_patch(
    patch: &NurbsSurfacePatch,
    cv_grid: Vec<Vec<[f64; 3]>>,
    du_ext: f64,
) -> Result<NurbsSurfacePatch, TrimExtendError> {
    let (nu, p) = (patch.poles_u(), patch.u_degree);
    let weights = append_boundary_weights(patch.weights.as_ref(), nu - 1, p);
    let u_knots = append_clamped_span(&patch.u_knots, p, du_ext);
    let vk = patch.v_knots.clone();
    Ok(NurbsSurfacePatch::new(
        p,
        patch.v_degree,
        u_knots,
        vk,
        cv_grid,
        weights,
    )?)
}

fn linear_boundary_dirs(
    patch: &NurbsSurfacePatch,
) -> Result<(Vec<[f64; 3]>, f64), TrimExtendError> {
    let nv = patch.poles_v();
    let (mut dirs, mut speed_sum) = (Vec::with_capacity(nv), 0.0);
    for iv in 0..nv {
        let (d1, _) = column_end_derivatives(patch, iv);
        let dir = vec3::normalize(d1, TANGENT_EPS).ok_or_else(|| {
            TrimExtendError::GeometryError(format!(
                "degenerate boundary tangent at column {iv} during linear extend"
            ))
        })?;
        dirs.push(dir);
        speed_sum += vec3::norm(d1);
    }
    Ok((dirs, (speed_sum / nv as f64).max(TANGENT_EPS)))
}

pub(super) fn extend_u_max_extrapolate(
    patch: &NurbsSurfacePatch,
    distance: f64,
) -> Result<NurbsSurfacePatch, TrimExtendError> {
    let derivs: Vec<_> = (0..patch.poles_v())
        .map(|iv| column_end_derivatives(patch, iv))
        .collect();
    let avg = (derivs.iter().map(|(d1, _)| vec3::norm(*d1)).sum::<f64>() / derivs.len() as f64)
        .max(TANGENT_EPS);
    let h = solve_positive_step(distance / avg, distance, |s| mean_taylor_disp(&derivs, s));
    let mut cv_grid = patch.cv_grid.clone();
    cv_grid.extend(extrapolate_rows(patch, &derivs, h));
    build_extended_u_patch(patch, cv_grid, h)
}

pub(super) fn mean_taylor_disp(derivs: &[([f64; 3], [f64; 3])], h: f64) -> f64 {
    let total: f64 = derivs
        .iter()
        .map(|&(d1, d2)| vec3::norm(vec3::add(vec3::scale(d1, h), vec3::scale(d2, 0.5 * h * h))))
        .sum();
    total / derivs.len() as f64
}

fn extrapolate_rows(
    patch: &NurbsSurfacePatch,
    derivs: &[([f64; 3], [f64; 3])],
    h: f64,
) -> Vec<Vec<[f64; 3]>> {
    let (nu, nv, p) = (patch.poles_u(), patch.poles_v(), patch.u_degree);
    let mut rows = vec![vec![[0.0; 3]; nv]; p];
    for (iv, &(d1, d2)) in derivs.iter().enumerate() {
        fill_extrapolate_col(&mut rows, iv, patch.cv_grid[nu - 1][iv], (d1, d2), (p, h));
    }
    rows
}

fn fill_extrapolate_col(
    rows: &mut [Vec<[f64; 3]>],
    iv: usize,
    q0: [f64; 3],
    (d1, d2): ([f64; 3], [f64; 3]),
    (p, h): (usize, f64),
) {
    let q1 = vec3::add(q0, vec3::scale(d1, h / p as f64));
    rows[0][iv] = q1;
    if p < 2 {
        return;
    }
    let accel = vec3::scale(d2, (h * h) / (p * (p - 1)) as f64);
    let (mut p2, mut p1) = (q0, q1);
    for row in rows.iter_mut().skip(1) {
        let next = vec3::add(vec3::sub(vec3::scale(p1, 2.0), p2), accel);
        (row[iv], p2, p1) = (next, p1, next);
    }
}

fn append_boundary_weights(
    weights: Option<&Vec<Vec<f64>>>,
    last_row_idx: usize,
    count: usize,
) -> Option<Vec<Vec<f64>>> {
    weights.map(|w| {
        let mut nw = w.clone();
        nw.extend(std::iter::repeat_n(w[last_row_idx].clone(), count));
        nw
    })
}

fn append_clamped_span(knots: &[f64], degree: usize, du_ext: f64) -> Vec<f64> {
    let u_max = knots[knots.len() - 1];
    let mut out = knots[..knots.len() - 1].to_vec();
    out.extend(std::iter::repeat_n(u_max + du_ext, degree + 1));
    out
}

pub(super) fn solve_positive_step<F: Fn(f64) -> f64>(guess: f64, target: f64, f: F) -> f64 {
    let mut hi = guess.max(crate::tolerances::GEOMETRIC_COINCIDENCE_TOL);
    for _ in 0..24 {
        if f(hi) >= target {
            break;
        }
        hi *= 2.0;
    }
    let mut lo = 0.0;
    for _ in 0..40 {
        let mid = 0.5 * (lo + hi);
        *(if f(mid) < target { &mut lo } else { &mut hi }) = mid;
        if (hi - lo) <= crate::tolerances::SINGULARITY_TOL * hi.max(1.0) {
            break;
        }
    }
    0.5 * (lo + hi)
}
