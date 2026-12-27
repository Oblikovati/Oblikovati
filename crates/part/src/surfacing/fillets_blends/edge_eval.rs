// SPDX-License-Identifier: GPL-2.0-only
//! Surface boundary edge extraction, exact isoparametric cross-section curves, and
//! Class-A cross-boundary continuity measurement (Milestone M49 P1, #4252).

use super::super::{
    blend_curve::CurveEnd,
    curves::NurbsCurve3D,
    primary_surfaces::{
        NurbsSurfacePatch,
        basis::{basis_functions, find_span},
    },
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

/// Extract the exact clamped boundary curve along `side` as a `NurbsCurve3D` on `[0.0, 1.0]`.
///
/// Example: `let edge = extract_edge_curve(&patch, SurfaceEdgeSide::UMax)?;`
pub fn extract_edge_curve(
    patch: &NurbsSurfacePatch,
    side: SurfaceEdgeSide,
) -> Result<NurbsCurve3D, String> {
    extract_edge_curve_primary(patch, side, false)
}

/// Extract the boundary curve along `side` as a `NurbsCurve3D` normalized to `[0.0, 1.0]`.
pub(crate) fn extract_edge_curve_primary(
    patch: &NurbsSurfacePatch,
    side: SurfaceEdgeSide,
    flip: bool,
) -> Result<NurbsCurve3D, String> {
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
    let curve =
        NurbsCurve3D::from_explicit(degree, control_points, weights, knots)?.normalized_domain();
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

pub(crate) fn clamped_bezier_knots(degree: usize) -> Vec<f64> {
    let mut knots = vec![0.0; degree + 1];
    knots.extend(std::iter::repeat_n(1.0, degree + 1));
    knots
}

pub(crate) fn reverse_curve_primary(curve: &NurbsCurve3D) -> NurbsCurve3D {
    let (t0, t1) = curve.domain();
    let knots: Vec<f64> = curve.knots.iter().rev().map(|&k| t0 + t1 - k).collect();
    let control_points: Vec<[f64; 3]> = curve.control_points.iter().rev().copied().collect();
    let weights = curve
        .weights
        .as_ref()
        .map(|ws| ws.iter().rev().copied().collect());
    NurbsCurve3D {
        degree: curve.degree,
        control_points,
        weights,
        knots,
        periodic: curve.periodic,
    }
}
