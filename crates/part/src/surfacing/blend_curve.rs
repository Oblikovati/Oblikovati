// SPDX-License-Identifier: GPL-2.0-only
//! Class-A G0-G3 blend curve builder and junction continuity measurement (Milestone M49, #4250).

use super::align_rebuild::elevate_curve_degree;
pub use super::blend_curve_attach::{BlendBetweenCurvesOptions, build_blend_between_curves};
use super::curves::NurbsCurve3D;
use super::tool_contract::ContinuityOrder;
use crate::vec3;
use serde::{Deserialize, Serialize};

const GEOM_EPS: f64 = 1e-12;
const ZERO_CURVATURE_EPS: f64 = 1e-6;
const CM_TO_MM: f64 = 10.0;

/// Which end of a `NurbsCurve3D` participates in a blend or junction check.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CurveEnd {
    Start,
    End,
}

/// Differential state at one endpoint of a Class-A blend curve (database units: `cm`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlendEndpointState {
    pub point: [f64; 3],
    /// Non-zero tangent vector oriented along the blend flow (`t = 0 -> t = 1`).
    pub tangent: [f64; 3],
    /// Curvature vector `kappa * N` orthogonal to `tangent`.
    pub curvature: [f64; 3],
    /// Optional normal-plane arc-length curvature-rate vector `(d kappa / ds)_perp` for G3.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d3: Option<[f64; 3]>,
}

impl BlendEndpointState {
    /// Extract an outgoing start-endpoint state from `curve` at `end` (for the start of a blend).
    /// Example: `BlendEndpointState::from_curve_start(&curve_a, CurveEnd::End)?`.
    pub fn from_curve_start(curve: &NurbsCurve3D, end: CurveEnd) -> Result<Self, String> {
        let sign = match end {
            CurveEnd::End => 1.0,
            CurveEnd::Start => -1.0,
        };
        extract_endpoint_state(curve, end, sign)
    }

    /// Extract an incoming end-endpoint state from `curve` at `end` (for the end of a blend).
    /// Example: `BlendEndpointState::from_curve_end(&curve_b, CurveEnd::Start)?`.
    pub fn from_curve_end(curve: &NurbsCurve3D, end: CurveEnd) -> Result<Self, String> {
        let sign = match end {
            CurveEnd::Start => 1.0,
            CurveEnd::End => -1.0,
        };
        extract_endpoint_state(curve, end, sign)
    }
    /// Extract a differential endpoint state from `curve` at domain parameter `t`, optionally
    /// reversing tangent and G3 curvature-rate orientation when `reverse` is `true`.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::surfacing::{BlendEndpointState, NurbsCurve3D};
    /// let curve = NurbsCurve3D::from_cvs(
    ///     3,
    ///     vec![[0., 0., 0.], [1., 1., 0.], [2., 1., 0.], [3., 0., 0.]],
    ///     None,
    /// ).unwrap();
    /// let mid = BlendEndpointState::from_curve_at_param(&curve, 0.5, false).unwrap();
    /// assert!((mid.point[0] - 1.5).abs() < 1e-9);
    /// ```
    pub fn from_curve_at_param(
        curve: &NurbsCurve3D,
        t: f64,
        reverse: bool,
    ) -> Result<Self, String> {
        let u = clamp_curve_param(curve, t)?;
        let sign = if reverse { -1.0 } else { 1.0 };
        let tangent = curve.unit_tangent(u).ok_or_else(|| {
            "cannot extract blend endpoint state from degenerate tangent".to_string()
        })?;
        Ok(Self {
            point: curve.eval(u),
            tangent: vec3::scale(tangent, sign),
            curvature: curve.curvature_vector(u),
            d3: Some(vec3::scale(curve.curvature_rate_vector(u), sign)),
        })
    }

    /// Return a copy of this endpoint state with its tangent (and G3 curvature-rate) direction flipped.
    pub fn flipped_tangent(mut self) -> Self {
        self.tangent = vec3::scale(self.tangent, -1.0);
        if let Some(d3) = self.d3 {
            self.d3 = Some(vec3::scale(d3, -1.0));
        }
        self
    }
}

/// Specification for a single-span Class-A Bézier/NURBS blend curve with independent
/// start/end `ContinuityOrder` (G0..G3) and tangent/curvature scale factors.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlendCurveSpec {
    pub start: BlendEndpointState,
    pub end: BlendEndpointState,
    pub continuity_a: ContinuityOrder,
    pub continuity_b: ContinuityOrder,
    pub scale_a: f64,
    pub scale_b: f64,
}

