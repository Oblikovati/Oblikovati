// SPDX-License-Identifier: GPL-2.0-only
//! Class-A Freeform Surface Blend builder with independent G0-G3 cross-boundary continuity,
//! tangent/curvature scales, and optional continuity-preserving crown offset (Milestone M49 P1, #4252).

use super::super::{
    blend_curve::{BlendCurveSpec, BlendEndpointState, build_blend_curve},
    primary_surfaces::{
        NurbsSurfacePatch,
        basis::{collocation_matrix, greville_abscissae, solve_linear_system},
        make_curves_compatible,
    },
    tool_contract::ContinuityOrder,
};
use super::edge_eval::{
    SurfaceEdgeSide, clamped_bezier_knots, eval_edge_frame, extract_edge_curve_primary,
    extract_isoparam_across,
};
use crate::vec3;
use serde::{Deserialize, Serialize};

const GEOM_EPS: f64 = 1e-12;

/// Specification for a Class-A Freeform Surface Blend connecting two surface boundary edges.
///
/// The resulting patch is parameterized with `u in [0, 1]` along the boundary edges and
/// `v in [0, 1]` across the blend from `(surface_a, edge_a)` at `v = 0` to
/// `(surface_b, edge_b)` at `v = 1`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FreeformBlendSpec {
    pub surface_a: NurbsSurfacePatch,
    pub edge_a: SurfaceEdgeSide,
    pub surface_b: NurbsSurfacePatch,
    pub edge_b: SurfaceEdgeSide,
    /// Cross-boundary continuity order enforced along `edge_a` (`v = 0`).
    pub continuity_a: ContinuityOrder,
    /// Cross-boundary continuity order enforced along `edge_b` (`v = 1`).
    pub continuity_b: ContinuityOrder,
    /// Tangent/curvature magnitude scale at `edge_a` (must be finite and `> 0.0`).
    pub scale_a: f64,
    /// Tangent/curvature magnitude scale at `edge_b` (must be finite and `> 0.0`).
    pub scale_b: f64,
    /// Optional mid-span crown/bulge offset along the average surface normal (`cm`).
    /// Preserves analytical boundary continuity by elevating the cross-section degree by 1.
    #[serde(default)]
    pub crown: f64,
    /// Reverse `edge_b` parameterization so `u = 0..1` matches `edge_a`.
    #[serde(default)]
    pub flip_edge_b: bool,
}

impl FreeformBlendSpec {
    /// Build the Class-A freeform blend surface patch satisfying this specification.
    ///
    /// Example: `let blend = spec.build()?;`
    pub fn build(&self) -> Result<NurbsSurfacePatch, String> {
        build_freeform_blend(self)
    }
}

/// Build a Class-A single-span-in-V NURBS freeform blend patch connecting
/// `(spec.surface_a, spec.edge_a)` (`v = 0`) to `(spec.surface_b, spec.edge_b)` (`v = 1`).
///
/// Example: `let blend = build_freeform_blend(&spec)?;`
pub fn build_freeform_blend(spec: &FreeformBlendSpec) -> Result<NurbsSurfacePatch, String> {
    validate_blend_spec(spec)?;
    let ea = extract_edge_curve_primary(&spec.surface_a, spec.edge_a, false)?;
    let eb = extract_edge_curve_primary(&spec.surface_b, spec.edge_b, spec.flip_edge_b)?;
    let c0 = make_curves_compatible(&[ea, eb])
        .map_err(|e| e.to_string())?
        .swap_remove(0);
    let gu = greville_abscissae(c0.control_points.len(), c0.degree, &c0.knots);
    let crown = spec.crown.abs() > GEOM_EPS;
    let sec: Vec<_> = gu
        .iter()
        .map(|&u| build_blend_section_poles(spec, u, crown))
        .collect::<Result<_, _>>()?;
    let v_deg = sec[0].len() - 1;
    let cv = solve_blend_cv_grid(&gu, c0.degree, &c0.knots, &sec, v_deg + 1)?;
    let vk = clamped_bezier_knots(v_deg);
    NurbsSurfacePatch::new(c0.degree, v_deg, c0.knots, vk, cv, None).map_err(|e| e.to_string())
}

fn validate_blend_spec(spec: &FreeformBlendSpec) -> Result<(), String> {
    if !spec.scale_a.is_finite() || spec.scale_a <= GEOM_EPS {
        return Err(format!(
            "freeform blend scale_a ({}) must be finite and > 0",
            spec.scale_a
        ));
    }
    if !spec.scale_b.is_finite() || spec.scale_b <= GEOM_EPS {
        return Err(format!(
            "freeform blend scale_b ({}) must be finite and > 0",
            spec.scale_b
        ));
    }
    if !spec.crown.is_finite() {
        return Err("freeform blend crown offset must be finite".into());
    }
    Ok(())
}

