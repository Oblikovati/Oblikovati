// SPDX-License-Identifier: GPL-2.0-only
//! Automatic/Manual support-surface trimming, contact Curve-on-Surface fitting, stitched shell
//! assembly, and multi-face shell edge filleting (Milestone M49, #4252, #4261).

use super::super::{
    primary_surfaces::{
        NurbsSurfacePatch,
        basis::{averaged_clamped_knots, collocation_matrix, solve_linear_system},
    },
    trim_extend::{
        CurveOnSurface2D, TrimKeepRegion, trim_surface_along_curve, trim_surface_with_uv_loop,
    },
};
use super::contact_build::divides_both;
use super::edge_eval::{SurfaceEdgeSide, extract_edge_curve};
use super::fillet_solver::FilletStation;
use super::surface_fillet::{FilletPath, FilletTrimType, SurfaceFilletSpec};
use crate::feature::non_parametric_base::{
    BrepBodyModel, BrepFaceModel, BrepLumpModel, BrepShellModel, BrepSurfaceModel,
};
use crate::vec3;
use serde::{Deserialize, Serialize};

const GEOM_EPS: f64 = 1e-12;
const EDGE_SNAP_TOL: f64 = 1e-5;
const COLLINEAR_TOL: f64 = 1e-9;
/// Places for each control point of a contact curve that must be on the surface.
const BOUNDARY_CHECKS: usize = 4;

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
    fillet: NurbsSurfacePatch,
    FilletPath { places, stations }: &FilletPath,
) -> Result<SurfaceFilletResult, String> {
    // A fillet that ends inside a surface cannot divide it; the report of the result tells it.
    let is_open = spec.contact.is_some() && !divides_both(spec, stations);
    let stays_open = is_open && spec.trim_type == FilletTrimType::Automatic;
    if stays_open || spec.trim_type == FilletTrimType::None {
        return Ok(untrimmed_fillet_result(fillet, None, None));
    }
    let uvs_a: Vec<_> = stations.iter().map(|s| [s.ua, s.va]).collect();
    let uvs_b: Vec<_> = stations.iter().map(|s| [s.ub, s.vb]).collect();
    let cos_a = fit_contact_cos(&spec.surface_a, &fillet, 0.0, (places, &uvs_a))?;
    let cos_b = fit_contact_cos(&spec.surface_b, &fillet, 1.0, (places, &uvs_b))?;
    if spec.trim_type == FilletTrimType::Manual {
        return fillet_with_contact_curves(fillet, cos_a, cos_b);
    }
    build_trimmed_fillet_result(spec, fillet, stations, (&uvs_a, &uvs_b), (cos_a, cos_b))
}

fn untrimmed_fillet_result(
    fillet_patch: NurbsSurfacePatch,
    contact_cos_a: Option<CurveOnSurface2D>,
    contact_cos_b: Option<CurveOnSurface2D>,
) -> SurfaceFilletResult {
    let stitched_shell = fillet_patch.to_brep_body_model();
    SurfaceFilletResult {
        fillet_patch,
        trimmed_surface_a: None,
        trimmed_surface_b: None,
        contact_cos_a,
        contact_cos_b,
        stitched_shell,
    }
}

/// The supports stay as they are, so the body of the fillet holds the two contact curves as free
/// wires. A later trim of a support selects them there.
fn fillet_with_contact_curves(
    fillet: NurbsSurfacePatch,
    cos_a: CurveOnSurface2D,
    cos_b: CurveOnSurface2D,
) -> Result<SurfaceFilletResult, String> {
    let contacts = [SurfaceEdgeSide::VMin, SurfaceEdgeSide::VMax]
        .map(|side| extract_edge_curve(&fillet, side).map(|curve| curve.to_brep_body_model()));
    let mut result = untrimmed_fillet_result(fillet, Some(cos_a), Some(cos_b));
    for contact in contacts {
        append_free_wire(&mut result.stitched_shell, contact?);
    }
    Ok(result)
}

/// Add the edges of a body of one wire to `body`.
pub(super) fn append_free_wire(body: &mut BrepBodyModel, wire: BrepBodyModel) {
    let (first_vertex, first_edge) = (body.vertices.len() as i32, body.edges.len() as i32);
    body.vertices.extend(wire.vertices);
    body.edges.extend(wire.edges.into_iter().map(|mut edge| {
        edge.start_vertex += first_vertex;
        edge.end_vertex += first_vertex;
        edge
    }));
    body.lumps.extend(wire.lumps.into_iter().map(|mut lump| {
        let edges = lump.wires.iter_mut().flat_map(|wire| &mut wire.edges);
        edges.for_each(|edge| *edge += first_edge);
        lump
    }));
}