/// Measured geometric continuity across a junction between two 3D NURBS curves.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurveJunctionContinuity {
    /// Euclidean position gap at the junction in millimetres (`cm * 10`).
    pub position_gap_mm: f64,
    /// Tangent angle deviation in degrees (`0.0..=180.0`).
    pub tangent_angle_deg: f64,
    /// Relative curvature-vector deviation `||k_a - k_b|| / max(||k_a||, ||k_b||)`.
    pub curvature_relative_dev: f64,
    /// Relative curvature-rate deviation for G3 verification.
    pub curvature_rate_relative_dev: f64,
    /// Scalar curvature of curve A at the junction (`1/cm`).
    pub curvature_a: f64,
    /// Scalar curvature of curve B at the junction (`1/cm`).
    pub curvature_b: f64,
}

#[cfg(test)]
impl CurveJunctionContinuity {
    /// Check whether this junction satisfies `order` within `tol`.
    pub fn satisfies(
        &self,
        order: ContinuityOrder,
        tol: super::tool_contract::ClassAContinuityTolerances,
    ) -> bool {
        let rank = continuity_rank(order);
        if !tol.passes_g0(self.position_gap_mm) {
            return false;
        }
        if rank >= 1 && !tol.passes_g1(self.tangent_angle_deg) {
            return false;
        }
        if rank >= 2 && self.curvature_relative_dev > tol.curvature_ratio {
            return false;
        }
        if rank >= 3 && self.curvature_rate_relative_dev > tol.curvature_rate_ratio {
            return false;
        }
        true
    }
}

/// Build a single-span Bézier/NURBS blend curve analytically satisfying `spec`.
/// Degree is `1` (G0/G0), `3` (up to G1), `5` (up to G2), or `7` (up to G3).
/// Example: `let blend = build_blend_curve(&spec)?;`.
pub fn build_blend_curve(spec: &BlendCurveSpec) -> Result<NurbsCurve3D, String> {
    let chord = validate_blend_curve_spec(spec)?;
    let (rank_a, rank_b) = (
        continuity_rank(spec.continuity_a),
        continuity_rank(spec.continuity_b),
    );
    if rank_a.min(rank_b) >= 1 && rank_a != rank_b {
        return build_mixed_blend(spec, (rank_a, rank_b), chord);
    }
    let max_rank = rank_a.max(rank_b);
    let degree = 2 * max_rank + 1;
    let mut poles = vec![[0.0; 3]; degree + 1];
    fill_start_poles(&mut poles, spec, (rank_a, max_rank, degree), chord)?;
    fill_end_poles(&mut poles, spec, (rank_b, max_rank, degree), chord)?;
    NurbsCurve3D::from_cvs(degree, poles, None)
}

/// Build a blend between a side with a tangent and a side with a higher order. The lower side does
/// not ask for the next derivative, so its curvature or its curvature rate must follow from the
/// other side. A pole that the higher degree adds must not set that value (#4405): the curve is
/// solved with exactly the asked conditions, and the degree elevation then gives the degree of the
/// contract without a change of the shape.
fn build_mixed_blend(
    spec: &BlendCurveSpec,
    (rank_a, rank_b): (usize, usize),
    chord: f64,
) -> Result<NurbsCurve3D, String> {
    let degree = rank_a + rank_b + 1;
    let mut poles = vec![[0.0; 3]; degree + 1];
    fill_start_poles(&mut poles, spec, (rank_a, rank_a, degree), chord)?;
    fill_end_poles(&mut poles, spec, (rank_b, rank_b, degree), chord)?;
    let exact = NurbsCurve3D::from_cvs(degree, poles, None)?;
    elevate_curve_degree(&exact, 2 * rank_a.max(rank_b) + 1)
}

fn validate_blend_curve_spec(spec: &BlendCurveSpec) -> Result<f64, String> {
    if !spec.scale_a.is_finite() || spec.scale_a <= GEOM_EPS {
        return Err(format!(
            "blend scale_a ({}) must be finite and > 0",
            spec.scale_a
        ));
    }
    if !spec.scale_b.is_finite() || spec.scale_b <= GEOM_EPS {
        return Err(format!(
            "blend scale_b ({}) must be finite and > 0",
            spec.scale_b
        ));
    }
    let chord = vec3::dist(spec.start.point, spec.end.point);
    if !chord.is_finite() || chord <= GEOM_EPS {
        return Err("blend curve start and end points coincide or are non-finite".into());
    }
    Ok(chord)
}

