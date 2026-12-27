// SPDX-License-Identifier: GPL-2.0-only
//! Automotive Draft/Pull Flange and Tube Flange NURBS surface builders
//! with exact length and draft-angle verification (Milestone M49 P1, #4252).

use super::super::primary_surfaces::{
    NurbsSurfacePatch,
    basis::{collocation_matrix, greville_abscissae, solve_linear_system},
};
use super::edge_eval::{
    EdgePointFrame, SurfaceEdgeSide, clamped_bezier_knots, eval_edge_frame,
    extract_edge_curve_primary,
};
use crate::vec3;
use serde::{Deserialize, Serialize};

const GEOM_EPS: f64 = 1e-12;

/// Reference direction mode for an automotive flange.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FlangeDirection {
    /// Explicit die-pull / draft vector in world coordinates.
    PullDirection([f64; 3]),
    /// Local unit normal of the base surface along the boundary edge.
    SurfaceNormal,
    /// Continuation of the base surface across the boundary edge.
    SurfaceTangent,
}

/// Specification for an automotive flange along a surface boundary edge.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FlangeSpec {
    pub base_surface: NurbsSurfacePatch,
    pub edge: SurfaceEdgeSide,
    pub direction: FlangeDirection,
    /// Draft angle in degrees tilted away from the reference direction (`-85.0..=85.0`).
    pub draft_angle_deg: f64,
    /// Flange ruling length in `cm` (must be finite and `> 0.0`).
    pub length: f64,
    /// Optional mid-length camber/crown offset in `cm` (default `0.0`).
    #[serde(default)]
    pub crown: f64,
    /// Flip the reference pull/normal direction.
    #[serde(default)]
    pub flip: bool,
}

impl FlangeSpec {
    /// Build the automotive flange NURBS surface patch.
    ///
    /// Example: `let flange = spec.build()?;`
    pub fn build(&self) -> Result<NurbsSurfacePatch, String> {
        build_flange(self)
    }
}

/// Build an automotive draft/pull flange NURBS surface along `(spec.base_surface, spec.edge)`.
///
/// `u in [0, 1]` follows the base boundary edge and `v in [0, 1]` runs across the flange width.
///
/// Example: `let flange = build_flange(&spec)?;`
pub fn build_flange(spec: &FlangeSpec) -> Result<NurbsSurfacePatch, String> {
    validate_flange_spec(spec)?;
    let edge = extract_edge_curve_primary(&spec.base_surface, spec.edge, false)?;
    let gu = greville_abscissae(edge.control_points.len(), edge.degree, &edge.knots);
    let has_crown = spec.crown.abs() > GEOM_EPS;
    let v_deg = usize::from(has_crown) + 1;
    let trig = spec.draft_angle_deg.to_radians().sin_cos();
    let sections: Vec<_> = gu
        .iter()
        .map(|&u| build_flange_section(spec, u, trig, has_crown))
        .collect::<Result<_, _>>()?;
    let cv = solve_flange_cv_grid(&gu, edge.degree, &edge.knots, &sections, v_deg + 1)?;
    let vk = clamped_bezier_knots(v_deg);
    NurbsSurfacePatch::new(edge.degree, v_deg, edge.knots, vk, cv, None).map_err(|e| e.to_string())
}

fn validate_flange_spec(spec: &FlangeSpec) -> Result<(), String> {
    if !spec.length.is_finite() || spec.length <= GEOM_EPS {
        return Err(format!(
            "flange length ({}) must be finite and > 0",
            spec.length
        ));
    }
    if !spec.draft_angle_deg.is_finite() || spec.draft_angle_deg.abs() > 85.0 {
        return Err(format!(
            "flange draft_angle_deg ({}) must be finite and within [-85, 85]",
            spec.draft_angle_deg
        ));
    }
    if !spec.crown.is_finite() {
        return Err("flange crown must be finite".into());
    }
    Ok(())
}

fn build_flange_section(
    spec: &FlangeSpec,
    u: f64,
    (sin_t, cos_t): (f64, f64),
    has_crown: bool,
) -> Result<Vec<[f64; 3]>, String> {
    let frame = eval_edge_frame(&spec.base_surface, spec.edge, u)?;
    let pull = resolve_pull_vector(spec, &frame)?;
    let tilt = resolve_tilt_vector(pull, frame.outward_tangent, frame.edge_tangent)?;
    let raw = vec3::add(vec3::scale(pull, cos_t), vec3::scale(tilt, sin_t));
    let ruling = vec3::normalize(raw, GEOM_EPS).ok_or("degenerate flange ruling direction")?;
    let f = (frame.point, frame.edge_tangent, frame.normal);
    Ok(flange_section_poles(
        f,
        ruling,
        spec.length,
        has_crown.then_some(spec.crown),
    ))
}

fn flange_section_poles(
    (p0, edge_tan, normal): ([f64; 3], [f64; 3], [f64; 3]),
    ruling: [f64; 3],
    length: f64,
    crown: Option<f64>,
) -> Vec<[f64; 3]> {
    let p1 = vec3::add(p0, vec3::scale(ruling, length));
    let Some(c) = crown else {
        return vec![p0, p1];
    };
    let nf = vec3::normalize(vec3::cross(edge_tan, ruling), GEOM_EPS).unwrap_or(normal);
    let mid = vec3::add(vec3::lerp(p0, p1, 0.5), vec3::scale(nf, 2.0 * c));
    vec![p0, mid, p1]
}

fn solve_flange_cv_grid(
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

fn resolve_pull_vector(spec: &FlangeSpec, frame: &EdgePointFrame) -> Result<[f64; 3], String> {
    let raw = match spec.direction {
        FlangeDirection::PullDirection(v) => v,
        FlangeDirection::SurfaceNormal => frame.normal,
        FlangeDirection::SurfaceTangent => frame.outward_tangent,
    };
    let unit = vec3::normalize(raw, GEOM_EPS)
        .ok_or_else(|| "flange pull/normal direction must be non-zero".to_string())?;
    Ok(if spec.flip {
        vec3::scale(unit, -1.0)
    } else {
        unit
    })
}

fn resolve_tilt_vector(
    pull: [f64; 3],
    outward: [f64; 3],
    edge_tan: [f64; 3],
) -> Result<[f64; 3], String> {
    let proj = vec3::sub(outward, vec3::scale(pull, vec3::dot(outward, pull)));
    if let Some(unit) = vec3::normalize(proj, crate::tolerances::GEOMETRIC_COINCIDENCE_TOL) {
        return Ok(unit);
    }
    vec3::normalize(vec3::cross(pull, edge_tan), GEOM_EPS)
        .ok_or_else(|| "cannot resolve flange draft tilt vector".to_string())
}

#[cfg(test)]
#[path = "flange_tests.rs"]
mod tests;
