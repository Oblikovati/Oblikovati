// SPDX-License-Identifier: GPL-2.0-only
//! Extended Class-A Corner Blend styles (`EqualThree`, `FourSided`, `Unequal`, `MitredSharp`,
//! `MitredBlended`), fade-out laws (`Tangent`, `Average`), and per-edge `set_back` distances
//! (Milestone M49, #4252, #4261).

use super::super::{
    curves::NurbsCurve3D,
    primary_surfaces::{
        NurbsSurfacePatch,
        basis::{collocation_matrix, elevate_degree_4d, solve_linear_system},
        square_coons_patch,
    },
};
use super::corner_blend::{
    CornerBlend3Spec, CornerBlend4Spec, CornerBlendReport, CornerBoundary, build_corner_blend_3,
    build_corner_blend_4, verify_corner_blend_3, verify_corner_blend_4,
};
use super::edge_eval::{clamped_bezier_knots, eval_edge_frame, extract_edge_curve_primary};
use crate::vec3;
use serde::{Deserialize, Serialize};

const GEOM_EPS: f64 = 1e-12;

/// Corner blend topology and shape style (Alias Round / Class-A corner parity).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CornerBlendStyle {
    /// Symmetric 3-sided G1 corner blend with degenerate apex.
    EqualThree,
    /// 4-sided bicubic Coons-Hermite G1 corner blend.
    FourSided,
    /// Asymmetric 3-sided or 4-sided corner blend weighted by per-edge `set_back` distances.
    Unequal,
    /// Sharp mitred corner closing the exact boundaries with ruled/bilinear interior (G0 mitre).
    MitredSharp,
    /// Blended mitre corner smoothing the mitre ridge with G1 tangent or averaged fade-out.
    MitredBlended,
}

/// Fade-out normal/tangent blending law across the corner interior.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CornerFadeOut {
    /// Follow each adjacent boundary's exact surface tangent plane (G1 tangent fade-out).
    #[default]
    Tangent,
    /// Blend interior normal alignment toward the averaged corner normal plane.
    Average,
}

/// One boundary of a styled corner blend together with its per-edge `set_back` distance (cm).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CornerOptionBoundary {
    pub boundary: CornerBoundary,
    /// Per-edge setback distance in `cm` (`>= 0.0`, default `0.0`).
    #[serde(default)]
    pub set_back: f64,
}

fn default_corner_tol() -> f64 {
    1e-3
}

/// Specification for a styled 3-sided or 4-sided Class-A corner blend.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CornerOptionSpec {
    pub style: CornerBlendStyle,
    #[serde(default)]
    pub fade_out: CornerFadeOut,
    /// 3 boundaries `[edge_a, edge_b, edge_c]` or 4 boundaries `[v_min, v_max, u_min, u_max]`.
    pub boundaries: Vec<CornerOptionBoundary>,
    /// Maximum allowed 3D corner gap in `cm` (default `1e-3` cm = `0.01` mm).
    #[serde(default = "default_corner_tol")]
    pub corner_tolerance: f64,
}

impl CornerOptionSpec {
    /// Build the NURBS corner blend patch for this styled specification.
    pub fn build(&self) -> Result<NurbsSurfacePatch, String> {
        build_corner_blend_styled(self)
    }
}

/// Build a styled NURBS corner patch for `spec.style`, `spec.fade_out`, and per-edge `set_back`.
pub fn build_corner_blend_styled(spec: &CornerOptionSpec) -> Result<NurbsSurfacePatch, String> {
    validate_spec(spec)?;
    match spec.boundaries.len() {
        3 => build_styled_3(spec),
        4 => build_styled_4(spec),
        n => Err(format!("corner blend requires 3 or 4 boundaries, got {n}")),
    }
}

