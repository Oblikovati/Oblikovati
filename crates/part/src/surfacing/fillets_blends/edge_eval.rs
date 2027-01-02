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
    let (nu, nv) = (patch.poles_u(), patch.poles_v());
    let curve = match side {
        SurfaceEdgeSide::UMin => edge_u_row(patch, 0)?,
        SurfaceEdgeSide::UMax => edge_u_row(patch, nu - 1)?,
        SurfaceEdgeSide::VMin => edge_v_col(patch, 0)?,
        SurfaceEdgeSide::VMax => edge_v_col(patch, nv - 1)?,
    }
    .normalized_domain();
    Ok(if flip {
        reverse_curve_primary(&curve)
    } else {
        curve
    })
}

fn edge_u_row(patch: &NurbsSurfacePatch, iu: usize) -> Result<NurbsCurve3D, String> {
    let ws = patch.weights.as_ref().map(|w| w[iu].clone());
    NurbsCurve3D::from_explicit(
        patch.v_degree,
        patch.cv_grid[iu].clone(),
        ws,
        patch.v_knots.clone(),
    )
}

fn edge_v_col(patch: &NurbsSurfacePatch, iv: usize) -> Result<NurbsCurve3D, String> {
    let nu = patch.poles_u();
    let cvs = (0..nu).map(|iu| patch.cv_grid[iu][iv]).collect();
    let ws = patch
        .weights
        .as_ref()
        .map(|w| (0..nu).map(|iu| w[iu][iv]).collect());
    NurbsCurve3D::from_explicit(patch.u_degree, cvs, ws, patch.u_knots.clone())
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
    let sc = s.clamp(0.0, 1.0);
    if side.is_u_boundary() {
        let (v0, v1) = patch.v_domain();
        extract_iso_u_curve(patch, v0 + sc * (v1 - v0))
    } else {
        let (u0, u1) = patch.u_domain();
        extract_iso_v_curve(patch, u0 + sc * (u1 - u0))
    }
}

fn extract_iso_u_curve(patch: &NurbsSurfacePatch, v: f64) -> Result<NurbsCurve3D, String> {
    let vspan = find_span(patch.poles_v(), patch.v_degree, v, &patch.v_knots);
    let bv = basis_functions(vspan, v, patch.v_degree, &patch.v_knots);
    let (mut cvs, mut ws) = (
        Vec::with_capacity(patch.poles_u()),
        Vec::with_capacity(patch.poles_u()),
    );
    for iu in 0..patch.poles_u() {
        let (pt, den) =
            eval_rational_slice(patch, &bv, vspan - patch.v_degree, |iv| (iu, iv), "U")?;
        cvs.push(pt);
        ws.push(den);
    }
    NurbsCurve3D::from_explicit(
        patch.u_degree,
        cvs,
        patch.weights.as_ref().map(|_| ws),
        patch.u_knots.clone(),
    )
}

fn extract_iso_v_curve(patch: &NurbsSurfacePatch, u: f64) -> Result<NurbsCurve3D, String> {
    let uspan = find_span(patch.poles_u(), patch.u_degree, u, &patch.u_knots);
    let bu = basis_functions(uspan, u, patch.u_degree, &patch.u_knots);
    let (mut cvs, mut ws) = (
        Vec::with_capacity(patch.poles_v()),
        Vec::with_capacity(patch.poles_v()),
    );
    for iv in 0..patch.poles_v() {
        let (pt, den) =
            eval_rational_slice(patch, &bu, uspan - patch.u_degree, |iu| (iu, iv), "V")?;
        cvs.push(pt);
        ws.push(den);
    }
    NurbsCurve3D::from_explicit(
        patch.v_degree,
        cvs,
        patch.weights.as_ref().map(|_| ws),
        patch.v_knots.clone(),
    )
}

fn eval_rational_slice(
    patch: &NurbsSurfacePatch,
    basis: &[f64],
    base: usize,
    coord: impl Fn(usize) -> (usize, usize),
    axis: &str,
) -> Result<([f64; 3], f64), String> {
    let (mut num, mut den) = ([0.0; 3], 0.0);
    for (k, &b) in basis.iter().enumerate() {
        let (iu, iv) = coord(base + k);
        let c = b * patch.weights.as_ref().map_or(1.0, |wg| wg[iu][iv]);
        num = vec3::add(num, vec3::scale(patch.cv_grid[iu][iv], c));
        den += c;
    }
    if den <= GEOM_EPS {
        let msg = format!("degenerate rational weight on isoparametric {axis} curve");
        return Err(msg);
    }
    Ok((vec3::scale(num, 1.0 / den), den))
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
    let (edge_raw, out_raw) = raw_edge_tangents(side, patch.du(u, v), patch.dv(u, v));
    let edge_tangent =
        vec3::normalize(edge_raw, GEOM_EPS).ok_or("degenerate edge tangent on surface boundary")?;
    let normal = patch
        .normal(u, v)
        .ok_or("degenerate surface normal on boundary")?;
    let outward_tangent = orthogonal_outward_tangent(out_raw, edge_tangent)?;
    Ok(EdgePointFrame {
        point: patch.eval(u, v),
        edge_tangent,
        outward_tangent,
        normal,
    })
}

fn orthogonal_outward_tangent(out_raw: [f64; 3], edge_t: [f64; 3]) -> Result<[f64; 3], String> {
    let proj = vec3::sub(out_raw, vec3::scale(edge_t, vec3::dot(out_raw, edge_t)));
    vec3::normalize(proj, GEOM_EPS)
        .or_else(|| vec3::normalize(out_raw, GEOM_EPS))
        .ok_or_else(|| "degenerate outward cross-tangent on surface boundary".into())
}

fn raw_edge_tangents(side: SurfaceEdgeSide, du: [f64; 3], dv: [f64; 3]) -> ([f64; 3], [f64; 3]) {
    match side {
        SurfaceEdgeSide::UMin => (dv, vec3::scale(du, -1.0)),
        SurfaceEdgeSide::UMax => (dv, du),
        SurfaceEdgeSide::VMin => (du, vec3::scale(dv, -1.0)),
        SurfaceEdgeSide::VMax => (du, dv),
    }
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
