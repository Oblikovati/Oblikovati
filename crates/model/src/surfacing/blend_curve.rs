// SPDX-License-Identifier: GPL-2.0-only
//! Class-A G0-G3 blend curve builder and junction continuity measurement (Milestone M49, #4250).

pub use super::blend_curve_attach::{
    BlendBetweenCurvesOptions, BlendBetweenCurvesResult, build_blend_between_curves,
    closest_curve_endpoints,
};
use super::curves::NurbsCurve3D;
use super::tool_contract::{ClassAContinuityTolerances, ContinuityOrder};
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

impl BlendCurveSpec {
    /// Build the exact single-span NURBS blend curve satisfying `continuity_a` and `continuity_b`.
    /// Example: `let blend = spec.build()?;`.
    pub fn build(&self) -> Result<NurbsCurve3D, String> {
        build_blend_curve(self)
    }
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

impl CurveJunctionContinuity {
    /// Check whether this junction satisfies `order` within `tol`.
    /// Example: `report.satisfies(ContinuityOrder::G2Curvature, ClassAContinuityTolerances::default())`.
    pub fn satisfies(&self, order: ContinuityOrder, tol: ClassAContinuityTolerances) -> bool {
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

    let rank_a = continuity_rank(spec.continuity_a);
    let rank_b = continuity_rank(spec.continuity_b);
    let max_rank = rank_a.max(rank_b);
    let degree = 2 * max_rank + 1;
    let mut poles = vec![[0.0; 3]; degree + 1];

    fill_start_poles(&mut poles, spec, rank_a, max_rank, degree, chord)?;
    fill_end_poles(&mut poles, spec, rank_b, max_rank, degree, chord)?;

    NurbsCurve3D::from_cvs(degree, poles, None)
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
    let ta = end_param(curve_a, end_a);
    let tb = end_param(curve_b, end_b);
    let flow_a = if end_a == CurveEnd::End { 1.0 } else { -1.0 };
    let flow_b = if end_b == CurveEnd::Start { 1.0 } else { -1.0 };

    let position_gap_mm = vec3::dist(curve_a.eval(ta), curve_b.eval(tb)) * CM_TO_MM;

    let tangent_angle_deg = match (curve_a.unit_tangent(ta), curve_b.unit_tangent(tb)) {
        (Some(va), Some(vb)) => {
            let dot = vec3::dot(vec3::scale(va, flow_a), vec3::scale(vb, flow_b)).clamp(-1.0, 1.0);
            dot.acos().to_degrees()
        }
        _ => 180.0,
    };

    let ka_vec = curve_a.curvature_vector(ta);
    let kb_vec = curve_b.curvature_vector(tb);
    let curvature_a = vec3::norm(ka_vec);
    let curvature_b = vec3::norm(kb_vec);
    let curvature_relative_dev = relative_vec_dev(ka_vec, kb_vec);

    let g3_a = vec3::scale(curve_a.curvature_rate_vector(ta), flow_a);
    let g3_b = vec3::scale(curve_b.curvature_rate_vector(tb), flow_b);
    let curvature_rate_relative_dev = relative_vec_dev(g3_a, g3_b);

    CurveJunctionContinuity {
        position_gap_mm,
        tangent_angle_deg,
        curvature_relative_dev,
        curvature_rate_relative_dev,
        curvature_a,
        curvature_b,
    }
}

fn fill_start_poles(
    poles: &mut [[f64; 3]],
    spec: &BlendCurveSpec,
    rank: usize,
    max_rank: usize,
    degree: usize,
    chord: f64,
) -> Result<(), String> {
    let n = degree as f64;
    let p0 = spec.start.point;
    poles[0] = p0;
    if max_rank == 0 {
        return Ok(());
    }
    if rank == 0 {
        for (k, slot) in poles.iter_mut().enumerate().take(max_rank + 1).skip(1) {
            *slot = vec3::lerp(p0, spec.end.point, k as f64 / n);
        }
        return Ok(());
    }

    let t_hat = vec3::normalize(spec.start.tangent, GEOM_EPS)
        .ok_or_else(|| "blend start tangent vector must be non-zero".to_string())?;
    let alpha = spec.scale_a * chord;
    let p1 = vec3::add(p0, vec3::scale(t_hat, alpha / n));
    poles[1] = p1;
    if max_rank == 1 {
        return Ok(());
    }

    let k_vec = if rank >= 2 {
        reject_along(spec.start.curvature, t_hat)
    } else {
        [0.0; 3]
    };
    let d2_term = vec3::scale(k_vec, (alpha * alpha) / (n * (n - 1.0)));
    let p2 = vec3::add(vec3::sub(vec3::scale(p1, 2.0), p0), d2_term);
    poles[2] = p2;
    if max_rank == 2 {
        return Ok(());
    }

    let g3 = if rank >= 3 {
        reject_along(spec.start.d3.unwrap_or([0.0; 3]), t_hat)
    } else {
        [0.0; 3]
    };
    let d3_term = vec3::scale(g3, (alpha * alpha * alpha) / (n * (n - 1.0) * (n - 2.0)));
    let base = vec3::add(vec3::sub(vec3::scale(p2, 3.0), vec3::scale(p1, 3.0)), p0);
    poles[3] = vec3::add(base, d3_term);
    Ok(())
}

fn fill_end_poles(
    poles: &mut [[f64; 3]],
    spec: &BlendCurveSpec,
    rank: usize,
    max_rank: usize,
    degree: usize,
    chord: f64,
) -> Result<(), String> {
    let n = degree as f64;
    let pn = spec.end.point;
    poles[degree] = pn;
    if max_rank == 0 {
        return Ok(());
    }
    if rank == 0 {
        for k in 1..=max_rank {
            poles[degree - k] = vec3::lerp(pn, spec.start.point, k as f64 / n);
        }
        return Ok(());
    }

    let t_hat = vec3::normalize(spec.end.tangent, GEOM_EPS)
        .ok_or_else(|| "blend end tangent vector must be non-zero".to_string())?;
    let alpha = spec.scale_b * chord;
    let pn1 = vec3::sub(pn, vec3::scale(t_hat, alpha / n));
    poles[degree - 1] = pn1;
    if max_rank == 1 {
        return Ok(());
    }

    let k_vec = if rank >= 2 {
        reject_along(spec.end.curvature, t_hat)
    } else {
        [0.0; 3]
    };
    let d2_term = vec3::scale(k_vec, (alpha * alpha) / (n * (n - 1.0)));
    let pn2 = vec3::add(vec3::sub(vec3::scale(pn1, 2.0), pn), d2_term);
    poles[degree - 2] = pn2;
    if max_rank == 2 {
        return Ok(());
    }

    let g3 = if rank >= 3 {
        reject_along(spec.end.d3.unwrap_or([0.0; 3]), t_hat)
    } else {
        [0.0; 3]
    };
    let d3_term = vec3::scale(g3, (alpha * alpha * alpha) / (n * (n - 1.0) * (n - 2.0)));
    let base = vec3::add(vec3::sub(vec3::scale(pn2, 3.0), vec3::scale(pn1, 3.0)), pn);
    poles[degree - 3] = vec3::sub(base, d3_term);
    Ok(())
}

fn extract_endpoint_state(
    curve: &NurbsCurve3D,
    end: CurveEnd,
    sign: f64,
) -> Result<BlendEndpointState, String> {
    let t = end_param(curve, end);
    let tangent = curve
        .unit_tangent(t)
        .ok_or_else(|| "cannot extract blend endpoint state from degenerate tangent".to_string())?;
    Ok(BlendEndpointState {
        point: curve.eval(t),
        tangent: vec3::scale(tangent, sign),
        curvature: curve.curvature_vector(t),
        d3: Some(vec3::scale(curve.curvature_rate_vector(t), sign)),
    })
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
mod tests {
    use super::*;

    fn parent_curves() -> (NurbsCurve3D, NurbsCurve3D) {
        let curve_a = NurbsCurve3D::from_cvs(
            3,
            vec![
                [-8.0, 0.0, 0.0],
                [-5.0, 2.0, 0.4],
                [-2.5, 2.5, 0.8],
                [0.0, 1.0, 0.5],
            ],
            None,
        )
        .expect("curve_a");
        let curve_b = NurbsCurve3D::from_cvs(
            3,
            vec![
                [6.0, 0.0, -0.5],
                [8.5, -1.5, -0.2],
                [11.0, -1.0, 0.6],
                [14.0, 0.5, 1.0],
            ],
            None,
        )
        .expect("curve_b");
        (curve_a, curve_b)
    }

    #[test]
    fn blend_curves_satisfy_g0_g1_g2_g3_within_class_a_tolerances() {
        let (curve_a, curve_b) = parent_curves();
        let start = BlendEndpointState::from_curve_start(&curve_a, CurveEnd::End).expect("start");
        let end = BlendEndpointState::from_curve_end(&curve_b, CurveEnd::Start).expect("end");
        let strict_tol = ClassAContinuityTolerances {
            position_mm: 1e-4,
            tangent_deg: 0.05,
            curvature_ratio: 0.005,
            curvature_rate_ratio: 0.005,
        };

        let cases = [
            (ContinuityOrder::G0Position, 1),
            (ContinuityOrder::G1Tangent, 3),
            (ContinuityOrder::G2Curvature, 5),
            (ContinuityOrder::G3CurvatureRate, 7),
        ];

        for (order, expected_degree) in cases {
            let spec = BlendCurveSpec {
                start,
                end,
                continuity_a: order,
                continuity_b: order,
                scale_a: 1.0,
                scale_b: 1.0,
            };
            let blend = spec.build().expect("blend curve");
            assert_eq!(blend.degree, expected_degree);

            let ja =
                measure_curve_junction_continuity(&curve_a, CurveEnd::End, &blend, CurveEnd::Start);
            let jb =
                measure_curve_junction_continuity(&blend, CurveEnd::End, &curve_b, CurveEnd::Start);
            assert!(
                ja.satisfies(order, strict_tol),
                "start junction failed {order:?}: {ja:?}"
            );
            assert!(
                jb.satisfies(order, strict_tol),
                "end junction failed {order:?}: {jb:?}"
            );
        }
    }

    #[test]
    fn asymmetric_blend_supports_mixed_continuity_and_scales() {
        let (curve_a, curve_b) = parent_curves();
        let spec = BlendCurveSpec {
            start: BlendEndpointState::from_curve_start(&curve_a, CurveEnd::End).expect("start"),
            end: BlendEndpointState::from_curve_end(&curve_b, CurveEnd::Start).expect("end"),
            continuity_a: ContinuityOrder::G1Tangent,
            continuity_b: ContinuityOrder::G2Curvature,
            scale_a: 0.75,
            scale_b: 1.25,
        };
        let blend = build_blend_curve(&spec).expect("mixed blend");
        assert_eq!(blend.degree, 5);
        let tol = ClassAContinuityTolerances::default();
        let ja =
            measure_curve_junction_continuity(&curve_a, CurveEnd::End, &blend, CurveEnd::Start);
        let jb =
            measure_curve_junction_continuity(&blend, CurveEnd::End, &curve_b, CurveEnd::Start);
        assert!(ja.satisfies(ContinuityOrder::G1Tangent, tol));
        assert!(jb.satisfies(ContinuityOrder::G2Curvature, tol));
    }
}
