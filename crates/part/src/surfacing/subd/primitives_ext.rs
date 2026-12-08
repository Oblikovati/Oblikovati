// SPDX-License-Identifier: GPL-2.0-only
//! Extended SubD primitive cage generators: revolve, spherified-cube sphere, and torus
//! (Milestone M49 Step 6B-3, #4257).

use super::{SubdCage, SubdError};
use crate::surfacing::primary_surfaces::{
    vec_add, vec_cross, vec_dot, vec_norm, vec_normalize, vec_scale, vec_sub,
};
use std::collections::BTreeMap;
use std::f64::consts::TAU;

/// Revolve a 3D polyline profile around `(axis_origin, axis_dir)` in `radial_segs` steps.
///
/// Points lying on the revolution axis are welded into single pole vertices with triangle caps.
///
/// Example: `let rev = subd_revolve(&[[2.0, 0.0, 0.0], [2.0, 0.0, 3.0]], [0.0; 3], [0.0, 0.0, 1.0], 8)?;`
pub fn subd_revolve(
    profile_points: &[[f64; 3]],
    axis_origin: [f64; 3],
    axis_dir: [f64; 3],
    radial_segs: usize,
) -> Result<SubdCage, SubdError> {
    if profile_points.len() < 2 {
        return Err(SubdError::InvalidCage(
            "subd_revolve requires at least 2 profile points".into(),
        ));
    }
    if radial_segs < 3 {
        return Err(SubdError::InvalidCage(format!(
            "subd_revolve radial_segs must be >= 3, got {radial_segs}"
        )));
    }
    if axis_origin.iter().any(|c| !c.is_finite())
        || profile_points.iter().flatten().any(|c| !c.is_finite())
    {
        return Err(SubdError::InvalidCage(
            "subd_revolve inputs must be finite".into(),
        ));
    }
    let axis = vec_normalize(axis_dir).ok_or_else(|| {
        SubdError::InvalidCage("subd_revolve axis_dir must be finite and non-zero".into())
    })?;

    let mut vertices: Vec<[f64; 3]> = Vec::new();
    let mut rings: Vec<Vec<usize>> = Vec::with_capacity(profile_points.len());
    for &pt in profile_points {
        let rel = vec_sub(pt, axis_origin);
        let along = vec_scale(axis, vec_dot(rel, axis));
        let radial = vec_sub(rel, along);
        if vec_norm(radial) < crate::tolerances::DIRECTION_TOL {
            let idx = vertices.len();
            vertices.push(pt);
            rings.push(vec![idx; radial_segs]);
        } else {
            let mut ring = Vec::with_capacity(radial_segs);
            for s in 0..radial_segs {
                let angle = TAU * (s as f64 / radial_segs as f64);
                let rotated = rotate_around_axis(rel, axis, angle);
                ring.push(vertices.len());
                vertices.push(vec_add(axis_origin, rotated));
            }
            rings.push(ring);
        }
    }

    let mut faces = Vec::new();
    for r in 0..(rings.len() - 1) {
        let r0 = &rings[r];
        let r1 = &rings[r + 1];
        let pole0 = r0[0] == r0[1];
        let pole1 = r1[0] == r1[1];
        if pole0 && pole1 {
            continue;
        }
        for s in 0..radial_segs {
            let sn = (s + 1) % radial_segs;
            if pole0 {
                faces.push(vec![r0[0], r1[sn], r1[s]]);
            } else if pole1 {
                faces.push(vec![r0[s], r0[sn], r1[0]]);
            } else {
                faces.push(vec![r0[s], r0[sn], r1[sn], r1[s]]);
            }
        }
    }
    SubdCage::new(vertices, faces)
}