/// Verify boundary closure (mm) and G1 normal alignment (deg) of a styled corner blend patch.
pub fn verify_corner_blend_styled(
    patch: &NurbsSurfacePatch,
    spec: &CornerOptionSpec,
    samples: usize,
) -> Result<CornerBlendReport, String> {
    match spec.boundaries.len() {
        3 => {
            let s3 = CornerBlend3Spec {
                edge_a: spec.boundaries[0].boundary.clone(),
                edge_b: spec.boundaries[1].boundary.clone(),
                edge_c: spec.boundaries[2].boundary.clone(),
                corner_tolerance: spec.corner_tolerance,
            };
            verify_corner_blend_3(patch, &s3, samples)
        }
        4 => {
            let s4 = CornerBlend4Spec {
                v_min_edge: spec.boundaries[0].boundary.clone(),
                v_max_edge: spec.boundaries[1].boundary.clone(),
                u_min_edge: spec.boundaries[2].boundary.clone(),
                u_max_edge: spec.boundaries[3].boundary.clone(),
                corner_tolerance: spec.corner_tolerance,
            };
            verify_corner_blend_4(patch, &s4, samples)
        }
        n => Err(format!(
            "corner blend verification requires 3 or 4 boundaries, got {n}"
        )),
    }
}

fn validate_spec(spec: &CornerOptionSpec) -> Result<(), String> {
    for (i, b) in spec.boundaries.iter().enumerate() {
        if !b.set_back.is_finite() || b.set_back < 0.0 {
            return Err(format!(
                "boundaries[{i}].set_back ({}) must be finite and >= 0",
                b.set_back
            ));
        }
        if !b.boundary.tangent_scale.is_finite() || b.boundary.tangent_scale <= GEOM_EPS {
            return Err(format!(
                "boundaries[{i}].boundary.tangent_scale must be finite and > 0"
            ));
        }
    }
    match spec.style {
        CornerBlendStyle::EqualThree if spec.boundaries.len() != 3 => {
            Err("EqualThree style requires exactly 3 boundaries".into())
        }
        CornerBlendStyle::FourSided if spec.boundaries.len() != 4 => {
            Err("FourSided style requires exactly 4 boundaries".into())
        }
        _ => Ok(()),
    }
}

fn build_styled_4(spec: &CornerOptionSpec) -> Result<NurbsSurfacePatch, String> {
    let b = &spec.boundaries;
    if spec.style == CornerBlendStyle::MitredSharp {
        let c0 = extract_edge_curve_primary(
            &b[0].boundary.surface,
            b[0].boundary.side,
            b[0].boundary.flip,
        )?;
        let c1 = extract_edge_curve_primary(
            &b[1].boundary.surface,
            b[1].boundary.side,
            b[1].boundary.flip,
        )?;
        let d0 = extract_edge_curve_primary(
            &b[2].boundary.surface,
            b[2].boundary.side,
            b[2].boundary.flip,
        )?;
        let d1 = extract_edge_curve_primary(
            &b[3].boundary.surface,
            b[3].boundary.side,
            b[3].boundary.flip,
        )?;
        return square_coons_patch(&c0, &c1, &d0, &d1).map_err(|e| e.to_string());
    }

    let mut scaled: Vec<CornerBoundary> = b
        .iter()
        .map(|cb| {
            let mut out = cb.boundary.clone();
            let chord = edge_chord(&cb.boundary);
            let sb_ratio = if chord > GEOM_EPS {
                (cb.set_back / chord).min(1.5)
            } else {
                0.0
            };
            let factor = match spec.style {
                CornerBlendStyle::Unequal => 1.0 + sb_ratio,
                CornerBlendStyle::MitredBlended => 0.65 * (1.0 + 0.5 * sb_ratio),
                _ => 1.0 + 0.25 * sb_ratio,
            };
            out.tangent_scale *= factor;
            out
        })
        .collect();

    let s4 = CornerBlend4Spec {
        v_min_edge: scaled.remove(0),
        v_max_edge: scaled.remove(0),
        u_min_edge: scaled.remove(0),
        u_max_edge: scaled.remove(0),
        corner_tolerance: spec.corner_tolerance,
    };
    let mut patch = build_corner_blend_4(&s4)?;
    if spec.fade_out == CornerFadeOut::Average {
        apply_average_fade_4(&mut patch, &spec.boundaries);
    }
    Ok(patch)
}

