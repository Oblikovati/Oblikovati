// SPDX-License-Identifier: GPL-2.0-only
//! Automatic/Manual support-surface trimming, contact Curve-on-Surface fitting, stitched shell
//! assembly, and multi-face shell edge filleting (Milestone M49, #4252, #4261).

use super::super::{
    primary_surfaces::{
        NurbsSurfacePatch,
        basis::{averaged_clamped_knots, collocation_matrix, solve_linear_system},
    },
    trim_extend::{CurveOnSurface2D, TrimKeepRegion, trim_surface_with_uv_loop},
};
use super::fillet_solver::FilletStation;
use super::surface_fillet::{FilletTrimType, SurfaceFilletSpec};
use crate::feature::non_parametric_base::{
    BrepBodyModel, BrepFaceModel, BrepLumpModel, BrepShellModel, BrepSurfaceModel,
};
use crate::vec3;
use serde::{Deserialize, Serialize};

const GEOM_EPS: f64 = 1e-12;
const EDGE_SNAP_TOL: f64 = 1e-5;
const COLLINEAR_TOL: f64 = 1e-9;

/// Full output of a Class-A surface fillet operation including optional contact UV curves,
/// trimmed support surfaces, and stitched multi-face shell.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SurfaceFilletResult {
    pub fillet_patch: NurbsSurfacePatch,
    pub trimmed_surface_a: Option<BrepBodyModel>,
    pub trimmed_surface_b: Option<BrepBodyModel>,
    pub contact_cos_a: Option<CurveOnSurface2D>,
    pub contact_cos_b: Option<CurveOnSurface2D>,
    pub stitched_shell: BrepBodyModel,
}

pub(crate) fn assemble_fillet_result(
    spec: &SurfaceFilletSpec,
    fillet_patch: NurbsSurfacePatch,
    stations: &[FilletStation],
) -> Result<SurfaceFilletResult, String> {
    if spec.trim_type == FilletTrimType::None {
        let stitched_shell = fillet_patch.to_brep_body_model();
        return Ok(SurfaceFilletResult {
            fillet_patch,
            trimmed_surface_a: None,
            trimmed_surface_b: None,
            contact_cos_a: None,
            contact_cos_b: None,
            stitched_shell,
        });
    }

    let uvs_a: Vec<[f64; 2]> = stations.iter().map(|s| [s.ua, s.va]).collect();
    let uvs_b: Vec<[f64; 2]> = stations.iter().map(|s| [s.ub, s.vb]).collect();
    let cos_a = fit_contact_cos(&spec.surface_a, &fillet_patch, 0.0, &uvs_a)?;
    let cos_b = fit_contact_cos(&spec.surface_b, &fillet_patch, 1.0, &uvs_b)?;

    if spec.trim_type == FilletTrimType::Manual {
        let stitched_shell = fillet_patch.to_brep_body_model();
        return Ok(SurfaceFilletResult {
            fillet_patch,
            trimmed_surface_a: None,
            trimmed_surface_b: None,
            contact_cos_a: Some(cos_a),
            contact_cos_b: Some(cos_b),
            stitched_shell,
        });
    }

    let mid = &stations[stations.len() / 2];
    let q1 = station_corner_apex(mid)?;
    let trimmed_a = trim_support_surface(
        &spec.surface_a,
        &uvs_a,
        &cos_a,
        (mid.ua, mid.va),
        vec3::sub(q1, mid.pa),
    )?;
    let trimmed_b = trim_support_surface(
        &spec.surface_b,
        &uvs_b,
        &cos_b,
        (mid.ub, mid.vb),
        vec3::sub(q1, mid.pb),
    )?;
    let stitched_shell = BrepBodyModel {
        solid: false,
        vertices: Vec::new(),
        edges: Vec::new(),
        faces: vec![
            trimmed_a.faces[0].clone(),
            patch_to_face(&fillet_patch),
            trimmed_b.faces[0].clone(),
        ],
        lumps: vec![BrepLumpModel {
            shells: vec![BrepShellModel {
                faces: vec![0, 1, 2],
            }],
            wires: Vec::new(),
        }],
    };
    Ok(SurfaceFilletResult {
        fillet_patch,
        trimmed_surface_a: Some(trimmed_a),
        trimmed_surface_b: Some(trimmed_b),
        contact_cos_a: Some(cos_a),
        contact_cos_b: Some(cos_b),
        stitched_shell,
    })
}

fn fit_contact_cos(
    surface: &NurbsSurfacePatch,
    fillet: &NurbsSurfacePatch,
    fillet_v: f64,
    uvs: &[[f64; 2]],
) -> Result<CurveOnSurface2D, String> {
    let n = uvs.len();
    if n < 2 {
        return Err("contact COS requires at least 2 stations".into());
    }
    let degree = (n - 1).min(3);
    let params: Vec<f64> = (0..n).map(|i| i as f64 / (n - 1) as f64).collect();
    let knots = averaged_clamped_knots(&params, degree);
    let mat = collocation_matrix(&params, degree, &knots);
    let rhs: Vec<[f64; 3]> = uvs.iter().map(|&[u, v]| [u, v, 0.0]).collect();
    let solved = solve_linear_system(mat, rhs).map_err(|e| e.to_string())?;
    let control_points: Vec<[f64; 2]> = solved.into_iter().map(|p| [p[0], p[1]]).collect();

    let mut cos = CurveOnSurface2D {
        degree,
        control_points,
        knots,
        max_3d_residual: 0.0,
    };
    let (u0, u1) = fillet.u_domain();
    let (v0, v1) = fillet.v_domain();
    let fv = v0 + (v1 - v0) * fillet_v;
    let check_n = (n * 2).max(16);
    let mut max_err = 0.0_f64;
    for i in 0..=check_n {
        let t = i as f64 / check_n as f64;
        let [su, sv] = cos.eval(t);
        let p_surf = surface.eval(su, sv);
        let p_fillet = fillet.eval(u0 + (u1 - u0) * t, fv);
        max_err = max_err.max(vec3::dist(p_surf, p_fillet));
    }
    cos.max_3d_residual = max_err;
    Ok(cos)
}

