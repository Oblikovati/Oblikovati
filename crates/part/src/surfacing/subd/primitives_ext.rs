// SPDX-License-Identifier: GPL-2.0-only
//! Extended SubD primitive cage generators: revolve, spherified-cube sphere, and torus
//! (Milestone M49 Step 6B-3, #4257).

use super::{SubdCage, SubdError};
use crate::surfacing::primary_surfaces::{
    vec_add, vec_cross, vec_dot, vec_norm, vec_normalize, vec_scale, vec_sub,
};
use crate::tolerances::DIRECTION_TOL;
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
    let sweep = CageSweep {
        angles: [0.0, TAU],
        segments: radial_segs,
    };
    subd_revolve_sweep(profile_points, axis_origin, axis_dir, sweep)
}

/// The turn of a profile: its first and last angle in radians, and its number of segments.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CageSweep {
    pub angles: [f64; 2],
    pub segments: usize,
}

impl CageSweep {
    fn turn(self) -> f64 {
        self.angles[1] - self.angles[0]
    }

    /// The last ring of a full turn is its first ring, thus the cage has no seam.
    fn is_closed(self) -> bool {
        (self.turn().abs() - TAU).abs() <= DIRECTION_TOL
    }

    fn ring_points(self) -> usize {
        self.segments + usize::from(!self.is_closed())
    }

    fn validate(self) -> Result<(), SubdError> {
        let fewest = if self.is_closed() { 3 } else { 1 };
        if self.segments < fewest {
            return Err(SubdError::InvalidCage(format!(
                "subd_revolve radial_segs must be >= {fewest}, got {}",
                self.segments
            )));
        }
        let turn = self.turn().abs();
        if !turn.is_finite() || turn <= DIRECTION_TOL || turn > TAU + DIRECTION_TOL {
            return Err(SubdError::InvalidCage(format!(
                "sweep of {} deg: expected more than 0 and at most 360 deg",
                self.turn().to_degrees()
            )));
        }
        Ok(())
    }
}

/// As [`subd_revolve`], but only from the first to the last angle of `sweep`.
///
/// Example: `let half = subd_revolve_sweep(&profile, [0.0; 3], [0.0, 0.0, 1.0], sweep)?;`
pub fn subd_revolve_sweep(
    profile_points: &[[f64; 3]],
    axis_origin: [f64; 3],
    axis_dir: [f64; 3],
    sweep: CageSweep,
) -> Result<SubdCage, SubdError> {
    let axis = validate_revolve_inputs(profile_points, axis_origin, axis_dir)?;
    sweep.validate()?;
    let (vertices, rings) = build_revolve_rings(profile_points, axis_origin, axis, sweep);
    SubdCage::new(vertices, turned_faces(&rings, sweep)?)
}

fn turned_faces(rings: &[Vec<usize>], sweep: CageSweep) -> Result<Vec<Vec<usize>>, SubdError> {
    let mut faces = build_revolve_faces(rings, sweep.segments);
    if faces.is_empty() {
        return Err(SubdError::InvalidCage(
            "subd_revolve profile is on the axis: expected a point beside it".into(),
        ));
    }
    // A turn in the other direction would show the inner side of the faces.
    if sweep.turn() < 0.0 {
        faces.iter_mut().for_each(|face| face.reverse());
    }
    Ok(faces)
}

fn validate_revolve_inputs(
    pts: &[[f64; 3]],
    origin: [f64; 3],
    dir: [f64; 3],
) -> Result<[f64; 3], SubdError> {
    if pts.len() < 2 {
        return Err(SubdError::InvalidCage(
            "subd_revolve requires at least 2 profile points".into(),
        ));
    }
    let mut coordinates = origin.iter().chain(pts.iter().flatten());
    if !coordinates.all(|c| c.is_finite()) {
        return Err(SubdError::InvalidCage(
            "subd_revolve inputs must be finite".into(),
        ));
    }
    vec_normalize(dir).ok_or_else(|| {
        SubdError::InvalidCage("subd_revolve axis_dir must be finite and non-zero".into())
    })
}

fn build_revolve_rings(
    pts: &[[f64; 3]],
    origin: [f64; 3],
    axis: [f64; 3],
    sweep: CageSweep,
) -> (Vec<[f64; 3]>, Vec<Vec<usize>>) {
    let (mut vertices, mut rings) = (Vec::new(), Vec::with_capacity(pts.len()));
    for &pt in pts {
        let rel = vec_sub(pt, origin);
        let radial = vec_sub(rel, vec_scale(axis, vec_dot(rel, axis)));
        if vec_norm(radial) < DIRECTION_TOL {
            rings.push(vec![vertices.len(); sweep.ring_points()]);
            vertices.push(pt);
        } else {
            rings.push(push_revolved_ring(&mut vertices, origin, rel, axis, sweep));
        }
    }
    (vertices, rings)
}

fn push_revolved_ring(
    vertices: &mut Vec<[f64; 3]>,
    origin: [f64; 3],
    rel: [f64; 3],
    axis: [f64; 3],
    sweep: CageSweep,
) -> Vec<usize> {
    let start = vertices.len();
    for s in 0..sweep.ring_points() {
        let angle = sweep.angles[0] + sweep.turn() * s as f64 / sweep.segments as f64;
        vertices.push(vec_add(origin, rotate_around_axis(rel, axis, angle)));
    }
    (start..vertices.len()).collect()
}

