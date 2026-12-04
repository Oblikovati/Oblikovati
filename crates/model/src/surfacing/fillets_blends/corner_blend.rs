// SPDX-License-Identifier: GPL-2.0-only
//! 3-sided (degenerate-apex) and 4-sided (bicubic Coons-Hermite) Class-A Corner Blend
//! builders with corner closure and G1 boundary alignment verification (Milestone M49 P1, #4252).

use super::super::{
    primary_surfaces::{
        NurbsCurve3d, NurbsSurfacePatch,
        basis::{collocation_matrix, elevate_degree_4d, greville_abscissae, solve_linear_system},
        make_curves_compatible,
    },
    tool_contract::ClassAContinuityTolerances,
};
use super::edge_eval::{
    SurfaceEdgeSide, clamped_bezier_knots, eval_edge_frame, extract_edge_curve_primary,
};
use crate::vec3;
use serde::{Deserialize, Serialize};

const GEOM_EPS: f64 = 1e-12;
const CM_TO_MM: f64 = 10.0;

/// One adjacent surface boundary bordering a 3-sided or 4-sided corner blend gap.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CornerBoundary {
    pub surface: NurbsSurfacePatch,
    pub side: SurfaceEdgeSide,
    /// Reverse parameter direction along this edge so corners meet head-to-tail.
    #[serde(default)]
    pub flip: bool,
    /// Cross-boundary tangent magnitude scale (default `1.0`, must be `> 0.0`).
    #[serde(default = "default_tangent_scale")]
    pub tangent_scale: f64,
}

fn default_tangent_scale() -> f64 {
    1.0
}

fn default_corner_tol() -> f64 {
    1e-3
}

/// Specification for a 4-sided G1-aligned corner blend patch.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CornerBlend4Spec {
    /// Bottom boundary (`v = 0`, `u: 0 -> 1`, corner `(0,0)` to `(1,0)`).
    pub v_min_edge: CornerBoundary,
    /// Top boundary (`v = 1`, `u: 0 -> 1`, corner `(0,1)` to `(1,1)`).
    pub v_max_edge: CornerBoundary,
    /// Left boundary (`u = 0`, `v: 0 -> 1`, corner `(0,0)` to `(0,1)`).
    pub u_min_edge: CornerBoundary,
    /// Right boundary (`u = 1`, `v: 0 -> 1`, corner `(1,0)` to `(1,1)`).
    pub u_max_edge: CornerBoundary,
    /// Maximum allowed 3D corner gap in `cm` (default `1e-3` cm = `0.01` mm).
    #[serde(default = "default_corner_tol")]
    pub corner_tolerance: f64,
}

impl CornerBlend4Spec {
    /// Build the 4-sided G1-aligned corner blend patch.
    ///
    /// Example: `let corner = spec.build()?;`
    pub fn build(&self) -> Result<NurbsSurfacePatch, String> {
        build_corner_blend_4(self)
    }
}

/// Specification for a 3-sided corner blend patch with degenerate apex at `v = 1`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CornerBlend3Spec {
    /// Base boundary (`v = 0`, `u: 0 -> 1`, corner `P0` to `P1`).
    pub edge_a: CornerBoundary,
    /// Right boundary (`u = 1`, `v: 0 -> 1`, corner `P1` to apex `P2`).
    pub edge_b: CornerBoundary,
    /// Left boundary (`u = 0`, `v: 0 -> 1`, corner `P0` to apex `P2`).
    pub edge_c: CornerBoundary,
    /// Maximum allowed 3D corner gap in `cm` (default `1e-3` cm = `0.01` mm).
    #[serde(default = "default_corner_tol")]
    pub corner_tolerance: f64,
}

impl CornerBlend3Spec {
    /// Build the 3-sided corner blend patch.
    ///
    /// Example: `let corner = spec.build()?;`
    pub fn build(&self) -> Result<NurbsSurfacePatch, String> {
        build_corner_blend_3(self)
    }
}

/// Corner closure and boundary G1 alignment metrics for a corner blend patch.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CornerBlendReport {
    pub max_boundary_gap_mm: f64,
    pub max_normal_angle_deg: f64,
}

impl CornerBlendReport {
    /// Return `true` if all corner boundaries satisfy G0 position and G1 normal alignment.
    ///
    /// Example: `assert!(report.satisfies_g1(ClassAContinuityTolerances::default()));`
    pub fn satisfies_g1(&self, tol: ClassAContinuityTolerances) -> bool {
        tol.passes_g0(self.max_boundary_gap_mm) && tol.passes_g1(self.max_normal_angle_deg)
    }
}

