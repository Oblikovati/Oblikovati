// SPDX-License-Identifier: GPL-2.0-only
//! Automotive Draft/Pull Flange and Tube Flange NURBS surface builders
//! with exact length and draft-angle verification (Milestone M49 P1, #4252).

use super::super::{
    curves::NurbsCurve3D,
    primary_surfaces::{
        NurbsCurve3d, NurbsSurfacePatch,
        basis::{collocation_matrix, greville_abscissae, solve_linear_system},
        orthogonal_unit, skin_surface,
    },
};
use super::edge_eval::{
    SurfaceEdgeSide, clamped_bezier_knots, eval_edge_frame, extract_edge_curve_primary,
};
use crate::vec3;
use serde::{Deserialize, Serialize};
use std::f64::consts::{FRAC_PI_2, TAU};

const GEOM_EPS: f64 = 1e-12;
const CM_TO_MM: f64 = 10.0;

/// Reference direction mode for an automotive flange.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FlangeDirection {
    /// Explicit die-pull / draft vector in world coordinates.
    PullDirection([f64; 3]),
    /// Local unit normal of the base surface along the boundary edge.
    SurfaceNormal,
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

/// Numerical verification metrics for an automotive flange against its `FlangeSpec`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FlangeMetrics {
    pub max_edge_gap_mm: f64,
    pub max_length_error_cm: f64,
    pub max_draft_angle_error_deg: f64,
}

/// Specification for a circular tube flange swept around a 3D NURBS spine curve.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TubeFlangeSpec {
    pub spine: NurbsCurve3D,
    /// Tube cross-section radius in `cm` (must be finite and `> 0.0`).
    pub radius: f64,
    /// Starting azimuth angle around the rotation-minimizing frame in radians (default `0.0`).
    #[serde(default)]
    pub start_angle_rad: f64,
    /// Sweep angle in radians in `(0.0, 2*pi]` (default `2*pi` for a full tube).
    #[serde(default = "default_sweep_angle")]
    pub sweep_angle_rad: f64,
    /// Number of spine stations (`>= 2`, default `9`).
    #[serde(default = "default_tube_samples")]
    pub samples: usize,
}

fn default_sweep_angle() -> f64 {
    TAU
}

fn default_tube_samples() -> usize {
    9
}