fn build_styled_3(spec: &CornerOptionSpec) -> Result<NurbsSurfacePatch, String> {
    let b = &spec.boundaries;
    if spec.style == CornerBlendStyle::EqualThree
        && spec.fade_out == CornerFadeOut::Tangent
        && b.iter().all(|x| x.set_back == 0.0)
    {
        return build_corner_blend_3(&CornerBlend3Spec {
            edge_a: b[0].boundary.clone(),
            edge_b: b[1].boundary.clone(),
            edge_c: b[2].boundary.clone(),
            corner_tolerance: spec.corner_tolerance,
        });
    }

    let ca = extract_edge_curve_primary(
        &b[0].boundary.surface,
        b[0].boundary.side,
        b[0].boundary.flip,
    )?;
    let cb = extract_edge_curve_primary(
        &b[1].boundary.surface,
        b[1].boundary.side,
        b[1].boundary.flip,
    )?;
    let cc = extract_edge_curve_primary(
        &b[2].boundary.surface,
        b[2].boundary.side,
        b[2].boundary.flip,
    )?;

    check_corner_gap("P0", ca.eval(0.0), cc.eval(0.0), spec.corner_tolerance)?;
    check_corner_gap("P1", ca.eval(1.0), cb.eval(0.0), spec.corner_tolerance)?;
    check_corner_gap("P2", cb.eval(1.0), cc.eval(1.0), spec.corner_tolerance)?;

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

    // Sharp mitre interior: pure linear ruling between the boundary curves.
    let sharp_11 = vec3::lerp(grid[0][1], grid[3][1], 1.0 / 3.0);
    let sharp_21 = vec3::lerp(grid[0][1], grid[3][1], 2.0 / 3.0);
    let sharp_12 = vec3::lerp(grid[0][2], grid[3][2], 1.0 / 3.0);
    let sharp_22 = vec3::lerp(grid[0][2], grid[3][2], 2.0 / 3.0);

    if spec.style == CornerBlendStyle::MitredSharp {
        grid[1][1] = sharp_11;
        grid[2][1] = sharp_21;
        grid[1][2] = sharp_12;
        grid[2][2] = sharp_22;
        let knots = clamped_bezier_knots(3);
        return NurbsSurfacePatch::new(3, 3, knots.clone(), knots, grid, None)
            .map_err(|e| e.to_string());
    }

    // Compute G1 tangent-aligned interior poles weighted by per-edge set_back.
    let w_a = setback_weight(&b[0]);
    let w_b = setback_weight(&b[1]);
    let w_c = setback_weight(&b[2]);

    let fa_1 = boundary_frame(&b[0].boundary, 1.0 / 3.0)?;
    let fa_2 = boundary_frame(&b[0].boundary, 2.0 / 3.0)?;
    let fb_1 = boundary_frame(&b[1].boundary, 1.0 / 3.0)?;
    let fc_1 = boundary_frame(&b[2].boundary, 1.0 / 3.0)?;

    let len_c = vec3::dist(grid[0][0], grid[0][1]) * w_c;
    let len_b = vec3::dist(grid[3][0], grid[3][1]) * w_b;
    let len_a0 = vec3::dist(grid[0][0], grid[1][0]) * w_a;
    let len_a1 = vec3::dist(grid[3][0], grid[2][0]) * w_a;

    let g1_11 = project_to_two_planes(
        vec3::scale(
            vec3::add(
                vec3::add(grid[1][0], vec3::scale(fa_1.outward_tangent, len_c)),
                vec3::add(grid[0][1], vec3::scale(fc_1.outward_tangent, len_a0)),
            ),
            0.5,
        ),
        grid[1][0],
        fa_1.normal,
        grid[0][1],
        fc_1.normal,
    );
    let g1_21 = project_to_two_planes(
        vec3::scale(
            vec3::add(
                vec3::add(grid[2][0], vec3::scale(fa_2.outward_tangent, len_b)),
                vec3::add(grid[3][1], vec3::scale(fb_1.outward_tangent, len_a1)),
            ),
            0.5,
        ),
        grid[2][0],
        fa_2.normal,
        grid[3][1],
        fb_1.normal,
    );

    let (p11, p21) = match spec.style {
        CornerBlendStyle::MitredBlended => {
            let alpha = if spec.fade_out == CornerFadeOut::Average {
                0.55
            } else {
                0.85
            };
            (
                project_to_two_planes(
                    vec3::lerp(sharp_11, g1_11, alpha),
                    grid[1][0],
                    fa_1.normal,
                    grid[0][1],
                    fc_1.normal,
                ),
                project_to_two_planes(
                    vec3::lerp(sharp_21, g1_21, alpha),
                    grid[2][0],
                    fa_2.normal,
                    grid[3][1],
                    fb_1.normal,
                ),
            )
        }
        _ => (g1_11, g1_21),
    };

    let (p12, p22) = if spec.fade_out == CornerFadeOut::Average {
        let avg_n = vec3::normalize(
            vec3::add(vec3::add(fa_1.normal, fb_1.normal), fc_1.normal),
            GEOM_EPS,
        )
        .unwrap_or(fa_1.normal);
        let d12 = vec3::dot(vec3::sub(sharp_12, apex), avg_n);
        let d22 = vec3::dot(vec3::sub(sharp_22, apex), avg_n);
        (
            vec3::sub(sharp_12, vec3::scale(avg_n, 0.5 * d12)),
            vec3::sub(sharp_22, vec3::scale(avg_n, 0.5 * d22)),
        )
    } else {
        (sharp_12, sharp_22)
    };

    grid[1][1] = p11;
    grid[2][1] = p21;
    grid[1][2] = p12;
    grid[2][2] = p22;

    let knots = clamped_bezier_knots(3);
    NurbsSurfacePatch::new(3, 3, knots.clone(), knots, grid, None).map_err(|e| e.to_string())
}

