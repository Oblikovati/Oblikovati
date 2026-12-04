// SPDX-License-Identifier: GPL-2.0-only
//! Surface boundary edge extraction, exact isoparametric cross-section curves, and
//! Class-A cross-boundary continuity measurement (Milestone M49 P1, #4252).

use super::super::{
    blend_curve::{CurveEnd, measure_curve_junction_continuity},
    curves::NurbsCurve3D,
    primary_surfaces::{
        NurbsCurve3d, NurbsSurfacePatch,
        basis::{basis_functions, find_span},
    },
    tool_contract::{ClassAContinuityTolerances, ContinuityOrder},
};
use crate::vec3;
use serde::{Deserialize, Serialize};

const GEOM_EPS: f64 = 1e-12;

/// Identifies one of the four parametric boundary edges of a `NurbsSurfacePatch`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SurfaceEdgeSide {
    /// Boundary at `u = u_min`, parameterized along `v`.
    UMin,
    /// Boundary at `u = u_max`, parameterized along `v`.
    UMax,
    /// Boundary at `v = v_min`, parameterized along `u`.
    VMin,
    /// Boundary at `v = v_max`, parameterized along `u`.
    VMax,
}

impl SurfaceEdgeSide {
    /// Return which `CurveEnd` of the cross-boundary isoparametric curve lies on this edge.
    ///
    /// Example: `assert_eq!(SurfaceEdgeSide::UMax.curve_end(), CurveEnd::End);`
    pub fn curve_end(self) -> CurveEnd {
        match self {
            Self::UMin | Self::VMin => CurveEnd::Start,
            Self::UMax | Self::VMax => CurveEnd::End,
        }
    }

    /// Return `true` when this edge is a constant-U boundary (`UMin` or `UMax`).
    ///
    /// Example: `assert!(SurfaceEdgeSide::UMin.is_u_boundary());`
    pub fn is_u_boundary(self) -> bool {
        matches!(self, Self::UMin | Self::UMax)
    }

    /// Map a normalized edge parameter `s in [0.0, 1.0]` to surface `(u, v)` coordinates.
    ///
    /// Example: `let (u, v) = SurfaceEdgeSide::VMin.surface_uv(&patch, 0.5);`
    pub fn surface_uv(self, patch: &NurbsSurfacePatch, s: f64) -> (f64, f64) {
        let (u0, u1) = patch.u_domain();
        let (v0, v1) = patch.v_domain();
        let sc = s.clamp(0.0, 1.0);
        match self {
            Self::UMin => (u0, v0 + sc * (v1 - v0)),
            Self::UMax => (u1, v0 + sc * (v1 - v0)),
            Self::VMin => (u0 + sc * (u1 - u0), v0),
            Self::VMax => (u0 + sc * (u1 - u0), v1),
        }
    }
}

/// Local differential frame at a point along a `NurbsSurfacePatch` boundary edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EdgePointFrame {
    pub point: [f64; 3],
    pub edge_tangent: [f64; 3],
    pub outward_tangent: [f64; 3],
    pub normal: [f64; 3],
}

/// Measured worst-case geometric continuity across a junction between two surface edges.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SurfaceJunctionContinuity {
    /// Maximum 3D position gap along the shared edge in millimetres (`cm * 10`).
    pub position_gap_mm: f64,
    /// Maximum cross-boundary tangent angle deviation in degrees (`0.0..=180.0`).
    pub tangent_angle_deg: f64,
    /// Maximum surface normal angle deviation in degrees (`0.0..=90.0`).
    pub normal_angle_deg: f64,
    /// Maximum relative cross-boundary curvature deviation.
    pub curvature_relative_dev: f64,
    /// Maximum relative cross-boundary curvature-rate deviation.
    pub curvature_rate_relative_dev: f64,
}