impl TubeFlangeSpec {
    /// Build the exact rational NURBS tube flange surface.
    ///
    /// Example: `let tube = spec.build()?;`
    pub fn build(&self) -> Result<NurbsSurfacePatch, String> {
        build_tube_flange(self)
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
        let pull = resolve_pull_vector(spec, frame.normal)?;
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

/// Measure edge contact gap (mm), ruling length error (cm), and draft-angle error (deg)
/// of `flange` against `spec` across `samples + 1` stations.
///
/// Example: `let metrics = verify_flange_metrics(&flange, &spec, 12)?;`
pub fn verify_flange_metrics(
    flange: &NurbsSurfacePatch,
    spec: &FlangeSpec,
    samples: usize,
) -> Result<FlangeMetrics, String> {
    let n = samples.max(2);
    let (u0, u1) = flange.u_domain();
    let (v0, v1) = flange.v_domain();
    let expected_angle = spec.draft_angle_deg.abs();

    let mut max_gap_mm = 0.0_f64;
    let mut max_len_err = 0.0_f64;
    let mut max_ang_err = 0.0_f64;

    for i in 0..=n {
        let s = (i as f64) / (n as f64);
        let u = u0 + (u1 - u0) * s;
        let frame = eval_edge_frame(&spec.base_surface, spec.edge, s)?;
        let pull = resolve_pull_vector(spec, frame.normal)?;

        let p0 = flange.eval(u, v0);
        let p1 = flange.eval(u, v1);
        max_gap_mm = max_gap_mm.max(vec3::dist(p0, frame.point) * CM_TO_MM);

        let chord = vec3::sub(p1, p0);
        let len = vec3::norm(chord);
        max_len_err = max_len_err.max((len - spec.length).abs());
        if let Some(dir) = vec3::normalize(chord, GEOM_EPS) {
            let ang_deg = vec3::dot(dir, pull).clamp(-1.0, 1.0).acos().to_degrees();
            max_ang_err = max_ang_err.max((ang_deg - expected_angle).abs());
        }
    }

    Ok(FlangeMetrics {
        max_edge_gap_mm: max_gap_mm,
        max_length_error_cm: max_len_err,
        max_draft_angle_error_deg: max_ang_err,
    })
}

/// Build an exact rational NURBS circular tube flange swept along `spec.spine` with radius `spec.radius`.
///
/// Example: `let tube = build_tube_flange(&spec)?;`
pub fn build_tube_flange(spec: &TubeFlangeSpec) -> Result<NurbsSurfacePatch, String> {
    if !spec.radius.is_finite() || spec.radius <= GEOM_EPS {
        return Err(format!(
            "tube flange radius ({}) must be finite and > 0",
            spec.radius
        ));
    }
    if !spec.sweep_angle_rad.is_finite()
        || spec.sweep_angle_rad <= GEOM_EPS
        || spec.sweep_angle_rad > TAU + 1e-9
    {
        return Err(format!(
            "tube flange sweep_angle_rad ({}) must be in (0, 2*pi]",
            spec.sweep_angle_rad
        ));
    }
    let n = spec.samples.max(2);
    let (t0, t1) = spec.spine.domain();
    let ts: Vec<f64> = (0..n)
        .map(|i| t0 + (t1 - t0) * (i as f64) / ((n - 1) as f64))
        .collect();

    let t_start = spec
        .spine
        .unit_tangent(ts[0])
        .ok_or("degenerate tangent at tube spine start")?;
    let mut cur_t = t_start;
    let mut cur_u = orthogonal_unit(cur_t);
    let mut sections = Vec::with_capacity(n);

    for (idx, &t) in ts.iter().enumerate() {
        let center = spec.spine.eval(t);
        let tan = spec
            .spine
            .unit_tangent(t)
            .ok_or("degenerate tangent along tube spine")?;
        if idx > 0 {
            cur_u = parallel_transport(cur_u, cur_t, tan);
            cur_t = tan;
        }
        let cur_v = vec3::normalize(vec3::cross(cur_t, cur_u), GEOM_EPS)
            .ok_or("degenerate tube normal frame")?;
        let arc = rational_circle_arc_section(
            center,
            cur_u,
            cur_v,
            spec.radius,
            spec.start_angle_rad,
            spec.sweep_angle_rad.min(TAU),
        )?;
        sections.push(arc);
    }

    skin_surface(&sections).map_err(|e| e.to_string())
}

fn resolve_pull_vector(spec: &FlangeSpec, surface_normal: [f64; 3]) -> Result<[f64; 3], String> {
    let raw = match spec.direction {
        FlangeDirection::PullDirection(v) => v,
        FlangeDirection::SurfaceNormal => surface_normal,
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
    if let Some(unit) = vec3::normalize(proj, 1e-6) {
        return Ok(unit);
    }
    vec3::normalize(vec3::cross(pull, edge_tan), GEOM_EPS)
        .ok_or_else(|| "cannot resolve flange draft tilt vector".to_string())
}

fn parallel_transport(u_prev: [f64; 3], t_prev: [f64; 3], t_next: [f64; 3]) -> [f64; 3] {
    let axis = vec3::cross(t_prev, t_next);
    let sin_a = vec3::norm(axis);
    if sin_a < 1e-12 {
        return u_prev;
    }
    let k = vec3::scale(axis, 1.0 / sin_a);
    let cos_a = vec3::dot(t_prev, t_next).clamp(-1.0, 1.0);
    // Rodrigues rotation of u_prev around k by angle acos(cos_a).
    let term1 = vec3::scale(u_prev, cos_a);
    let term2 = vec3::scale(vec3::cross(k, u_prev), sin_a);
    let term3 = vec3::scale(k, vec3::dot(k, u_prev) * (1.0 - cos_a));
    let rot = vec3::add(vec3::add(term1, term2), term3);
    let ortho = vec3::sub(rot, vec3::scale(t_next, vec3::dot(rot, t_next)));
    vec3::normalize(ortho, GEOM_EPS).unwrap_or_else(|| orthogonal_unit(t_next))
}

fn rational_circle_arc_section(
    center: [f64; 3],
    u_axis: [f64; 3],
    v_axis: [f64; 3],
    radius: f64,
    start_angle: f64,
    sweep_angle: f64,
) -> Result<NurbsCurve3d, String> {
    let segs = ((sweep_angle / FRAC_PI_2).ceil() as usize).clamp(1, 4);
    let dtheta = sweep_angle / (segs as f64);
    let w_mid = (0.5 * dtheta).cos();

    let mut poles = Vec::with_capacity(2 * segs + 1);
    let mut weights = Vec::with_capacity(2 * segs + 1);
    let mut knots = vec![0.0; 3];

    let pt_at = |ang: f64, r: f64| {
        vec3::add(
            center,
            vec3::add(
                vec3::scale(u_axis, r * ang.cos()),
                vec3::scale(v_axis, r * ang.sin()),
            ),
        )
    };

    poles.push(pt_at(start_angle, radius));
    weights.push(1.0);
    for s in 0..segs {
        let a0 = start_angle + (s as f64) * dtheta;
        let a_mid = a0 + 0.5 * dtheta;
        let a1 = a0 + dtheta;
        poles.push(pt_at(a_mid, radius / w_mid));
        weights.push(w_mid);
        poles.push(pt_at(a1, radius));
        weights.push(1.0);
        let knot_val = ((s + 1) as f64) / (segs as f64);
        if s + 1 < segs {
            knots.push(knot_val);
            knots.push(knot_val);
        } else {
            knots.extend_from_slice(&[1.0, 1.0, 1.0]);
        }
    }

    NurbsCurve3d::new(2, knots, poles, Some(weights)).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::surfacing::primary_surfaces::primitive_plane;
    use std::f64::consts::PI;

    #[test]
    fn automotive_flange_matches_exact_length_and_draft_angle() {
        let base = primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 10.0, 5.0)
            .expect("base plane");
        let spec = FlangeSpec {
            base_surface: base,
            edge: SurfaceEdgeSide::VMax,
            direction: FlangeDirection::PullDirection([0.0, 0.0, 1.0]),
            draft_angle_deg: 12.5,
            length: 3.2,
            crown: 0.0,
            flip: false,
        };
        let flange = spec.build().expect("flange");
        let metrics = verify_flange_metrics(&flange, &spec, 12).expect("metrics");
        assert!(metrics.max_edge_gap_mm < 1e-6, "{metrics:?}");
        assert!(metrics.max_length_error_cm < 1e-6, "{metrics:?}");
        assert!(metrics.max_draft_angle_error_deg < 1e-6, "{metrics:?}");
    }

    #[test]
    fn surface_normal_flange_with_crown_and_flip_builds_cleanly() {
        let base = primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 8.0, 4.0)
            .expect("base plane");
        let spec = FlangeSpec {
            base_surface: base,
            edge: SurfaceEdgeSide::UMax,
            direction: FlangeDirection::SurfaceNormal,
            draft_angle_deg: 7.0,
            length: 2.5,
            crown: 0.25,
            flip: true,
        };
        let flange = spec.build().expect("crowned flange");
        assert_eq!(flange.v_degree, 2);
        let metrics = verify_flange_metrics(&flange, &spec, 8).expect("metrics");
        assert!(metrics.max_edge_gap_mm < 1e-6, "{metrics:?}");
        assert!(metrics.max_length_error_cm < 1e-6, "{metrics:?}");
        assert!(metrics.max_draft_angle_error_deg < 1e-6, "{metrics:?}");
    }

    #[test]
    fn tube_flange_maintains_constant_radius_along_curved_spine() {
        let spine = NurbsCurve3D::from_cvs(
            3,
            vec![
                [0.0, 0.0, 0.0],
                [3.0, 1.5, 0.5],
                [6.0, 1.5, 1.0],
                [9.0, 0.0, 1.5],
            ],
            None,
        )
        .expect("spine");
        let spec = TubeFlangeSpec {
            spine: spine.clone(),
            radius: 0.8,
            start_angle_rad: 0.0,
            sweep_angle_rad: PI,
            samples: 11,
        };
        let tube = spec.build().expect("tube flange");
        // Verify exact radius at mid-station along the spine.
        let center = spine.eval(0.5);
        for i in 0..=8 {
            let u = i as f64 / 8.0;
            let p = tube.eval(u, 0.5);
            let r = vec3::dist(p, center);
            assert!((r - 0.8).abs() < 1e-3, "tube radius {r} != 0.8 at u={u}");
        }
    }
}
