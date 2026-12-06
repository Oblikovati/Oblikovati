// SPDX-License-Identifier: GPL-2.0-only
//! Automatic/Manual support-surface trimming, contact Curve-on-Surface fitting, stitched shell
//! assembly, and multi-face shell edge filleting (Milestone M49, #4252, #4261).

use super::super::{
    primary_surfaces::{
        NurbsSurfacePatch,
        basis::{averaged_clamped_knots, collocation_matrix, solve_linear_system},
    },
    tool_contract::ContinuityOrder,
    trim_extend::{CurveOnSurface2D, TrimKeepRegion, trim_surface_with_uv_loop},
};
use super::edge_eval::SurfaceEdgeSide;
use super::fillet_solver::FilletStation;
use super::surface_fillet::{
    FilletRadiusLaw, FilletTrimType, SurfaceFilletMode, SurfaceFilletSpec,
    build_surface_fillet_with_trim,
};
use crate::feature::non_parametric_base::{
    BrepBodyModel, BrepFaceModel, BrepLumpModel, BrepShellModel, BrepSurfaceModel,
};
use crate::vec3;
use serde::{Deserialize, Serialize};

const GEOM_EPS: f64 = 1e-12;
const EDGE_SNAP_TOL: f64 = 1e-5;
const SHARED_EDGE_TOL: f64 = 1e-3;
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

/// Identifies a shared topological boundary edge between two patches in a multi-face NURBS shell.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShellSharedEdge {
    pub face_a: usize,
    pub side_a: SurfaceEdgeSide,
    pub face_b: usize,
    pub side_b: SurfaceEdgeSide,
    /// True when `side_b` runs in the opposite parametric direction to `side_a`.
    pub reversed: bool,
}

/// Parameters for filleting a shared edge on a multi-face NURBS shell.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShellEdgeFilletSpec {
    pub mode: SurfaceFilletMode,
    pub radius: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radius_law: Option<FilletRadiusLaw>,
    pub form_factor: f64,
    pub continuity: ContinuityOrder,
    #[serde(default)]
    pub trim_type: FilletTrimType,
    #[serde(default)]
    pub flip_normal_a: bool,
    #[serde(default)]
    pub flip_normal_b: bool,
    #[serde(default = "default_shell_u_samples")]
    pub u_samples: usize,
}

fn default_shell_u_samples() -> usize {
    9
}

impl ShellEdgeFilletSpec {
    /// Convert into a `SurfaceFilletSpec` bound to the two incident shell faces.
    pub fn to_surface_fillet_spec(
        &self,
        surface_a: NurbsSurfacePatch,
        surface_b: NurbsSurfacePatch,
    ) -> SurfaceFilletSpec {
        SurfaceFilletSpec {
            surface_a,
            surface_b,
            mode: self.mode,
            radius: self.radius,
            radius_law: self.radius_law.clone(),
            form_factor: self.form_factor,
            continuity: self.continuity,
            trim_type: self.trim_type,
            flip_normal_a: self.flip_normal_a,
            flip_normal_b: self.flip_normal_b,
            u_samples: self.u_samples,
        }
    }
}

/// Output of `build_shell_edge_fillet`, carrying the resolved shared edge, the fillet result,
/// and the updated multi-face shell body.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShellEdgeFilletResult {
    pub shared_edge: ShellSharedEdge,
    pub fillet: SurfaceFilletResult,
    pub updated_shell: BrepBodyModel,
}

/// Locate all shared boundary edges between pairs of patches in `patches` within `tol` (cm).
pub fn find_shell_shared_edges(patches: &[NurbsSurfacePatch], tol: f64) -> Vec<ShellSharedEdge> {
    let sides = [
        SurfaceEdgeSide::UMin,
        SurfaceEdgeSide::UMax,
        SurfaceEdgeSide::VMin,
        SurfaceEdgeSide::VMax,
    ];
    let mut shared = Vec::new();
    for i in 0..patches.len() {
        for j in (i + 1)..patches.len() {
            'pair: for &side_a in &sides {
                for &side_b in &sides {
                    if let Some(reversed) =
                        edges_match(&patches[i], side_a, &patches[j], side_b, tol)
                    {
                        shared.push(ShellSharedEdge {
                            face_a: i,
                            side_a,
                            face_b: j,
                            side_b,
                            reversed,
                        });
                        break 'pair;
                    }
                }
            }
        }
    }
    shared
}