/// Measure position gap (mm), tangent angle (deg), curvature relative deviation,
/// and curvature-rate relative deviation at the junction `(curve_a, end_a)` <-> `(curve_b, end_b)`.
/// Example: `let m = measure_curve_junction_continuity(&a, CurveEnd::End, &b, CurveEnd::Start);`.
pub fn measure_curve_junction_continuity(
    curve_a: &NurbsCurve3D,
    end_a: CurveEnd,
    curve_b: &NurbsCurve3D,
    end_b: CurveEnd,
) -> CurveJunctionContinuity {
    let (ta, tb) = (end_param(curve_a, end_a), end_param(curve_b, end_b));
    let fa = if end_a == CurveEnd::End { 1.0 } else { -1.0 };
    let fb = if end_b == CurveEnd::Start { 1.0 } else { -1.0 };
    let (ka, kb) = (curve_a.curvature_vector(ta), curve_b.curvature_vector(tb));
    let g3 = (
        vec3::scale(curve_a.curvature_rate_vector(ta), fa),
        vec3::scale(curve_b.curvature_rate_vector(tb), fb),
    );
    let tan =
        junction_tangent_angle_deg(curve_a.unit_tangent(ta), fa, curve_b.unit_tangent(tb), fb);
    let gap = vec3::dist(curve_a.eval(ta), curve_b.eval(tb)) * CM_TO_MM;
    build_junction_continuity(gap, tan, (ka, kb), g3)
}

fn build_junction_continuity(
    position_gap_mm: f64,
    tangent_angle_deg: f64,
    (ka, kb): ([f64; 3], [f64; 3]),
    (g3_a, g3_b): ([f64; 3], [f64; 3]),
) -> CurveJunctionContinuity {
    CurveJunctionContinuity {
        position_gap_mm,
        tangent_angle_deg,
        curvature_relative_dev: relative_vec_dev(ka, kb),
        curvature_rate_relative_dev: relative_vec_dev(g3_a, g3_b),
        curvature_a: vec3::norm(ka),
        curvature_b: vec3::norm(kb),
    }
}

fn junction_tangent_angle_deg(
    ta: Option<[f64; 3]>,
    flow_a: f64,
    tb: Option<[f64; 3]>,
    flow_b: f64,
) -> f64 {
    match (ta, tb) {
        (Some(va), Some(vb)) => vec3::dot(vec3::scale(va, flow_a), vec3::scale(vb, flow_b))
            .clamp(-1.0, 1.0)
            .acos()
            .to_degrees(),
        _ => 180.0,
    }
}

fn fill_start_poles(
    poles: &mut [[f64; 3]],
    spec: &BlendCurveSpec,
    (rank, max_rank, degree): (usize, usize, usize),
    chord: f64,
) -> Result<(), String> {
    fill_endpoint_poles(
        poles,
        &spec.start,
        spec.end.point,
        spec.scale_a * chord,
        (rank, max_rank, degree),
        true,
    )
}

fn fill_end_poles(
    poles: &mut [[f64; 3]],
    spec: &BlendCurveSpec,
    (rank, max_rank, degree): (usize, usize, usize),
    chord: f64,
) -> Result<(), String> {
    fill_endpoint_poles(
        poles,
        &spec.end,
        spec.start.point,
        spec.scale_b * chord,
        (rank, max_rank, degree),
        false,
    )
}

fn fill_endpoint_poles(
    poles: &mut [[f64; 3]],
    ep: &BlendEndpointState,
    other_pt: [f64; 3],
    alpha: f64,
    (rank, max_rank, deg): (usize, usize, usize),
    is_start: bool,
) -> Result<(), String> {
    let idx = |k: usize| if is_start { k } else { deg - k };
    poles[idx(0)] = ep.point;
    if max_rank == 0 {
        return Ok(());
    }
    if rank == 0 {
        (1..=max_rank)
            .for_each(|k| poles[idx(k)] = vec3::lerp(ep.point, other_pt, k as f64 / deg as f64));
        return Ok(());
    }
    fill_tangent_poles(poles, ep, (alpha, deg as f64), (rank, max_rank), is_start)
}

fn fill_tangent_poles(
    poles: &mut [[f64; 3]],
    ep: &BlendEndpointState,
    (alpha, n): (f64, f64),
    ranks: (usize, usize),
    is_start: bool,
) -> Result<(), String> {
    let label = if is_start { "start" } else { "end" };
    let t_hat = vec3::normalize(ep.tangent, GEOM_EPS)
        .ok_or_else(|| format!("blend {label} tangent vector must be non-zero"))?;
    fill_higher_poles(poles, ep, (t_hat, alpha, n), ranks, is_start);
    Ok(())
}

