// SPDX-License-Identifier: GPL-2.0-only
//! The Gordon surface of a grid of U and V curves, as sections for a skin (#4251, #4308).
use super::{
    curves::NurbsCurve3D,
    primary_surfaces::{NurbsSurfacePatch, skin_surface},
};

/// Sections across V that follow all the U and V curves.
///
/// # Example
/// ```ignore
/// let sections = network_sections(&u_curves, &v_curves)?;
/// ```
pub fn network_sections(
    u_curves: &[NurbsCurve3D],
    v_curves: &[NurbsCurve3D],
) -> Result<Vec<NurbsCurve3D>, String> {
    let u_norm: Vec<_> = u_curves
        .iter()
        .map(NurbsCurve3D::normalized_domain)
        .collect();
    let v_norm: Vec<_> = v_curves
        .iter()
        .map(NurbsCurve3D::normalized_domain)
        .collect();
    let s_u = skin_surface(&u_norm).map_err(|cause| cause.to_string())?;
    let s_v = skin_surface(&v_norm).map_err(|cause| cause.to_string())?;
    let s_uv = build_gordon_intersection_patch(&u_norm, &v_norm)?;
    let nu = s_u.poles_u().max(v_norm.len()).max(5);
    let nv = s_v.poles_u().max(u_norm.len()).max(5);
    sample_gordon_grid(&s_u, &s_v, &s_uv, nu, nv)
}

fn sample_gordon_grid(
    s_u: &NurbsSurfacePatch,
    s_v: &NurbsSurfacePatch,
    s_uv: &NurbsSurfacePatch,
    nu: usize,
    nv: usize,
) -> Result<Vec<NurbsCurve3D>, String> {
    let deg = 3.min(nu - 1);
    (0..nv)
        .map(|iv| {
            let v = (iv as f64) / ((nv - 1) as f64);
            let row: Vec<_> = (0..nu)
                .map(|iu| gordon_pt(s_u, s_v, s_uv, (iu as f64) / ((nu - 1) as f64), v))
                .collect();
            NurbsCurve3D::interpolate_edit_points(deg, &row).map_err(|cause| cause.to_string())
        })
        .collect()
}

fn gordon_pt(
    s_u: &NurbsSurfacePatch,
    s_v: &NurbsSurfacePatch,
    s_uv: &NurbsSurfacePatch,
    u: f64,
    v: f64,
) -> [f64; 3] {
    let (a, b, c) = (s_u.eval(u, v), s_v.eval(v, u), s_uv.eval(u, v));
    [a[0] + b[0] - c[0], a[1] + b[1] - c[1], a[2] + b[2] - c[2]]
}

fn build_gordon_intersection_patch(
    u_norm: &[NurbsCurve3D],
    v_norm: &[NurbsCurve3D],
) -> Result<NurbsSurfacePatch, String> {
    let (u_p, v_p) = (chord_params_across(v_norm), chord_params_across(u_norm));
    let deg_u = (v_norm.len() - 1).min(3);
    let t_curves = u_norm
        .iter()
        .zip(&v_p)
        .map(|(uc, &vi)| {
            let pts = intersection_row_points(uc, v_norm, &u_p, vi);
            NurbsCurve3D::interpolate_edit_points(deg_u, &pts).map_err(|cause| cause.to_string())
        })
        .collect::<Result<Vec<_>, _>>()?;
    skin_surface(&t_curves).map_err(|cause| cause.to_string())
}

fn intersection_row_points(
    u_curve: &NurbsCurve3D,
    v_norm: &[NurbsCurve3D],
    u_params: &[f64],
    vi: f64,
) -> Vec<[f64; 3]> {
    v_norm
        .iter()
        .zip(u_params)
        .map(|(vc, &uj)| {
            let (a, b) = (u_curve.eval(uj), vc.eval(vi));
            [
                0.5 * (a[0] + b[0]),
                0.5 * (a[1] + b[1]),
                0.5 * (a[2] + b[2]),
            ]
        })
        .collect()
}

fn chord_params_across(curves: &[NurbsCurve3D]) -> Vec<f64> {
    let k = curves.len();
    let chords: Vec<f64> = (1..k)
        .map(|s| curve_sep(&curves[s - 1], &curves[s]))
        .collect();
    let total: f64 = chords.iter().sum();
    if total <= crate::tolerances::SINGULARITY_TOL {
        return (0..k).map(|i| (i as f64) / ((k - 1) as f64)).collect();
    }
    let (mut params, mut acc) = (vec![0.0; k], 0.0);
    for (s, &len) in chords.iter().enumerate() {
        acc += len;
        params[s + 1] = acc / total;
    }
    params[k - 1] = 1.0;
    params
}

fn curve_sep(a: &NurbsCurve3D, b: &NurbsCurve3D) -> f64 {
    [0.0, 0.5, 1.0]
        .iter()
        .map(|&t| {
            let (p, q) = (a.eval(t), b.eval(t));
            ((q[0] - p[0]).powi(2) + (q[1] - p[1]).powi(2) + (q[2] - p[2]).powi(2)).sqrt()
        })
        .sum::<f64>()
        / 3.0
}