/// Build a 4-sided G1-aligned bicubic Coons-Hermite corner blend patch.
///
/// Example: `let patch = build_corner_blend_4(&spec)?;`
pub fn build_corner_blend_4(spec: &CornerBlend4Spec) -> Result<NurbsSurfacePatch, String> {
    for (label, b) in [
        ("v_min_edge", &spec.v_min_edge),
        ("v_max_edge", &spec.v_max_edge),
        ("u_min_edge", &spec.u_min_edge),
        ("u_max_edge", &spec.u_max_edge),
    ] {
        if !b.tangent_scale.is_finite() || b.tangent_scale <= GEOM_EPS {
            return Err(format!("{label}.tangent_scale must be finite and > 0"));
        }
    }

    let c0_raw = extract_edge_curve_primary(
        &spec.v_min_edge.surface,
        spec.v_min_edge.side,
        spec.v_min_edge.flip,
    )?;
    let c1_raw = extract_edge_curve_primary(
        &spec.v_max_edge.surface,
        spec.v_max_edge.side,
        spec.v_max_edge.flip,
    )?;
    let d0_raw = extract_edge_curve_primary(
        &spec.u_min_edge.surface,
        spec.u_min_edge.side,
        spec.u_min_edge.flip,
    )?;
    let d1_raw = extract_edge_curve_primary(
        &spec.u_max_edge.surface,
        spec.u_max_edge.side,
        spec.u_max_edge.flip,
    )?;

    check_corner(
        "(u=0,v=0)",
        c0_raw.eval(0.0),
        d0_raw.eval(0.0),
        spec.corner_tolerance,
    )?;
    check_corner(
        "(u=1,v=0)",
        c0_raw.eval(1.0),
        d1_raw.eval(0.0),
        spec.corner_tolerance,
    )?;
    check_corner(
        "(u=0,v=1)",
        c1_raw.eval(0.0),
        d0_raw.eval(1.0),
        spec.corner_tolerance,
    )?;
    check_corner(
        "(u=1,v=1)",
        c1_raw.eval(1.0),
        d1_raw.eval(1.0),
        spec.corner_tolerance,
    )?;

    let u_compat =
        make_curves_compatible(&[elevate_min_cubic(&c0_raw), elevate_min_cubic(&c1_raw)])
            .map_err(|e| e.to_string())?;
    let v_compat =
        make_curves_compatible(&[elevate_min_cubic(&d0_raw), elevate_min_cubic(&d1_raw)])
            .map_err(|e| e.to_string())?;
    let (c0, c1) = (&u_compat[0], &u_compat[1]);
    let (d0, d1) = (&v_compat[0], &v_compat[1]);

    let u_deg = c0.degree;
    let v_deg = d0.degree;
    let u_knots = c0.knots.clone();
    let v_knots = d0.knots.clone();
    let nu = c0.control_points.len();
    let nv = d0.control_points.len();
    let xi = greville_abscissae(nu, u_deg, &u_knots);
    let eta = greville_abscissae(nv, v_deg, &v_knots);

    let d0_len0 = vec3::norm(d0.derivative(0.0)).max(GEOM_EPS);
    let d1_len0 = vec3::norm(d1.derivative(0.0)).max(GEOM_EPS);
    let d0_len1 = vec3::norm(d0.derivative(1.0)).max(GEOM_EPS);
    let d1_len1 = vec3::norm(d1.derivative(1.0)).max(GEOM_EPS);
    let c0_len0 = vec3::norm(c0.derivative(0.0)).max(GEOM_EPS);
    let c1_len0 = vec3::norm(c1.derivative(0.0)).max(GEOM_EPS);
    let c0_len1 = vec3::norm(c0.derivative(1.0)).max(GEOM_EPS);
    let c1_len1 = vec3::norm(c1.derivative(1.0)).max(GEOM_EPS);

    let g0 = |u: f64| cross_tan(&spec.v_min_edge, u, d0_len0, d1_len0, 1.0);
    let g1 = |u: f64| cross_tan(&spec.v_max_edge, u, d0_len1, d1_len1, -1.0);
    let f0 = |v: f64| cross_tan(&spec.u_min_edge, v, c0_len0, c1_len0, 1.0);
    let f1 = |v: f64| cross_tan(&spec.u_max_edge, v, c0_len1, c1_len1, -1.0);

    let p00 = c0.eval(0.0);
    let p10 = c0.eval(1.0);
    let p01 = c1.eval(0.0);
    let p11 = c1.eval(1.0);
    let pu00 = f0(0.0)?;
    let pu10 = f1(0.0)?;
    let pu01 = f0(1.0)?;
    let pu11 = f1(1.0)?;
    let pv00 = g0(0.0)?;
    let pv10 = g0(1.0)?;
    let pv01 = g1(0.0)?;
    let pv11 = g1(1.0)?;

    let mut samples = vec![vec![[0.0; 3]; nv]; nu];
    for (i, &u) in xi.iter().enumerate() {
        let cu0 = c0.eval(u);
        let cu1 = c1.eval(u);
        let gu0 = g0(u)?;
        let gu1 = g1(u)?;
        let hu = hermite_basis(u);
        for (j, &v) in eta.iter().enumerate() {
            let dv0 = d0.eval(v);
            let dv1 = d1.eval(v);
            let fv0 = f0(v)?;
            let fv1 = f1(v)?;
            let hv = hermite_basis(v);

            let loft_v = hermite_eval(hv, cu0, cu1, gu0, gu1);
            let loft_u = hermite_eval(hu, dv0, dv1, fv0, fv1);
            let t_u0 = hermite_eval(hu, p00, p10, pu00, pu10);
            let t_u1 = hermite_eval(hu, p01, p11, pu01, pu11);
            let t_v0 = hermite_eval(hu, pv00, pv10, [0.0; 3], [0.0; 3]);
            let t_v1 = hermite_eval(hu, pv01, pv11, [0.0; 3], [0.0; 3]);
            let tensor = hermite_eval(hv, t_u0, t_u1, t_v0, t_v1);

            samples[i][j] = vec3::sub(vec3::add(loft_v, loft_u), tensor);
        }
    }

    let mat_u = collocation_matrix(&xi, u_deg, &u_knots);
    let mat_v = collocation_matrix(&eta, v_deg, &v_knots);
    let mut temp = vec![vec![[0.0; 3]; nv]; nu];
    for j in 0..nv {
        let rhs: Vec<[f64; 3]> = (0..nu).map(|i| samples[i][j]).collect();
        let solved = solve_linear_system(mat_u.clone(), rhs).map_err(|e| e.to_string())?;
        for i in 0..nu {
            temp[i][j] = solved[i];
        }
    }
    let mut cv_grid = vec![vec![[0.0; 3]; nv]; nu];
    for i in 0..nu {
        cv_grid[i] =
            solve_linear_system(mat_v.clone(), temp[i].clone()).map_err(|e| e.to_string())?;
    }

    NurbsSurfacePatch::new(u_deg, v_deg, u_knots, v_knots, cv_grid, None).map_err(|e| e.to_string())
}