fn apply_average_fade_4(patch: &mut NurbsSurfacePatch, bounds: &[CornerOptionBoundary]) {
    let nu = patch.poles_u();
    let nv = patch.poles_v();
    if nu < 4 || nv < 4 {
        return;
    }
    let mut n_sum = [0.0; 3];
    for b in bounds {
        if let Ok(f) = boundary_frame(&b.boundary, 0.5) {
            n_sum = vec3::add(n_sum, f.normal);
        }
    }
    let Some(avg_n) = vec3::normalize(n_sum, GEOM_EPS) else {
        return;
    };
    let center = patch.eval(0.5, 0.5);
    for i in 1..(nu - 1) {
        for j in 1..(nv - 1) {
            let p = patch.cv_grid[i][j];
            let d = vec3::dot(vec3::sub(p, center), avg_n);
            patch.cv_grid[i][j] = vec3::sub(p, vec3::scale(avg_n, 0.25 * d));
        }
    }
}

fn setback_weight(b: &CornerOptionBoundary) -> f64 {
    let chord = edge_chord(&b.boundary);
    let ratio = if chord > GEOM_EPS {
        (b.set_back / chord).min(1.5)
    } else {
        0.0
    };
    b.boundary.tangent_scale * (1.0 + ratio)
}

fn edge_chord(b: &CornerBoundary) -> f64 {
    let (u0, v0) = b.side.surface_uv(&b.surface, 0.0);
    let (u1, v1) = b.side.surface_uv(&b.surface, 1.0);
    vec3::dist(b.surface.eval(u0, v0), b.surface.eval(u1, v1))
}

fn boundary_frame(
    bound: &CornerBoundary,
    s: f64,
) -> Result<super::edge_eval::EdgePointFrame, String> {
    let sb = if bound.flip { 1.0 - s } else { s };
    eval_edge_frame(&bound.surface, bound.side, sb)
}

fn check_corner_gap(label: &str, a: [f64; 3], b: [f64; 3], tol: f64) -> Result<(), String> {
    let d = vec3::dist(a, b);
    if d > tol {
        return Err(format!(
            "corner {label} does not close: gap {d:.3e} cm > tolerance {tol:.3e} cm"
        ));
    }
    Ok(())
}

fn fit_cubic_bezier(c: &NurbsCurve3D) -> Result<[[f64; 3]; 4], String> {
    if c.weights.is_none() && c.degree <= 3 && c.control_points.len() == c.degree + 1 {
        let elev = if c.degree < 3 {
            let pw = c.to_homogeneous();
            let (deg, knots, epw) = elevate_degree_4d(c.degree, &c.knots, &pw, 3 - c.degree);
            NurbsCurve3D::from_homogeneous(deg, knots, &epw, false)
        } else {
            c.clone()
        };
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

fn project_to_two_planes(
    mut p: [f64; 3],
    p1: [f64; 3],
    n1: [f64; 3],
    p2: [f64; 3],
    n2: [f64; 3],
) -> [f64; 3] {
    for _ in 0..16 {
        let d1 = vec3::dot(vec3::sub(p, p1), n1);
        p = vec3::sub(p, vec3::scale(n1, d1));
        let d2 = vec3::dot(vec3::sub(p, p2), n2);
        p = vec3::sub(p, vec3::scale(n2, d2));
    }
    p
}