fn build_trimmed_fillet_result(
    spec: &SurfaceFilletSpec,
    fillet: NurbsSurfacePatch,
    stations: &[FilletStation],
    (uvs_a, uvs_b): (&[[f64; 2]], &[[f64; 2]]),
    (cos_a, cos_b): (CurveOnSurface2D, CurveOnSurface2D),
) -> Result<SurfaceFilletResult, String> {
    let mid = &stations[stations.len() / 2];
    let q1 = station_corner_apex(mid)?;
    let (da, db) = (vec3::sub(q1, mid.pa), vec3::sub(q1, mid.pb));
    let ta = trim_support_surface(&spec.surface_a, uvs_a, &cos_a, (mid.ua, mid.va), da)?;
    let tb = trim_support_surface(&spec.surface_b, uvs_b, &cos_b, (mid.ub, mid.vb), db)?;
    let shell = build_stitched_shell(&ta, &fillet, &tb);
    let mut res = untrimmed_fillet_result(fillet, Some(cos_a), Some(cos_b));
    res.trimmed_surface_a = Some(ta);
    res.trimmed_surface_b = Some(tb);
    res.stitched_shell = shell;
    Ok(res)
}

fn build_stitched_shell(
    ta: &BrepBodyModel,
    fillet: &NurbsSurfacePatch,
    tb: &BrepBodyModel,
) -> BrepBodyModel {
    let faces = vec![
        ta.faces[0].clone(),
        patch_to_face(fillet),
        tb.faces[0].clone(),
    ];
    let lump = single_shell_lump(vec![0, 1, 2]);
    BrepBodyModel {
        solid: false,
        vertices: Vec::new(),
        edges: Vec::new(),
        faces,
        lumps: vec![lump],
    }
}

fn single_shell_lump(faces: Vec<i32>) -> BrepLumpModel {
    BrepLumpModel {
        shells: vec![BrepShellModel { faces }],
        wires: Vec::new(),
    }
}

fn fit_contact_cos(
    surface: &NurbsSurfacePatch,
    fillet: &NurbsSurfacePatch,
    fillet_v: f64,
    (places, uvs): (&[f64], &[[f64; 2]]),
) -> Result<CurveOnSurface2D, String> {
    if uvs.len() < 2 {
        return Err("contact COS requires at least 2 stations".into());
    }
    let (degree, knots, control_points) = fit_uv_bspline(places, uvs)?;
    let mut cos = CurveOnSurface2D {
        degree,
        control_points,
        knots,
        max_3d_residual: 0.0,
    };
    cos.max_3d_residual = measure_cos_3d_residual(surface, fillet, fillet_v, &cos, uvs.len());
    Ok(cos)
}

type FittedUvBspline = (usize, Vec<f64>, Vec<[f64; 2]>);

/// The curve has each contact at the parameter that the fillet has there. The places are not at
/// equal distances after a refinement.
fn fit_uv_bspline(places: &[f64], uvs: &[[f64; 2]]) -> Result<FittedUvBspline, String> {
    let degree = (uvs.len() - 1).min(3);
    let knots = averaged_clamped_knots(places, degree);
    let mat = collocation_matrix(places, degree, &knots);
    let rhs: Vec<[f64; 3]> = uvs.iter().map(|&[u, v]| [u, v, 0.0]).collect();
    let solved = solve_linear_system(mat, rhs).map_err(|e| e.to_string())?;
    Ok((
        degree,
        knots,
        solved.into_iter().map(|p| [p[0], p[1]]).collect(),
    ))
}

fn measure_cos_3d_residual(
    surface: &NurbsSurfacePatch,
    fillet: &NurbsSurfacePatch,
    fillet_v: f64,
    cos: &CurveOnSurface2D,
    n: usize,
) -> f64 {
    let ((u0, u1), (v0, v1)) = (fillet.u_domain(), fillet.v_domain());
    let fv = v0 + (v1 - v0) * fillet_v;
    let check_n = (n * 2).max(16);
    (0..=check_n)
        .map(|i| {
            let t = i as f64 / check_n as f64;
            let [su, sv] = cos.eval(t);
            vec3::dist(surface.eval(su, sv), fillet.eval(u0 + (u1 - u0) * t, fv))
        })
        .fold(0.0_f64, f64::max)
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
    let corner_uv = corner_uv_direction(surface, mid_uv, d_corner)?;
    let mut body = trim_at_contact(surface, cos, fillet_trim_line(surface, uvs, corner_uv))?;
    if let Some(face) = body.faces.first_mut() {
        cos.attach_to_face(face);
    }
    Ok(body)
}