/// Build a 3-sided G1-aligned corner blend patch with a degenerate apex along `v = 1`.
///
/// Example: `let patch = build_corner_blend_3(&spec)?;`
pub fn build_corner_blend_3(spec: &CornerBlend3Spec) -> Result<NurbsSurfacePatch, String> {
    let ca = extract_edge_curve_primary(&spec.edge_a.surface, spec.edge_a.side, spec.edge_a.flip)?;
    let cb = extract_edge_curve_primary(&spec.edge_b.surface, spec.edge_b.side, spec.edge_b.flip)?;
    let cc = extract_edge_curve_primary(&spec.edge_c.surface, spec.edge_c.side, spec.edge_c.flip)?;

    check_corner(
        "P0 (edge_a.start vs edge_c.start)",
        ca.eval(0.0),
        cc.eval(0.0),
        spec.corner_tolerance,
    )?;
    check_corner(
        "P1 (edge_a.end vs edge_b.start)",
        ca.eval(1.0),
        cb.eval(0.0),
        spec.corner_tolerance,
    )?;
    check_corner(
        "P2 (edge_b.end vs edge_c.end)",
        cb.eval(1.0),
        cc.eval(1.0),
        spec.corner_tolerance,
    )?;

    let poles_a = fit_cubic_bezier(&ca)?;
    let poles_b = fit_cubic_bezier(&cb)?;
    let poles_c = fit_cubic_bezier(&cc)?;
    let apex = vec3::scale(vec3::add(poles_b[3], poles_c[3]), 0.5);

    let mut grid = vec![vec![[0.0; 3]; 4]; 4];
    for iu in 0..4 {
        grid[iu][0] = poles_a[iu];
        grid[iu][3] = apex;
    }
    grid[0][..4].copy_from_slice(&poles_c);
    grid[3][..4].copy_from_slice(&poles_b);
    grid[0][3] = apex;
    grid[3][3] = apex;

    // Upper interior poles lie in the apex tangent plane span(B[0][2]-apex, B[3][2]-apex).
    grid[1][2] = vec3::lerp(grid[0][2], grid[3][2], 1.0 / 3.0);
    grid[2][2] = vec3::lerp(grid[0][2], grid[3][2], 2.0 / 3.0);

    // Lower interior poles satisfy G1 with edge_a + edge_c (for B[1][1]) and edge_a + edge_b (for B[2][1]).
    let fa_1 = boundary_frame(&spec.edge_a, 1.0 / 3.0)?;
    let fa_2 = boundary_frame(&spec.edge_a, 2.0 / 3.0)?;
    let fc_1 = boundary_frame(&spec.edge_c, 1.0 / 3.0)?;
    let fb_1 = boundary_frame(&spec.edge_b, 1.0 / 3.0)?;

    let len_c = vec3::dist(grid[0][0], grid[0][1]);
    let len_b = vec3::dist(grid[3][0], grid[3][1]);
    let len_a0 = vec3::dist(grid[0][0], grid[1][0]);
    let len_a1 = vec3::dist(grid[3][0], grid[2][0]);

    let guess_11 = vec3::scale(
        vec3::add(
            vec3::add(grid[1][0], vec3::scale(fa_1.outward_tangent, len_c)),
            vec3::add(grid[0][1], vec3::scale(fc_1.outward_tangent, len_a0)),
        ),
        0.5,
    );
    grid[1][1] = project_to_two_planes(guess_11, grid[1][0], fa_1.normal, grid[0][1], fc_1.normal);

    let guess_21 = vec3::scale(
        vec3::add(
            vec3::add(grid[2][0], vec3::scale(fa_2.outward_tangent, len_b)),
            vec3::add(grid[3][1], vec3::scale(fb_1.outward_tangent, len_a1)),
        ),
        0.5,
    );
    grid[2][1] = project_to_two_planes(guess_21, grid[2][0], fa_2.normal, grid[3][1], fb_1.normal);

    let knots = clamped_bezier_knots(3);
    NurbsSurfacePatch::new(3, 3, knots.clone(), knots, grid, None).map_err(|e| e.to_string())
}