fn fill_higher_poles(
    poles: &mut [[f64; 3]],
    ep: &BlendEndpointState,
    (t_hat, alpha, n): ([f64; 3], f64, f64),
    (rank, max_rank): (usize, usize),
    is_start: bool,
) {
    let (sgn, last) = (if is_start { 1.0 } else { -1.0 }, poles.len() - 1);
    let idx = |k: usize| if is_start { k } else { last - k };
    let p0 = ep.point;
    let p1 = vec3::add(p0, vec3::scale(t_hat, sgn * alpha / n));
    poles[idx(1)] = p1;
    if max_rank >= 2 {
        let p2 = blend_g2_pole(p0, p1, ep, (t_hat, alpha, n), rank);
        poles[idx(2)] = p2;
        if max_rank >= 3 {
            poles[idx(3)] = blend_g3_pole((p0, p1, p2), ep, (t_hat, alpha, n, sgn), rank);
        }
    }
}

fn blend_g2_pole(
    p0: [f64; 3],
    p1: [f64; 3],
    ep: &BlendEndpointState,
    (t_hat, alpha, n): ([f64; 3], f64, f64),
    rank: usize,
) -> [f64; 3] {
    let k_vec = if rank >= 2 {
        reject_along(ep.curvature, t_hat)
    } else {
        [0.0; 3]
    };
    let d2 = vec3::scale(k_vec, (alpha * alpha) / (n * (n - 1.0)));
    vec3::add(vec3::sub(vec3::scale(p1, 2.0), p0), d2)
}

fn blend_g3_pole(
    (p0, p1, p2): ([f64; 3], [f64; 3], [f64; 3]),
    ep: &BlendEndpointState,
    (t_hat, alpha, n, sgn): ([f64; 3], f64, f64, f64),
    rank: usize,
) -> [f64; 3] {
    let g3 = if rank >= 3 {
        reject_along(ep.d3.unwrap_or([0.0; 3]), t_hat)
    } else {
        [0.0; 3]
    };
    let d3 = vec3::scale(g3, sgn * alpha.powi(3) / (n * (n - 1.0) * (n - 2.0)));
    vec3::add(
        vec3::add(vec3::sub(vec3::scale(p2, 3.0), vec3::scale(p1, 3.0)), p0),
        d3,
    )
}

fn clamp_curve_param(curve: &NurbsCurve3D, t: f64) -> Result<f64, String> {
    let (t0, t1) = curve.domain();
    let tol = crate::tolerances::CURVE_PARAM_KNOT_TOL;
    if !t.is_finite() || t < t0 - tol || t > t1 + tol {
        return Err(format!(
            "curve parameter {t} outside curve domain [{t0}, {t1}]"
        ));
    }
    Ok(t.clamp(t0, t1))
}

fn extract_endpoint_state(
    curve: &NurbsCurve3D,
    end: CurveEnd,
    sign: f64,
) -> Result<BlendEndpointState, String> {
    BlendEndpointState::from_curve_at_param(curve, end_param(curve, end), sign < 0.0)
}

fn continuity_rank(order: ContinuityOrder) -> usize {
    match order {
        ContinuityOrder::FreeBoundary | ContinuityOrder::G0Position => 0,
        ContinuityOrder::G1Tangent | ContinuityOrder::ImpliedTangent => 1,
        ContinuityOrder::G2Curvature | ContinuityOrder::ImpliedCurvature => 2,
        ContinuityOrder::G3CurvatureRate => 3,
    }
}

fn end_param(curve: &NurbsCurve3D, end: CurveEnd) -> f64 {
    let (t0, t1) = curve.domain();
    match end {
        CurveEnd::Start => t0,
        CurveEnd::End => t1,
    }
}

fn reject_along(v: [f64; 3], unit_axis: [f64; 3]) -> [f64; 3] {
    vec3::sub(v, vec3::scale(unit_axis, vec3::dot(v, unit_axis)))
}

fn relative_vec_dev(a: [f64; 3], b: [f64; 3]) -> f64 {
    let max_mag = vec3::norm(a).max(vec3::norm(b));
    if max_mag < ZERO_CURVATURE_EPS {
        return 0.0;
    }
    vec3::dist(a, b) / max_mag
}

#[cfg(test)]
#[path = "blend_curve_tests.rs"]
mod tests;
