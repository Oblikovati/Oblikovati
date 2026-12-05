// SPDX-License-Identifier: GPL-2.0-only
//! Helper geometry builders for `owner_surfacing_builders_ext.rs` (#4250, #4258, #4259).

use super::super::SurfacingToolSession;
use oblikovati_model::surfacing::{
    BlendBetweenCurvesOptions, ContinuityOrder, NurbsCurve3D,
    keypoint_curves::{keypoint_arc_three_point, keypoint_circle, keypoint_line},
    mesh::TriangleMesh,
    primary_surfaces::NurbsSurfacePatch,
};

pub(in super::super) fn blend_curve_options_from_session(
    session: &SurfacingToolSession,
) -> Result<BlendBetweenCurvesOptions, String> {
    let parse_cont = |key: &str| -> Result<ContinuityOrder, String> {
        Ok(match session.usize_param(key, 0, 3)? {
            0 => ContinuityOrder::G0Position,
            1 => ContinuityOrder::G1Tangent,
            2 => ContinuityOrder::G2Curvature,
            _ => ContinuityOrder::G3CurvatureRate,
        })
    };
    let start_continuity = parse_cont("start_continuity")?;
    let end_continuity = parse_cont("end_continuity")?;
    let start_scale = session.positive("start_scale")?;
    let end_scale = session.positive("end_scale")?;
    let flip_start = session.params.get("flip_start").copied().unwrap_or(0.0) != 0.0;
    let flip_end = session.params.get("flip_end").copied().unwrap_or(0.0) != 0.0;
    Ok(BlendBetweenCurvesOptions {
        continuity: None,
        scale: None,
        start_continuity: Some(start_continuity),
        end_continuity: Some(end_continuity),
        start_scale: Some(start_scale),
        end_scale: Some(end_scale),
        flip_start,
        flip_end,
        end_a: None,
        end_b: None,
    })
}

pub(super) fn build_keypoint_from_points(
    kind: usize,
    pts: &[[f64; 3]],
) -> Result<NurbsCurve3D, String> {
    let first = pts[0];
    let last = *pts
        .last()
        .ok_or_else(|| "keypoint curve requires points".to_string())?;
    match kind {
        0 => keypoint_line(first, last),
        1 if pts.len() >= 3 => keypoint_arc_three_point(pts[0], pts[1], pts[2]),
        1 => keypoint_line(first, pts[1]),
        _ => {
            let dx = pts[1][0] - first[0];
            let dy = pts[1][1] - first[1];
            let dz = pts[1][2] - first[2];
            let radius = (dx * dx + dy * dy + dz * dz).sqrt().max(1e-3);
            keypoint_circle(first, [0.0, 0.0, 1.0], radius)
        }
    }
}

pub(super) fn sample_cubic_curve(
    origin: [f64; 3],
    len: f64,
    height: f64,
) -> Result<NurbsCurve3D, String> {
    NurbsCurve3D::from_cvs(
        3,
        vec![
            origin,
            [origin[0] + len / 3.0, origin[1], origin[2] + height],
            [origin[0] + 2.0 * len / 3.0, origin[1], origin[2] - height],
            [origin[0] + len, origin[1], origin[2]],
        ],
        None,
    )
}

pub(super) fn cubic_patch(
    origin: [f64; 3],
    width: f64,
    height: f64,
) -> Result<NurbsSurfacePatch, String> {
    let mut grid = vec![vec![[0.0; 3]; 4]; 4];
    for (iu, row) in grid.iter_mut().enumerate() {
        for (iv, pt) in row.iter_mut().enumerate() {
            *pt = [
                origin[0] + width * (iu as f64 / 3.0),
                origin[1] + height * (iv as f64 / 3.0),
                origin[2],
            ];
        }
    }
    let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    NurbsSurfacePatch::new(3, 3, knots.clone(), knots, grid, None).map_err(|e| e.to_string())
}

pub(in super::super) fn tessellate_patch_to_mesh(
    patch: &NurbsSurfacePatch,
    resolution: usize,
    max_edge_length: f64,
) -> TriangleMesh {
    let (u0, u1) = patch.u_domain();
    let (v0, v1) = patch.v_domain();
    let p00 = patch.eval(u0, v0);
    let p10 = patch.eval(u1, v0);
    let p01 = patch.eval(u0, v1);
    let u_len = ((p10[0] - p00[0]).powi(2) + (p10[1] - p00[1]).powi(2) + (p10[2] - p00[2]).powi(2))
        .sqrt();
    let v_len = ((p01[0] - p00[0]).powi(2) + (p01[1] - p00[1]).powi(2) + (p01[2] - p00[2]).powi(2))
        .sqrt();
    let nu = resolution
        .max(((u_len / max_edge_length).ceil() as usize) + 1)
        .clamp(3, 65);
    let nv = resolution
        .max(((v_len / max_edge_length).ceil() as usize) + 1)
        .clamp(3, 65);
    let mut vertices = Vec::with_capacity(nu * nv);
    for iv in 0..nv {
        let v = v0 + (v1 - v0) * (iv as f64 / (nv - 1) as f64);
        for iu in 0..nu {
            let u = u0 + (u1 - u0) * (iu as f64 / (nu - 1) as f64);
            vertices.push(patch.eval(u, v));
        }
    }
    let mut triangles = Vec::with_capacity((nu - 1) * (nv - 1) * 2);
    for iv in 0..(nv - 1) {
        for iu in 0..(nu - 1) {
            let a = iv * nu + iu;
            let b = a + 1;
            let c = a + nu;
            let d = c + 1;
            triangles.push([a, b, d]);
            triangles.push([a, d, c]);
        }
    }
    TriangleMesh {
        vertices,
        triangles,
    }
}

pub(super) fn sample_grid_mesh(
    origin: [f64; 3],
    size: f64,
    grid_n: usize,
    with_hole: bool,
) -> TriangleMesh {
    let mut vertices = Vec::with_capacity(grid_n * grid_n);
    for iy in 0..grid_n {
        for ix in 0..grid_n {
            let u = ix as f64 / (grid_n - 1) as f64;
            let v = iy as f64 / (grid_n - 1) as f64;
            let bump = if with_hole {
                0.0
            } else {
                0.25 * (std::f64::consts::PI * u).sin() * (std::f64::consts::PI * v).sin()
            };
            vertices.push([
                origin[0] + u * size,
                origin[1] + v * size,
                origin[2] + bump,
            ]);
        }
    }
    let mut triangles = Vec::new();
    for iy in 0..(grid_n - 1) {
        for ix in 0..(grid_n - 1) {
            if with_hole && ix == 1 && iy == 1 {
                continue;
            }
            let a = iy * grid_n + ix;
            let b = a + 1;
            let c = a + grid_n;
            let d = c + 1;
            triangles.push([a, b, d]);
            triangles.push([a, d, c]);
        }
    }
    TriangleMesh {
        vertices,
        triangles,
    }
}
