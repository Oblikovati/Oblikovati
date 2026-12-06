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

    let edge_a_curve = extract_edge_curve_primary(&spec.surface_a, spec.edge_a, false)?;
    let edge_b_curve = extract_edge_curve_primary(&spec.surface_b, spec.edge_b, spec.flip_edge_b)?;
    let compat =
        make_curves_compatible(&[edge_a_curve, edge_b_curve]).map_err(|e| e.to_string())?;
    let u_degree = compat[0].degree;
    let u_knots = compat[0].knots.clone();
    let nu = compat[0].control_points.len();
    let greville_u = greville_abscissae(nu, u_degree, &u_knots);

    let apply_crown = spec.crown.abs() > GEOM_EPS;
    let mut section_poles: Vec<Vec<[f64; 3]>> = Vec::with_capacity(nu);
    let mut v_degree = 0usize;

    for &u in &greville_u {
        let u_b = if spec.flip_edge_b { 1.0 - u } else { u };
        let iso_a = extract_isoparam_across(&spec.surface_a, spec.edge_a, u)?;
        let iso_b = extract_isoparam_across(&spec.surface_b, spec.edge_b, u_b)?;
        let start = BlendEndpointState::from_curve_start(&iso_a, spec.edge_a.curve_end())?;
        let end = BlendEndpointState::from_curve_end(&iso_b, spec.edge_b.curve_end())?;

        let blend_curve = build_blend_curve(&BlendCurveSpec {
            start,
            end,
            continuity_a: spec.continuity_a,
            continuity_b: spec.continuity_b,
            scale_a: spec.scale_a,
            scale_b: spec.scale_b,
        })?;

        let poles = if apply_crown {
            let mut elevated = elevate_bezier_once(&blend_curve.control_points);
            let deg = elevated.len() - 1;
            let mid = deg / 2;
            let basis_mid = bernstein_half(deg, mid);
            let crown_dir = average_edge_normal(spec, u, u_b)?;
            elevated[mid] = vec3::add(
                elevated[mid],
                vec3::scale(crown_dir, spec.crown / basis_mid),
            );
            v_degree = deg;
            elevated
        } else {
            v_degree = blend_curve.degree;
            blend_curve.control_points
        };
        section_poles.push(poles);
    }

    let nv = v_degree + 1;
    let mat_u = collocation_matrix(&greville_u, u_degree, &u_knots);
    let mut cv_grid = vec![vec![[0.0; 3]; nv]; nu];

    for j in 0..nv {
        let rhs: Vec<[f64; 3]> = (0..nu).map(|i| section_poles[i][j]).collect();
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
mod tests {
    use super::*;
    use crate::surfacing::fillets_blends::edge_eval::measure_surface_junction_continuity;
    use crate::surfacing::tool_contract::ClassAContinuityTolerances;

    fn curved_panel(x_offset: f64, z_sign: f64) -> NurbsSurfacePatch {
        // Bicubic Bezier patch with smooth curvature along both U (cross) and V (edge).
        let mut grid = vec![vec![[0.0; 3]; 4]; 4];
        for (iu, row) in grid.iter_mut().enumerate() {
            let s = iu as f64 / 3.0;
            let x = x_offset + 4.0 * s;
            let camber_x = z_sign * 0.6 * (s - 0.5) * (s - 0.5);
            for (iv, pt) in row.iter_mut().enumerate() {
                let t = iv as f64 / 3.0;
                let y = 8.0 * t;
                let camber_y = 0.4 * (t - 0.5) * (t - 0.5);
                *pt = [x, y, camber_x + camber_y];
            }
        }
        let knots = clamped_bezier_knots(3);
        NurbsSurfacePatch::new(3, 3, knots.clone(), knots, grid, None).expect("curved panel")
    }

    #[test]
    fn freeform_blend_satisfies_g0_g1_g2_g3_within_class_a_tolerances() {
        let surf_a = curved_panel(-7.0, 1.0);
        let surf_b = curved_panel(3.0, -1.0);
        let strict_tol = ClassAContinuityTolerances {
            position_mm: 1e-4,
            tangent_deg: 0.05,
            curvature_ratio: 0.01,
            curvature_rate_ratio: 0.02,
        };

        for (order, expected_v_deg) in [
            (ContinuityOrder::G0Position, 1),
            (ContinuityOrder::G1Tangent, 3),
            (ContinuityOrder::G2Curvature, 5),
            (ContinuityOrder::G3CurvatureRate, 7),
        ] {
            let spec = FreeformBlendSpec {
                surface_a: surf_a.clone(),
                edge_a: SurfaceEdgeSide::UMax,
                surface_b: surf_b.clone(),
                edge_b: SurfaceEdgeSide::UMin,
                continuity_a: order,
                continuity_b: order,
                scale_a: 1.0,
                scale_b: 1.0,
                crown: 0.0,
                flip_edge_b: false,
            };
            let blend = spec.build().expect("freeform blend");
            assert_eq!(blend.v_degree, expected_v_deg);

            let ja = measure_surface_junction_continuity(
                &surf_a,
                SurfaceEdgeSide::UMax,
                &blend,
                SurfaceEdgeSide::VMin,
                false,
                12,
            )
            .expect("ja");
            let jb = measure_surface_junction_continuity(
                &blend,
                SurfaceEdgeSide::VMax,
                &surf_b,
                SurfaceEdgeSide::UMin,
                false,
                12,
            )
            .expect("jb");
            assert!(
                ja.satisfies(order, strict_tol),
                "edge_a failed {order:?}: {ja:?}"
            );
            assert!(
                jb.satisfies(order, strict_tol),
                "edge_b failed {order:?}: {jb:?}"
            );
        }
    }

    #[test]
    fn freeform_blend_crown_preserves_g2_continuity_and_shifts_midpoint() {
        let surf_a = curved_panel(-7.0, 1.0);
        let surf_b = curved_panel(3.0, 1.0);
        let base_spec = FreeformBlendSpec {
            surface_a: surf_a.clone(),
            edge_a: SurfaceEdgeSide::UMax,
            surface_b: surf_b.clone(),
            edge_b: SurfaceEdgeSide::UMin,
            continuity_a: ContinuityOrder::G2Curvature,
            continuity_b: ContinuityOrder::G2Curvature,
            scale_a: 1.0,
            scale_b: 1.0,
            crown: 0.0,
            flip_edge_b: false,
        };
        let flat = base_spec.build().expect("flat g2 blend");
        let mut crowned_spec = base_spec;
        crowned_spec.crown = 0.75;
        let crowned = crowned_spec.build().expect("crowned g2 blend");
        assert_eq!(crowned.v_degree, 6);

        let mid_shift = vec3::dist(flat.eval(0.5, 0.5), crowned.eval(0.5, 0.5));
        assert!(
            (mid_shift - 0.75).abs() < 0.02,
            "expected ~0.75 cm crown shift, got {mid_shift}"
        );

        let tol = ClassAContinuityTolerances::default();
        let ja = measure_surface_junction_continuity(
            &surf_a,
            SurfaceEdgeSide::UMax,
            &crowned,
            SurfaceEdgeSide::VMin,
            false,
            10,
        )
        .expect("ja");
        let jb = measure_surface_junction_continuity(
            &crowned,
            SurfaceEdgeSide::VMax,
            &surf_b,
            SurfaceEdgeSide::UMin,
            false,
            10,
        )
        .expect("jb");
        assert!(ja.satisfies(ContinuityOrder::G2Curvature, tol), "{ja:?}");
        assert!(jb.satisfies(ContinuityOrder::G2Curvature, tol), "{jb:?}");
    }
}