impl SurfaceJunctionContinuity {
    /// Return `true` if the measured surface junction satisfies `order` within `tol`.
    ///
    /// Example: `assert!(report.satisfies(ContinuityOrder::G2Curvature, ClassAContinuityTolerances::default()));`
    pub fn satisfies(&self, order: ContinuityOrder, tol: ClassAContinuityTolerances) -> bool {
        let rank = continuity_rank(order);
        if !tol.passes_g0(self.position_gap_mm) {
            return false;
        }
        if rank >= 1
            && (!tol.passes_g1(self.tangent_angle_deg) || !tol.passes_g1(self.normal_angle_deg))
        {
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

/// Extract the exact clamped boundary curve along `side` as a `NurbsCurve3D` on `[0.0, 1.0]`.
///
/// Example: `let edge = extract_edge_curve(&patch, SurfaceEdgeSide::UMax)?;`
pub fn extract_edge_curve(
    patch: &NurbsSurfacePatch,
    side: SurfaceEdgeSide,
) -> Result<NurbsCurve3D, String> {
    let primary = extract_edge_curve_primary(patch, side, false)?;
    NurbsCurve3D::from_explicit(
        primary.degree,
        primary.control_points,
        primary.weights,
        primary.knots,
    )
}

/// Extract the boundary curve along `side` as a `NurbsCurve3d` normalized to `[0.0, 1.0]`.
pub(crate) fn extract_edge_curve_primary(
    patch: &NurbsSurfacePatch,
    side: SurfaceEdgeSide,
    flip: bool,
) -> Result<NurbsCurve3d, String> {
    let nu = patch.poles_u();
    let nv = patch.poles_v();
    let (degree, knots, control_points, weights) = match side {
        SurfaceEdgeSide::UMin => (
            patch.v_degree,
            patch.v_knots.clone(),
            patch.cv_grid[0].clone(),
            patch.weights.as_ref().map(|w| w[0].clone()),
        ),
        SurfaceEdgeSide::UMax => (
            patch.v_degree,
            patch.v_knots.clone(),
            patch.cv_grid[nu - 1].clone(),
            patch.weights.as_ref().map(|w| w[nu - 1].clone()),
        ),
        SurfaceEdgeSide::VMin => (
            patch.u_degree,
            patch.u_knots.clone(),
            (0..nu).map(|iu| patch.cv_grid[iu][0]).collect(),
            patch
                .weights
                .as_ref()
                .map(|w| (0..nu).map(|iu| w[iu][0]).collect()),
        ),
        SurfaceEdgeSide::VMax => (
            patch.u_degree,
            patch.u_knots.clone(),
            (0..nu).map(|iu| patch.cv_grid[iu][nv - 1]).collect(),
            patch
                .weights
                .as_ref()
                .map(|w| (0..nu).map(|iu| w[iu][nv - 1]).collect()),
        ),
    };
    let curve = NurbsCurve3d::new(degree, knots, control_points, weights)
        .map_err(|e| e.to_string())?
        .normalized_domain();
    Ok(if flip {
        reverse_curve_primary(&curve)
    } else {
        curve
    })
}

/// Extract the exact isoparametric cross-boundary `NurbsCurve3D` at normalized edge parameter `s`.
///
/// Fixing the edge parameter collapses a tensor-product NURBS patch into an exact 1D NURBS curve
/// whose analytical derivatives (`d1`, `d2`, `d3`) match the surface cross-boundary partials.
///
/// Example: `let iso = extract_isoparam_across(&patch, SurfaceEdgeSide::UMax, 0.5)?;`
pub fn extract_isoparam_across(
    patch: &NurbsSurfacePatch,
    side: SurfaceEdgeSide,
    s: f64,
) -> Result<NurbsCurve3D, String> {
    let nu = patch.poles_u();
    let nv = patch.poles_v();
    let (u0, u1) = patch.u_domain();
    let (v0, v1) = patch.v_domain();
    let sc = s.clamp(0.0, 1.0);

    if side.is_u_boundary() {
        let v = v0 + sc * (v1 - v0);
        let vspan = find_span(nv, patch.v_degree, v, &patch.v_knots);
        let bv = basis_functions(vspan, v, patch.v_degree, &patch.v_knots);
        let mut cvs = Vec::with_capacity(nu);
        let mut ws = Vec::with_capacity(nu);
        for iu in 0..nu {
            let mut num = [0.0; 3];
            let mut den = 0.0;
            for (b, &mb) in bv.iter().enumerate() {
                let iv = vspan - patch.v_degree + b;
                let w = patch.weights.as_ref().map_or(1.0, |wg| wg[iu][iv]);
                let c = mb * w;
                let p = patch.cv_grid[iu][iv];
                num[0] += c * p[0];
                num[1] += c * p[1];
                num[2] += c * p[2];
                den += c;
            }
            if den <= GEOM_EPS {
                return Err("degenerate rational weight on isoparametric U curve".into());
            }
            cvs.push([num[0] / den, num[1] / den, num[2] / den]);
            ws.push(den);
        }
        let weights = patch.weights.as_ref().map(|_| ws);
        NurbsCurve3D::from_explicit(patch.u_degree, cvs, weights, patch.u_knots.clone())
    } else {
        let u = u0 + sc * (u1 - u0);
        let uspan = find_span(nu, patch.u_degree, u, &patch.u_knots);
        let bu = basis_functions(uspan, u, patch.u_degree, &patch.u_knots);
        let mut cvs = Vec::with_capacity(nv);
        let mut ws = Vec::with_capacity(nv);
        for iv in 0..nv {
            let mut num = [0.0; 3];
            let mut den = 0.0;
            for (a, &na) in bu.iter().enumerate() {
                let iu = uspan - patch.u_degree + a;
                let w = patch.weights.as_ref().map_or(1.0, |wg| wg[iu][iv]);
                let c = na * w;
                let p = patch.cv_grid[iu][iv];
                num[0] += c * p[0];
                num[1] += c * p[1];
                num[2] += c * p[2];
                den += c;
            }
            if den <= GEOM_EPS {
                return Err("degenerate rational weight on isoparametric V curve".into());
            }
            cvs.push([num[0] / den, num[1] / den, num[2] / den]);
            ws.push(den);
        }
        let weights = patch.weights.as_ref().map(|_| ws);
        NurbsCurve3D::from_explicit(patch.v_degree, cvs, weights, patch.v_knots.clone())
    }
}

/// Evaluate position, unit edge tangent, unit outward cross-tangent, and unit surface normal
/// along `side` at normalized edge parameter `s in [0.0, 1.0]`.
///
/// Example: `let frame = eval_edge_frame(&patch, SurfaceEdgeSide::VMax, 0.5)?;`
pub fn eval_edge_frame(
    patch: &NurbsSurfacePatch,
    side: SurfaceEdgeSide,
    s: f64,
) -> Result<EdgePointFrame, String> {
    let (u, v) = side.surface_uv(patch, s);
    let point = patch.eval(u, v);
    let du = patch.du(u, v);
    let dv = patch.dv(u, v);
    let (edge_raw, out_raw) = match side {
        SurfaceEdgeSide::UMin => (dv, vec3::scale(du, -1.0)),
        SurfaceEdgeSide::UMax => (dv, du),
        SurfaceEdgeSide::VMin => (du, vec3::scale(dv, -1.0)),
        SurfaceEdgeSide::VMax => (du, dv),
    };
    let edge_tangent = vec3::normalize(edge_raw, GEOM_EPS)
        .ok_or_else(|| "degenerate edge tangent on surface boundary".to_string())?;
    let normal = patch
        .normal(u, v)
        .ok_or_else(|| "degenerate surface normal on boundary".to_string())?;
    let out_proj = vec3::sub(
        out_raw,
        vec3::scale(edge_tangent, vec3::dot(out_raw, edge_tangent)),
    );
    let outward_tangent = vec3::normalize(out_proj, GEOM_EPS)
        .or_else(|| vec3::normalize(out_raw, GEOM_EPS))
        .ok_or_else(|| "degenerate outward cross-tangent on surface boundary".to_string())?;
    Ok(EdgePointFrame {
        point,
        edge_tangent,
        outward_tangent,
        normal,
    })
}

/// Measure worst-case G0/G1/G2/G3 continuity across the boundary junction between
/// `(patch_a, side_a)` and `(patch_b, side_b)` over `samples + 1` uniform stations.
///
/// Example: `let rep = measure_surface_junction_continuity(&a, SurfaceEdgeSide::UMax, &blend, SurfaceEdgeSide::VMin, false, 16)?;`
pub fn measure_surface_junction_continuity(
    patch_a: &NurbsSurfacePatch,
    side_a: SurfaceEdgeSide,
    patch_b: &NurbsSurfacePatch,
    side_b: SurfaceEdgeSide,
    flip_b: bool,
    samples: usize,
) -> Result<SurfaceJunctionContinuity, String> {
    let n = samples.max(2);
    let end_a = side_a.curve_end();
    let end_b = side_b.curve_end();

    let mut max_pos = 0.0_f64;
    let mut max_tan = 0.0_f64;
    let mut max_norm = 0.0_f64;
    let mut max_curv = 0.0_f64;
    let mut max_rate = 0.0_f64;

    for i in 0..=n {
        let s_a = (i as f64) / (n as f64);
        let s_b = if flip_b { 1.0 - s_a } else { s_a };
        let iso_a = extract_isoparam_across(patch_a, side_a, s_a)?;
        let iso_b = extract_isoparam_across(patch_b, side_b, s_b)?;
        let m = measure_curve_junction_continuity(&iso_a, end_a, &iso_b, end_b);
        max_pos = max_pos.max(m.position_gap_mm);
        max_tan = max_tan.max(m.tangent_angle_deg);
        max_curv = max_curv.max(m.curvature_relative_dev);
        max_rate = max_rate.max(m.curvature_rate_relative_dev);

        let (ua, va) = side_a.surface_uv(patch_a, s_a);
        let (ub, vb) = side_b.surface_uv(patch_b, s_b);
        if let (Some(na), Some(nb)) = (patch_a.normal(ua, va), patch_b.normal(ub, vb)) {
            let dot = vec3::dot(na, nb).abs().clamp(0.0, 1.0);
            max_norm = max_norm.max(dot.acos().to_degrees());
        }
    }

    Ok(SurfaceJunctionContinuity {
        position_gap_mm: max_pos,
        tangent_angle_deg: max_tan,
        normal_angle_deg: max_norm,
        curvature_relative_dev: max_curv,
        curvature_rate_relative_dev: max_rate,
    })
}

pub(crate) fn continuity_rank(order: ContinuityOrder) -> usize {
    match order {
        ContinuityOrder::FreeBoundary | ContinuityOrder::G0Position => 0,
        ContinuityOrder::G1Tangent | ContinuityOrder::ImpliedTangent => 1,
        ContinuityOrder::G2Curvature | ContinuityOrder::ImpliedCurvature => 2,
        ContinuityOrder::G3CurvatureRate => 3,
    }
}

pub(crate) fn clamped_bezier_knots(degree: usize) -> Vec<f64> {
    let mut knots = vec![0.0; degree + 1];
    knots.extend(std::iter::repeat_n(1.0, degree + 1));
    knots
}

pub(crate) fn reverse_curve_primary(curve: &NurbsCurve3d) -> NurbsCurve3d {
    let (t0, t1) = curve.domain();
    let knots: Vec<f64> = curve.knots.iter().rev().map(|&k| t0 + t1 - k).collect();
    let control_points: Vec<[f64; 3]> = curve.control_points.iter().rev().copied().collect();
    let weights = curve
        .weights
        .as_ref()
        .map(|ws| ws.iter().rev().copied().collect());
    NurbsCurve3d {
        degree: curve.degree,
        knots,
        control_points,
        weights,
    }
}