fn build_blend_section_poles(
    spec: &FreeformBlendSpec,
    u: f64,
    crown: bool,
) -> Result<Vec<[f64; 3]>, String> {
    let u_b = if spec.flip_edge_b { 1.0 - u } else { u };
    let iso_a = extract_isoparam_across(&spec.surface_a, spec.edge_a, u)?;
    let iso_b = extract_isoparam_across(&spec.surface_b, spec.edge_b, u_b)?;
    let start = BlendEndpointState::from_curve_start(&iso_a, spec.edge_a.curve_end())?;
    let end = BlendEndpointState::from_curve_end(&iso_b, spec.edge_b.curve_end())?;
    let poles = build_blend_curve(&section_blend_spec(spec, start, end))?.control_points;
    if crown {
        apply_blend_crown(spec, u, u_b, &poles)
    } else {
        Ok(poles)
    }
}

fn section_blend_spec(
    spec: &FreeformBlendSpec,
    start: BlendEndpointState,
    end: BlendEndpointState,
) -> BlendCurveSpec {
    BlendCurveSpec {
        start,
        end,
        continuity_a: spec.continuity_a,
        continuity_b: spec.continuity_b,
        scale_a: spec.scale_a,
        scale_b: spec.scale_b,
    }
}

fn apply_blend_crown(
    spec: &FreeformBlendSpec,
    u: f64,
    u_b: f64,
    poles: &[[f64; 3]],
) -> Result<Vec<[f64; 3]>, String> {
    let mut elevated = elevate_bezier_once(poles);
    let deg = elevated.len() - 1;
    let mid = deg / 2;
    let crown_dir = average_edge_normal(spec, u, u_b)?;
    elevated[mid] = vec3::add(
        elevated[mid],
        vec3::scale(crown_dir, spec.crown / bernstein_half(deg, mid)),
    );
    Ok(elevated)
}

fn solve_blend_cv_grid(
    greville_u: &[f64],
    u_deg: usize,
    u_knots: &[f64],
    sections: &[Vec<[f64; 3]>],
    nv: usize,
) -> Result<Vec<Vec<[f64; 3]>>, String> {
    let nu = greville_u.len();
    let mat_u = collocation_matrix(greville_u, u_deg, u_knots);
    let mut cv_grid = vec![vec![[0.0; 3]; nv]; nu];
    for j in 0..nv {
        let rhs: Vec<[f64; 3]> = (0..nu).map(|i| sections[i][j]).collect();
        let solved = solve_linear_system(mat_u.clone(), rhs).map_err(|e| e.to_string())?;
        for i in 0..nu {
            cv_grid[i][j] = solved[i];
        }
    }
    Ok(cv_grid)
}

fn elevate_bezier_once(poles: &[[f64; 3]]) -> Vec<[f64; 3]> {
    let p = poles.len() - 1;
    let mut next = Vec::with_capacity(p + 2);
    next.push(poles[0]);
    for i in 1..=p {
        let alpha = (i as f64) / ((p + 1) as f64);
        next.push(vec3::add(
            vec3::scale(poles[i - 1], alpha),
            vec3::scale(poles[i], 1.0 - alpha),
        ));
    }
    next.push(poles[p]);
    next
}

fn bernstein_half(degree: usize, idx: usize) -> f64 {
    let mut binom = 1.0;
    let k = idx.min(degree - idx);
    for i in 0..k {
        binom *= (degree - i) as f64 / (i + 1) as f64;
    }
    binom * 0.5_f64.powi(degree as i32)
}

fn average_edge_normal(spec: &FreeformBlendSpec, u_a: f64, u_b: f64) -> Result<[f64; 3], String> {
    let fa = eval_edge_frame(&spec.surface_a, spec.edge_a, u_a)?;
    let fb = eval_edge_frame(&spec.surface_b, spec.edge_b, u_b)?;
    let nb = if vec3::dot(fa.normal, fb.normal) < 0.0 {
        vec3::scale(fb.normal, -1.0)
    } else {
        fb.normal
    };
    vec3::normalize(vec3::add(fa.normal, nb), GEOM_EPS)
        .ok_or_else(|| "cannot determine crown direction from opposing surface normals".to_string())
}

#[cfg(test)]
#[path = "freeform_blend_tests.rs"]
mod tests;