/// Create a watertight all-quad spherified-cube `SubdCage` of radius `radius` with `segs`
/// subdivisions per cube face edge (`6 * segs * segs` quads).
///
/// Example: `let sphere = subd_sphere_cage(2.0, 4)?;`
pub fn subd_sphere_cage(radius: f64, segs: usize) -> Result<SubdCage, SubdError> {
    if !radius.is_finite() || radius <= crate::tolerances::DIRECTION_TOL {
        return Err(SubdError::InvalidCage(format!(
            "sphere radius must be finite and positive, got {radius}"
        )));
    }
    if segs == 0 {
        return Err(SubdError::InvalidCage(
            "sphere segs must be >= 1, got 0".into(),
        ));
    }
    let cube_faces: [([f64; 3], [f64; 3], [f64; 3]); 6] = [
        ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        ([0.0, 0.0, -1.0], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0]),
        ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
        ([-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0]),
        ([0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        ([0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
    ];

    let mut vertices: Vec<[f64; 3]> = Vec::new();
    let mut index_map: BTreeMap<(i64, i64, i64), usize> = BTreeMap::new();
    let mut faces = Vec::with_capacity(6 * segs * segs);

    let mut get_or_insert = |cube_pt: [f64; 3]| -> usize {
        let key = (
            (cube_pt[0] * 1e6).round() as i64,
            (cube_pt[1] * 1e6).round() as i64,
            (cube_pt[2] * 1e6).round() as i64,
        );
        if let Some(&idx) = index_map.get(&key) {
            return idx;
        }
        let unit = vec_normalize(cube_pt).unwrap_or([0.0, 0.0, 1.0]);
        let idx = vertices.len();
        vertices.push(vec_scale(unit, radius));
        index_map.insert(key, idx);
        idx
    };

    for (n, u, v) in cube_faces {
        let stride = segs + 1;
        let mut grid = Vec::with_capacity(stride * stride);
        for iu in 0..=segs {
            let su = -1.0 + 2.0 * (iu as f64 / segs as f64);
            for iv in 0..=segs {
                let sv = -1.0 + 2.0 * (iv as f64 / segs as f64);
                let pt = vec_add(n, vec_add(vec_scale(u, su), vec_scale(v, sv)));
                grid.push(get_or_insert(pt));
            }
        }
        for iu in 0..segs {
            for iv in 0..segs {
                let v00 = grid[iu * stride + iv];
                let v10 = grid[(iu + 1) * stride + iv];
                let v11 = grid[(iu + 1) * stride + (iv + 1)];
                let v01 = grid[iu * stride + (iv + 1)];
                faces.push(vec![v00, v10, v11, v01]);
            }
        }
    }
    SubdCage::new(vertices, faces)
}

/// Create a watertight all-quad torus `SubdCage` centered at the origin in the XY plane.
///
/// Example: `let torus = subd_torus_cage(5.0, 1.5, 16, 8)?;`
pub fn subd_torus_cage(
    major_r: f64,
    minor_r: f64,
    major_segs: usize,
    minor_segs: usize,
) -> Result<SubdCage, SubdError> {
    if !major_r.is_finite()
        || !minor_r.is_finite()
        || minor_r <= crate::tolerances::DIRECTION_TOL
        || major_r <= minor_r + crate::tolerances::DIRECTION_TOL
    {
        return Err(SubdError::InvalidCage(format!(
            "torus requires finite major_r > minor_r > 0, got major_r={major_r}, minor_r={minor_r}"
        )));
    }
    if major_segs < 3 || minor_segs < 3 {
        return Err(SubdError::InvalidCage(format!(
            "torus requires major_segs >= 3 and minor_segs >= 3, got ({major_segs}, {minor_segs})"
        )));
    }
    let mut vertices = Vec::with_capacity(major_segs * minor_segs);
    for i in 0..major_segs {
        let u = TAU * (i as f64 / major_segs as f64);
        let (cu, su) = (u.cos(), u.sin());
        for j in 0..minor_segs {
            let v = TAU * (j as f64 / minor_segs as f64);
            let r = major_r + minor_r * v.cos();
            vertices.push([r * cu, r * su, minor_r * v.sin()]);
        }
    }
    let mut faces = Vec::with_capacity(major_segs * minor_segs);
    for i in 0..major_segs {
        let inext = (i + 1) % major_segs;
        for j in 0..minor_segs {
            let jnext = (j + 1) % minor_segs;
            let v00 = i * minor_segs + j;
            let v10 = inext * minor_segs + j;
            let v11 = inext * minor_segs + jnext;
            let v01 = i * minor_segs + jnext;
            faces.push(vec![v00, v10, v11, v01]);
        }
    }
    SubdCage::new(vertices, faces)
}

fn rotate_around_axis(v: [f64; 3], axis: [f64; 3], angle: f64) -> [f64; 3] {
    let (c, s) = (angle.cos(), angle.sin());
    let k_cross_v = vec_cross(axis, v);
    let k_dot_v = vec_dot(axis, v);
    vec_add(
        vec_scale(v, c),
        vec_add(
            vec_scale(k_cross_v, s),
            vec_scale(axis, k_dot_v * (1.0 - c)),
        ),
    )
}