/// Verify boundary closure (mm) and G1 normal alignment (deg) of a 4-sided corner blend.
///
/// Example: `let report = verify_corner_blend_4(&patch, &spec, 10)?;`
pub fn verify_corner_blend_4(
    patch: &NurbsSurfacePatch,
    spec: &CornerBlend4Spec,
    samples: usize,
) -> Result<CornerBlendReport, String> {
    let edges = [
        (SurfaceEdgeSide::VMin, &spec.v_min_edge),
        (SurfaceEdgeSide::VMax, &spec.v_max_edge),
        (SurfaceEdgeSide::UMin, &spec.u_min_edge),
        (SurfaceEdgeSide::UMax, &spec.u_max_edge),
    ];
    measure_corner_edges(patch, &edges, samples, false)
}

/// Verify boundary closure (mm) and G1 normal alignment (deg) of a 3-sided corner blend.
///
/// Example: `let report = verify_corner_blend_3(&patch, &spec, 10)?;`
pub fn verify_corner_blend_3(
    patch: &NurbsSurfacePatch,
    spec: &CornerBlend3Spec,
    samples: usize,
) -> Result<CornerBlendReport, String> {
    let edges = [
        (SurfaceEdgeSide::VMin, &spec.edge_a),
        (SurfaceEdgeSide::UMax, &spec.edge_b),
        (SurfaceEdgeSide::UMin, &spec.edge_c),
    ];
    measure_corner_edges(patch, &edges, samples, true)
}