/// Fillet the shared edge `shared_edge_index` on a multi-face NURBS shell `patches`.
///
/// Locates the two incident faces of `shared_edge_index`, runs the edge fillet with
/// `spec.trim_type`, and returns the updated multi-face shell.
pub fn build_shell_edge_fillet(
    patches: &[NurbsSurfacePatch],
    shared_edge_index: usize,
    spec: &ShellEdgeFilletSpec,
) -> Result<ShellEdgeFilletResult, String> {
    let shared_edges = find_shell_shared_edges(patches, SHARED_EDGE_TOL);
    let shared_edge = *shared_edges.get(shared_edge_index).ok_or_else(|| {
        format!(
            "shared_edge_index {shared_edge_index} out of range (shell has {} shared edges)",
            shared_edges.len()
        )
    })?;

    let surf_a = patches[shared_edge.face_a].clone();
    let surf_b = patches[shared_edge.face_b].clone();

    let sign_candidates = [
        (spec.flip_normal_a, spec.flip_normal_b),
        (!spec.flip_normal_a, spec.flip_normal_b),
        (spec.flip_normal_a, !spec.flip_normal_b),
        (!spec.flip_normal_a, !spec.flip_normal_b),
    ];

    let mut last_err = String::new();
    let mut fillet_opt = None;
    for (fa, fb) in sign_candidates {
        let mut s = spec.to_surface_fillet_spec(surf_a.clone(), surf_b.clone());
        s.flip_normal_a = fa;
        s.flip_normal_b = fb;
        match build_surface_fillet_with_trim(&s) {
            Ok(res) => {
                fillet_opt = Some(res);
                break;
            }
            Err(e) => last_err = e,
        }
    }
    let fillet = fillet_opt.ok_or_else(|| {
        format!("shell edge fillet failed on shared edge {shared_edge_index}: {last_err}")
    })?;

    let mut faces = Vec::with_capacity(patches.len() + 1);
    for (idx, patch) in patches.iter().enumerate() {
        if idx == shared_edge.face_a {
            faces.push(support_face_for_shell(
                patch,
                fillet.trimmed_surface_a.as_ref(),
                fillet.contact_cos_a.as_ref(),
            ));
        } else if idx == shared_edge.face_b {
            faces.push(support_face_for_shell(
                patch,
                fillet.trimmed_surface_b.as_ref(),
                fillet.contact_cos_b.as_ref(),
            ));
        } else {
            faces.push(patch_to_face(patch));
        }
    }
    faces.push(patch_to_face(&fillet.fillet_patch));
    let face_indices: Vec<i32> = (0..faces.len() as i32).collect();
    let updated_shell = BrepBodyModel {
        solid: false,
        vertices: Vec::new(),
        edges: Vec::new(),
        faces,
        lumps: vec![BrepLumpModel {
            shells: vec![BrepShellModel {
                faces: face_indices,
            }],
            wires: Vec::new(),
        }],
    };
    Ok(ShellEdgeFilletResult {
        shared_edge,
        fillet,
        updated_shell,
    })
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

fn edges_match(
    a: &NurbsSurfacePatch,
    side_a: SurfaceEdgeSide,
    b: &NurbsSurfacePatch,
    side_b: SurfaceEdgeSide,
    tol: f64,
) -> Option<bool> {
    let samples = [0.0, 0.25, 0.5, 0.75, 1.0];
    let fwd = samples.iter().all(|&s| {
        let (ua, va) = side_a.surface_uv(a, s);
        let (ub, vb) = side_b.surface_uv(b, s);
        vec3::dist(a.eval(ua, va), b.eval(ub, vb)) <= tol
    });
    if fwd {
        return Some(false);
    }
    let rev = samples.iter().all(|&s| {
        let (ua, va) = side_a.surface_uv(a, s);
        let (ub, vb) = side_b.surface_uv(b, 1.0 - s);
        vec3::dist(a.eval(ua, va), b.eval(ub, vb)) <= tol
    });
    if rev { Some(true) } else { None }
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

fn support_face_for_shell(
    patch: &NurbsSurfacePatch,
    trimmed: Option<&BrepBodyModel>,
    cos: Option<&CurveOnSurface2D>,
) -> BrepFaceModel {
    if let Some(body) = trimmed
        && let Some(face) = body.faces.first()
    {
        return face.clone();
    }
    let mut face = patch_to_face(patch);
    if let Some(c) = cos {
        c.attach_to_face(&mut face);
    }
    face
}
