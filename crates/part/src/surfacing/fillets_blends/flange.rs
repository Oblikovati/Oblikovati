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

    let edge_curve = extract_edge_curve_primary(&spec.base_surface, spec.edge, false)?;
    let u_degree = edge_curve.degree;
    let u_knots = edge_curve.knots.clone();
    let nu = edge_curve.control_points.len();
    let greville_u = greville_abscissae(nu, u_degree, &u_knots);

    let theta = spec.draft_angle_deg.to_radians();
    let (sin_t, cos_t) = theta.sin_cos();
    let has_crown = spec.crown.abs() > GEOM_EPS;
    let v_degree = if has_crown { 2 } else { 1 };
    let nv = v_degree + 1;

    let mut sections: Vec<Vec<[f64; 3]>> = Vec::with_capacity(nu);
    for &u in &greville_u {
        let frame = eval_edge_frame(&spec.base_surface, spec.edge, u)?;
        let pull = resolve_pull_vector(spec, &frame)?;
        let tilt = resolve_tilt_vector(pull, frame.outward_tangent, frame.edge_tangent)?;
        let ruling = vec3::normalize(
            vec3::add(vec3::scale(pull, cos_t), vec3::scale(tilt, sin_t)),
            GEOM_EPS,
        )
        .ok_or("degenerate flange ruling direction")?;

        let p0 = frame.point;
        let p1 = vec3::add(p0, vec3::scale(ruling, spec.length));
        if has_crown {
            let n_flange = vec3::normalize(vec3::cross(frame.edge_tangent, ruling), GEOM_EPS)
                .unwrap_or(frame.normal);
            let mid = vec3::add(
                vec3::scale(vec3::add(p0, p1), 0.5),
                vec3::scale(n_flange, 2.0 * spec.crown),
            );
            sections.push(vec![p0, mid, p1]);
        } else {
            sections.push(vec![p0, p1]);
        }
    }

    let mat_u = collocation_matrix(&greville_u, u_degree, &u_knots);
    let mut cv_grid = vec![vec![[0.0; 3]; nv]; nu];
    for j in 0..nv {
        let rhs: Vec<[f64; 3]> = (0..nu).map(|i| sections[i][j]).collect();
        let solved = solve_linear_system(mat_u.clone(), rhs).map_err(|e| e.to_string())?;
        for i in 0..nu {
            cv_grid[i][j] = solved[i];
        }
    }

    NurbsSurfacePatch::new(
        u_degree,
        v_degree,
        u_knots,
        clamped_bezier_knots(v_degree),
        cv_grid,
        None,
    )
    .map_err(|e| e.to_string())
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