fn measure_corner_edges(
    patch: &NurbsSurfacePatch,
    edges: &[(SurfaceEdgeSide, &CornerBoundary)],
    samples: usize,
    skip_apex_normal: bool,
) -> Result<CornerBlendReport, String> {
    let n = samples.max(2);
    let mut max_gap_mm = 0.0_f64;
    let mut max_ang_deg = 0.0_f64;

    for &(patch_side, bound) in edges {
        for i in 0..=n {
            let s_p = (i as f64) / (n as f64);
            let s_b = if bound.flip { 1.0 - s_p } else { s_p };
            let (up, vp) = patch_side.surface_uv(patch, s_p);
            let (ub, vb) = bound.side.surface_uv(&bound.surface, s_b);
            max_gap_mm = max_gap_mm
                .max(vec3::dist(patch.eval(up, vp), bound.surface.eval(ub, vb)) * CM_TO_MM);

            if skip_apex_normal && patch_side.is_u_boundary() && s_p > 0.95 {
                continue;
            }
            if let (Some(np), Some(nb)) = (patch.normal(up, vp), bound.surface.normal(ub, vb)) {
                let ang = vec3::dot(np, nb).abs().clamp(0.0, 1.0).acos().to_degrees();
                max_ang_deg = max_ang_deg.max(ang);
            }
        }
    }

    Ok(CornerBlendReport {
        max_boundary_gap_mm: max_gap_mm,
        max_normal_angle_deg: max_ang_deg,
    })
}

fn check_corner(label: &str, a: [f64; 3], b: [f64; 3], tol: f64) -> Result<(), String> {
    let d = vec3::dist(a, b);
    if d > tol {
        return Err(format!(
            "corner {label} does not close: gap {d:.3e} cm > tolerance {tol:.3e} cm"
        ));
    }
    Ok(())
}

fn elevate_min_cubic(c: &NurbsCurve3d) -> NurbsCurve3d {
    if c.degree >= 3 {
        return c.clone();
    }
    let pw = c.to_homogeneous();
    let (deg, knots, epw) = elevate_degree_4d(c.degree, &c.knots, &pw, 3 - c.degree);
    NurbsCurve3d::from_homogeneous(deg, knots, &epw, c.weights.is_some())
}

fn fit_cubic_bezier(c: &NurbsCurve3d) -> Result<[[f64; 3]; 4], String> {
    if c.weights.is_none() && c.degree <= 3 && c.control_points.len() == c.degree + 1 {
        let elev = elevate_min_cubic(c);
        return Ok([
            elev.control_points[0],
            elev.control_points[1],
            elev.control_points[2],
            elev.control_points[3],
        ]);
    }
    let ts = [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0];
    let knots = clamped_bezier_knots(3);
    let mat = collocation_matrix(&ts, 3, &knots);
    let rhs: Vec<[f64; 3]> = ts.iter().map(|&t| c.eval(t)).collect();
    let poles = solve_linear_system(mat, rhs).map_err(|e| e.to_string())?;
    Ok([poles[0], poles[1], poles[2], poles[3]])
}

fn cross_tan(b: &CornerBoundary, t: f64, l0: f64, l1: f64, sign: f64) -> Result<[f64; 3], String> {
    let f = boundary_frame(b, t)?;
    let mag = ((1.0 - t) * l0 + t * l1) * b.tangent_scale * sign;
    Ok(vec3::scale(f.outward_tangent, mag))
}

fn boundary_frame(
    bound: &CornerBoundary,
    s: f64,
) -> Result<super::edge_eval::EdgePointFrame, String> {
    let sb = if bound.flip { 1.0 - s } else { s };
    eval_edge_frame(&bound.surface, bound.side, sb)
}

fn hermite_basis(t: f64) -> [f64; 4] {
    let t2 = t * t;
    let t3 = t2 * t;
    [
        2.0 * t3 - 3.0 * t2 + 1.0,
        -2.0 * t3 + 3.0 * t2,
        t3 - 2.0 * t2 + t,
        t3 - t2,
    ]
}

fn hermite_eval(h: [f64; 4], p0: [f64; 3], p1: [f64; 3], d0: [f64; 3], d1: [f64; 3]) -> [f64; 3] {
    [
        h[0] * p0[0] + h[1] * p1[0] + h[2] * d0[0] + h[3] * d1[0],
        h[0] * p0[1] + h[1] * p1[1] + h[2] * d0[1] + h[3] * d1[1],
        h[0] * p0[2] + h[1] * p1[2] + h[2] * d0[2] + h[3] * d1[2],
    ]
}

fn project_to_two_planes(
    mut p: [f64; 3],
    p1: [f64; 3],
    n1: [f64; 3],
    p2: [f64; 3],
    n2: [f64; 3],
) -> [f64; 3] {
    // Alternating orthogonal projection converges to the closest point on plane1 ∩ plane2.
    for _ in 0..16 {
        let d1 = vec3::dot(vec3::sub(p, p1), n1);
        p = vec3::sub(p, vec3::scale(n1, d1));
        let d2 = vec3::dot(vec3::sub(p, p2), n2);
        p = vec3::sub(p, vec3::scale(n2, d2));
    }
    p
}