fn station_corner_apex(st: &FilletStation) -> Result<[f64; 3], String> {
    let ra_hat =
        vec3::normalize(vec3::sub(st.pa, st.center), GEOM_EPS).ok_or("degenerate radius A")?;
    let rb_hat =
        vec3::normalize(vec3::sub(st.pb, st.center), GEOM_EPS).ok_or("degenerate radius B")?;
    let half_phi = 0.5 * vec3::dot(ra_hat, rb_hat).clamp(-1.0, 1.0).acos();
    let cos_half = half_phi.cos();
    if cos_half.abs() < crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
        return Err("fillet corner apex is degenerate near 180 degrees".into());
    }
    let bisector =
        vec3::normalize(vec3::add(ra_hat, rb_hat), GEOM_EPS).ok_or("degenerate bisector")?;
    Ok(vec3::add(
        st.center,
        vec3::scale(bisector, st.radius / cos_half),
    ))
}

fn trim_support_surface(
    surface: &NurbsSurfacePatch,
    uvs: &[[f64; 2]],
    cos: &CurveOnSurface2D,
    mid_uv: (f64, f64),
    d_corner: [f64; 3],
) -> Result<BrepBodyModel, String> {
    let (u_min, u_max) = surface.u_domain();
    let (v_min, v_max) = surface.v_domain();
    let su = surface.du(mid_uv.0, mid_uv.1);
    let sv = surface.dv(mid_uv.0, mid_uv.1);
    let g11 = vec3::dot(su, su);
    let g12 = vec3::dot(su, sv);
    let g22 = vec3::dot(sv, sv);
    let det = g11 * g22 - g12 * g12;
    if det.abs() < crate::tolerances::ULTRA_FINE_TOL {
        return Err("degenerate surface metric while computing fillet trim loop".into());
    }
    let r1 = vec3::dot(d_corner, su);
    let r2 = vec3::dot(d_corner, sv);
    let du_corner = (g22 * r1 - g12 * r2) / det;
    let dv_corner = (g11 * r2 - g12 * r1) / det;

    let first = uvs[0];
    let last = uvs[uvs.len() - 1];
    let spans_u = (last[0] - first[0]).abs() >= (last[1] - first[1]).abs();

    let mut contact_pts: Vec<[f64; 2]> = uvs
        .iter()
        .map(|&[u, v]| {
            [
                snap_boundary(u, u_min, u_max),
                snap_boundary(v, v_min, v_max),
            ]
        })
        .collect();
    contact_pts = simplify_collinear_uv(&contact_pts);

    let mut uv_loop = contact_pts.clone();
    let p_first = contact_pts[0];
    let p_last = contact_pts[contact_pts.len() - 1];
    if spans_u {
        let keep_v = if dv_corner < 0.0 { v_max } else { v_min };
        uv_loop.push([p_last[0], keep_v]);
        uv_loop.push([p_first[0], keep_v]);
    } else {
        let keep_u = if du_corner < 0.0 { u_max } else { u_min };
        uv_loop.push([keep_u, p_last[1]]);
        uv_loop.push([keep_u, p_first[1]]);
    }

    let mut body = trim_surface_with_uv_loop(surface, &uv_loop, TrimKeepRegion::KeepInside)
        .map_err(|e| e.to_string())?;
    if let Some(face) = body.faces.first_mut() {
        cos.attach_to_face(face);
    }
    Ok(body)
}

fn snap_boundary(val: f64, lo: f64, hi: f64) -> f64 {
    if (val - lo).abs() < EDGE_SNAP_TOL {
        lo
    } else if (val - hi).abs() < EDGE_SNAP_TOL {
        hi
    } else {
        val.clamp(lo, hi)
    }
}

fn simplify_collinear_uv(pts: &[[f64; 2]]) -> Vec<[f64; 2]> {
    if pts.len() <= 2 {
        return pts.to_vec();
    }
    let mut out = vec![pts[0]];
    for i in 1..pts.len() - 1 {
        let a = *out.last().expect("non-empty");
        let b = pts[i];
        let c = pts[i + 1];
        let cross = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        if cross.abs() > COLLINEAR_TOL {
            out.push(b);
        }
    }
    out.push(pts[pts.len() - 1]);
    out
}

fn patch_to_face(patch: &NurbsSurfacePatch) -> BrepFaceModel {
    BrepFaceModel {
        surface: BrepSurfaceModel {
            kind: "bspline".to_string(),
            bspline: Some(patch.to_bspline_surface_model()),
            ..Default::default()
        },
        ..Default::default()
    }
}