fn build_revolve_faces(rings: &[Vec<usize>], segs: usize) -> Vec<Vec<usize>> {
    let mut faces = Vec::new();
    for pair in rings.windows(2) {
        let (r0, r1) = (&pair[0], &pair[1]);
        let (p0, p1) = (r0[0] == r0[1], r1[0] == r1[1]);
        if p0 && p1 {
            continue;
        }
        for s in 0..segs {
            let sn = (s + 1) % r0.len();
            faces.push(match (p0, p1) {
                (true, _) => vec![r0[0], r1[sn], r1[s]],
                (_, true) => vec![r0[s], r0[sn], r1[0]],
                _ => vec![r0[s], r0[sn], r1[sn], r1[s]],
            });
        }
    }
    faces
}

const CUBE_FACES: [([f64; 3], [f64; 3], [f64; 3]); 6] = [
    ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
    ([0.0, 0.0, -1.0], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0]),
    ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
    ([-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0]),
    ([0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
    ([0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
];

/// Create a watertight all-quad spherified-cube `SubdCage` of radius `radius` with `segs`
/// subdivisions per cube face edge (`6 * segs * segs` quads).
///
/// Example: `let sphere = subd_sphere_cage(2.0, 4)?;`
pub fn subd_sphere_cage(radius: f64, segs: usize) -> Result<SubdCage, SubdError> {
    if !radius.is_finite() || radius <= DIRECTION_TOL {
        return Err(SubdError::InvalidCage(format!(
            "sphere radius must be finite and positive, got {radius}"
        )));
    }
    if segs == 0 {
        return Err(SubdError::InvalidCage(
            "sphere segs must be >= 1, got 0".into(),
        ));
    }
    let mut vertices = Vec::new();
    let mut index_map = BTreeMap::new();
    let mut faces = Vec::with_capacity(6 * segs * segs);
    for basis in CUBE_FACES {
        let grid = build_sphere_face_grid(basis, radius, segs, &mut vertices, &mut index_map);
        push_grid_quads(&grid, segs, &mut faces);
    }
    SubdCage::new(vertices, faces)
}

fn build_sphere_face_grid(
    (n, u, v): ([f64; 3], [f64; 3], [f64; 3]),
    radius: f64,
    segs: usize,
    vertices: &mut Vec<[f64; 3]>,
    index_map: &mut BTreeMap<(i64, i64, i64), usize>,
) -> Vec<usize> {
    let stride = segs + 1;
    let mut grid = Vec::with_capacity(stride * stride);
    for iu in 0..=segs {
        let su = -1.0 + 2.0 * (iu as f64 / segs as f64);
        for iv in 0..=segs {
            let sv = -1.0 + 2.0 * (iv as f64 / segs as f64);
            let pt = vec_add(n, vec_add(vec_scale(u, su), vec_scale(v, sv)));
            grid.push(insert_sphere_vertex(pt, radius, vertices, index_map));
        }
    }
    grid
}

fn push_grid_quads(grid: &[usize], segs: usize, faces: &mut Vec<Vec<usize>>) {
    let stride = segs + 1;
    for iu in 0..segs {
        for iv in 0..segs {
            let (i0, i1) = (iu * stride + iv, (iu + 1) * stride + iv);
            faces.push(vec![grid[i0], grid[i1], grid[i1 + 1], grid[i0 + 1]]);
        }
    }
}

fn insert_sphere_vertex(
    cube_pt: [f64; 3],
    radius: f64,
    vertices: &mut Vec<[f64; 3]>,
    index_map: &mut BTreeMap<(i64, i64, i64), usize>,
) -> usize {
    let key = (
        (cube_pt[0] * 1e6).round() as i64,
        (cube_pt[1] * 1e6).round() as i64,
        (cube_pt[2] * 1e6).round() as i64,
    );
    *index_map.entry(key).or_insert_with(|| {
        let unit = vec_normalize(cube_pt).unwrap_or([0.0, 0.0, 1.0]);
        let idx = vertices.len();
        vertices.push(vec_scale(unit, radius));
        idx
    })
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
    validate_torus_params(major_r, minor_r, major_segs, minor_segs)?;
    let vertices = torus_vertices(major_r, minor_r, major_segs, minor_segs);
    let faces = torus_faces(major_segs, minor_segs);
    SubdCage::new(vertices, faces)
}

fn validate_torus_params(
    major_r: f64,
    minor_r: f64,
    major_segs: usize,
    minor_segs: usize,
) -> Result<(), SubdError> {
    let tol = DIRECTION_TOL;
    if !major_r.is_finite() || !minor_r.is_finite() || minor_r <= tol || major_r <= minor_r + tol {
        return Err(SubdError::InvalidCage(format!(
            "torus requires finite major_r > minor_r > 0, got major_r={major_r}, minor_r={minor_r}"
        )));
    }
    if major_segs < 3 || minor_segs < 3 {
        return Err(SubdError::InvalidCage(format!(
            "torus requires major_segs >= 3 and minor_segs >= 3, got ({major_segs}, {minor_segs})"
        )));
    }
    Ok(())
}

fn torus_vertices(
    major_r: f64,
    minor_r: f64,
    major_segs: usize,
    minor_segs: usize,
) -> Vec<[f64; 3]> {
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
    vertices
}

fn torus_faces(major_segs: usize, minor_segs: usize) -> Vec<Vec<usize>> {
    let mut faces = Vec::with_capacity(major_segs * minor_segs);
    for i in 0..major_segs {
        let inext = (i + 1) % major_segs;
        for j in 0..minor_segs {
            let jnext = (j + 1) % minor_segs;
            faces.push(vec![
                i * minor_segs + j,
                inext * minor_segs + j,
                inext * minor_segs + jnext,
                i * minor_segs + jnext,
            ]);
        }
    }
    faces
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