fn trim_at_contact(
    surface: &NurbsSurfacePatch,
    cos: &CurveOnSurface2D,
    (contact, corners): (Vec<[f64; 2]>, [[f64; 2]; 2]),
) -> Result<BrepBodyModel, String> {
    if let Some(curve) = curved_boundary(surface, cos, &contact) {
        return Ok(trim_surface_along_curve(surface, &curve, &corners));
    }
    let uv_loop = [contact, corners.to_vec()].concat();
    trim_surface_with_uv_loop(surface, &uv_loop, TrimKeepRegion::KeepInside)
        .map_err(|e| e.to_string())
}

fn corner_uv_direction(
    surface: &NurbsSurfacePatch,
    (u, v): (f64, f64),
    d_corner: [f64; 3],
) -> Result<(f64, f64), String> {
    let (su, sv) = (surface.du(u, v), surface.dv(u, v));
    let (g11, g12, g22) = (vec3::dot(su, su), vec3::dot(su, sv), vec3::dot(sv, sv));
    let det = g11 * g22 - g12 * g12;
    if det.abs() < crate::tolerances::ULTRA_FINE_TOL {
        return Err("degenerate surface metric while computing fillet trim loop".into());
    }
    let (r1, r2) = (vec3::dot(d_corner, su), vec3::dot(d_corner, sv));
    Ok(((g22 * r1 - g12 * r2) / det, (g11 * r2 - g12 * r1) / det))
}

/// The contact curve as a boundary with its ends exactly on the sides of the surface. `None` for a
/// straight contact line, whose polygon has no other places, and for a curve that leaves the
/// surface.
fn curved_boundary(
    surface: &NurbsSurfacePatch,
    cos: &CurveOnSurface2D,
    contact: &[[f64; 2]],
) -> Option<CurveOnSurface2D> {
    let mut curve = cos.clone();
    *curve.control_points.first_mut()? = *contact.first()?;
    *curve.control_points.last_mut()? = *contact.last()?;
    let ((u0, u1), (v0, v1)) = (surface.u_domain(), surface.v_domain());
    let is_inside = |[u, v]: [f64; 2]| {
        (u0 - GEOM_EPS..=u1 + GEOM_EPS).contains(&u) && (v0 - GEOM_EPS..=v1 + GEOM_EPS).contains(&v)
    };
    let steps = BOUNDARY_CHECKS * curve.control_points.len();
    let mut places = (0..=steps).map(|i| curve.eval(i as f64 / steps as f64));
    (contact.len() > 2 && places.all(is_inside)).then_some(curve)
}

/// The contact line without its places on straight parts, and the two corners that close the loop.
fn fillet_trim_line(
    surface: &NurbsSurfacePatch,
    uvs: &[[f64; 2]],
    corner_dir: (f64, f64),
) -> (Vec<[f64; 2]>, [[f64; 2]; 2]) {
    let dom = (surface.u_domain(), surface.v_domain());
    let (u0, u1) = dom.0;
    let (v0, v1) = dom.1;
    let last = uvs[uvs.len() - 1];
    let spans_u = (last[0] - uvs[0][0]).abs() >= (last[1] - uvs[0][1]).abs();
    let snapped: Vec<_> = uvs
        .iter()
        .map(|&[u, v]| [snap_boundary(u, u0, u1), snap_boundary(v, v0, v1)])
        .collect();
    let contact = simplify_collinear_uv(&snapped);
    let ends = (contact[0], contact[contact.len() - 1]);
    (contact, trim_loop_cap(spans_u, dom, ends, corner_dir))
}

fn trim_loop_cap(
    spans_u: bool,
    ((u0, u1), (v0, v1)): ((f64, f64), (f64, f64)),
    (p0, p1): ([f64; 2], [f64; 2]),
    (du_c, dv_c): (f64, f64),
) -> [[f64; 2]; 2] {
    if spans_u {
        let kv = if dv_c < 0.0 { v1 } else { v0 };
        [[p1[0], kv], [p0[0], kv]]
    } else {
        let ku = if du_c < 0.0 { u1 } else { u0 };
        [[ku, p1[1]], [ku, p0[1]]]
    }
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
