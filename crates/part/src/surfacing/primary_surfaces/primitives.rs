// SPDX-License-Identifier: GPL-2.0-only
//! Exact rational NURBS surface primitives (`primitive_plane`, `primitive_cone`, `primitive_cube`,
//! `primitive_cylinder`, `primitive_sphere`, `primitive_torus`) matching `NURBS-API.md` (#4251).

use super::{
    NurbsSurfacePatch, PrimarySurfaceError, orthogonal_unit, revolve::revolve_nurbs_surface,
    vec_add, vec_cross, vec_norm, vec_normalize, vec_scale,
};
use crate::surfacing::curves::NurbsCurve3D;
use std::f64::consts::{FRAC_1_SQRT_2, TAU};

fn check_finite_pt(pt: [f64; 3], msg: &str) -> Result<(), PrimarySurfaceError> {
    if pt.iter().any(|c| !c.is_finite()) {
        return Err(PrimarySurfaceError::InvalidInput(msg.into()));
    }
    Ok(())
}

/// Construct an exact bilinear (`degree 1 x 1`) NURBS planar surface patch starting at `origin`
/// with direction vectors `u_vec` (length `width`) and `v_vec` (length `height`).
///
/// Example:
/// ```ignore
/// let plane = primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 10.0, 5.0)?;
/// ```ignore
pub fn primitive_plane(
    origin: [f64; 3],
    u_vec: [f64; 3],
    v_vec: [f64; 3],
    width: f64,
    height: f64,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let (u_hat, v_hat) = validate_plane_inputs(origin, (u_vec, v_vec), (width, height))?;
    let (du, dv) = (vec_scale(u_hat, width), vec_scale(v_hat, height));
    let (p10, p01) = (vec_add(origin, du), vec_add(origin, dv));
    let grid = vec![vec![origin, p01], vec![p10, vec_add(p10, dv)]];
    let k = vec![0.0, 0.0, 1.0, 1.0];
    NurbsSurfacePatch::new(1, 1, k.clone(), k, grid, None)
}

fn validate_plane_inputs(
    origin: [f64; 3],
    (u_vec, v_vec): ([f64; 3], [f64; 3]),
    (w, h): (f64, f64),
) -> Result<([f64; 3], [f64; 3]), PrimarySurfaceError> {
    check_finite_pt(origin, "plane origin must be finite")?;
    if !w.is_finite() || w <= 0.0 || !h.is_finite() || h <= 0.0 {
        let msg = format!("plane width ({w}) and height ({h}) must be positive and finite");
        return Err(PrimarySurfaceError::InvalidInput(msg));
    }
    let u = vec_normalize(u_vec)
        .ok_or_else(|| PrimarySurfaceError::InvalidInput("plane u_vec must be non-zero".into()))?;
    let v = vec_normalize(v_vec)
        .ok_or_else(|| PrimarySurfaceError::InvalidInput("plane v_vec must be non-zero".into()))?;
    if vec_norm(vec_cross(u, v)) < crate::tolerances::DIRECTION_TOL {
        let msg = "plane u_vec and v_vec must not be collinear".into();
        return Err(PrimarySurfaceError::DegenerateGeometry(msg));
    }
    Ok((u, v))
}

/// Construct an exact rational NURBS cylindrical surface (`degree 2 x 1`, `9 x 2` poles)
/// centered at `origin` along `axis` with `radius > 0` and `height > 0`.
///
/// Analytic surface area is `2 * pi * radius * height`.
///
/// Example:
/// ```ignore
/// let cyl = primitive_cylinder([0.0; 3], [0.0, 0.0, 1.0], 2.0, 5.0)?;
/// ```ignore
pub fn primitive_cylinder(
    origin: [f64; 3],
    axis: [f64; 3],
    radius: f64,
    height: f64,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    primitive_cylinder_swept(origin, axis, radius, height, TAU)
}

pub(super) fn primitive_cylinder_swept(
    origin: [f64; 3],
    axis: [f64; 3],
    radius: f64,
    height: f64,
    sweep_rad: f64,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    check_finite_pt(origin, "cylinder origin must be finite")?;
    if !radius.is_finite() || radius <= 0.0 || !height.is_finite() || height <= 0.0 {
        let msg =
            format!("cylinder radius ({radius}) and height ({height}) must be positive and finite");
        return Err(PrimarySurfaceError::InvalidInput(msg));
    }
    let ax = vec_normalize(axis).ok_or_else(|| {
        PrimarySurfaceError::InvalidInput("cylinder axis must be non-zero".into())
    })?;
    let p_start = vec_add(origin, vec_scale(orthogonal_unit(ax), radius));
    let generatrix = NurbsCurve3D::line(p_start, vec_add(p_start, vec_scale(ax, height)));
    revolve_nurbs_surface(&generatrix, origin, ax, sweep_rad)
}

/// Construct an exact rational NURBS spherical surface (`degree 2 x 2`, `9 x 5` poles)
/// centered at `center` with `radius > 0`.
///
/// Analytic surface area is `4 * pi * radius^2`.
///
/// Example:
/// ```ignore
/// let sphere = primitive_sphere([0.0; 3], 3.0)?;
/// ```ignore
pub fn primitive_sphere(
    center: [f64; 3],
    radius: f64,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    primitive_sphere_swept(center, radius, TAU)
}

pub(super) fn primitive_sphere_swept(
    center: [f64; 3],
    r: f64,
    sweep_rad: f64,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    check_finite_pt(center, "sphere center must be finite")?;
    if !r.is_finite() || r <= 0.0 {
        let msg = format!("sphere radius ({r}) must be positive and finite");
        return Err(PrimarySurfaceError::InvalidInput(msg));
    }
    let meridian = sphere_meridian(center, r)?;
    revolve_nurbs_surface(&meridian, center, [0.0, 0.0, 1.0], sweep_rad)
}

fn sphere_meridian([cx, cy, cz]: [f64; 3], r: f64) -> Result<NurbsCurve3D, PrimarySurfaceError> {
    let pts = vec![
        [cx, cy, cz - r],
        [cx + r, cy, cz - r],
        [cx + r, cy, cz],
        [cx + r, cy, cz + r],
        [cx, cy, cz + r],
    ];
    let w = Some(vec![1.0, FRAC_1_SQRT_2, 1.0, FRAC_1_SQRT_2, 1.0]);
    let knots = vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0];
    NurbsCurve3D::from_explicit(2, pts, w, knots).map_err(PrimarySurfaceError::InvalidInput)
}

/// Construct an exact rational NURBS conical or frustum surface (`degree 2 x 1`, `9 x 2` poles)
/// centered at `origin` along `axis` with `bottom_radius >= 0`, `top_radius >= 0` (not both 0),
/// and `height > 0`.
///
/// Analytic lateral area is `pi * (bottom_radius + top_radius) * hypot(height, bottom_radius - top_radius)`.
pub fn primitive_cone(
    origin: [f64; 3],
    axis: [f64; 3],
    bottom_radius: f64,
    top_radius: f64,
    height: f64,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    primitive_cone_swept(origin, axis, (bottom_radius, top_radius), height, TAU)
}

pub(super) fn primitive_cone_swept(
    origin: [f64; 3],
    axis: [f64; 3],
    (r_bot, r_top): (f64, f64),
    height: f64,
    sweep_rad: f64,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let ax = validate_cone_inputs(origin, axis, (r_bot, r_top), height)?;
    let rad = orthogonal_unit(ax);
    let p_bot = vec_add(origin, vec_scale(rad, r_bot));
    let p_top = vec_add(
        vec_add(origin, vec_scale(ax, height)),
        vec_scale(rad, r_top),
    );
    revolve_nurbs_surface(&NurbsCurve3D::line(p_bot, p_top), origin, ax, sweep_rad)
}

fn validate_cone_inputs(
    origin: [f64; 3],
    axis: [f64; 3],
    (rb, rt): (f64, f64),
    h: f64,
) -> Result<[f64; 3], PrimarySurfaceError> {
    check_finite_pt(origin, "cone origin must be finite")?;
    if !rb.is_finite() || rb < 0.0 || !rt.is_finite() || rt < 0.0 || (rb == 0.0 && rt == 0.0) {
        let msg = format!(
            "cone bottom_radius ({rb}) and top_radius ({rt}) must be finite, non-negative, and not both zero"
        );
        return Err(PrimarySurfaceError::InvalidInput(msg));
    }
    if !h.is_finite() || h <= 0.0 {
        let msg = format!("cone height ({h}) must be positive and finite");
        return Err(PrimarySurfaceError::InvalidInput(msg));
    }
    vec_normalize(axis)
        .ok_or_else(|| PrimarySurfaceError::InvalidInput("cone axis must be non-zero".into()))
}

/// Construct an exact rational NURBS toroidal surface (`degree 2 x 2`, `9 x 9` poles)
/// centered at `center` around `axis` with `major_radius > minor_radius > 0`.
///
/// Analytic surface area is `4 * pi^2 * major_radius * minor_radius`.
pub fn primitive_torus(
    center: [f64; 3],
    axis: [f64; 3],
    major_radius: f64,
    minor_radius: f64,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    primitive_torus_swept(center, axis, (major_radius, minor_radius), TAU)
}

pub(super) fn primitive_torus_swept(
    center: [f64; 3],
    axis: [f64; 3],
    (major_r, minor_r): (f64, f64),
    sweep_rad: f64,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    check_finite_pt(center, "torus center must be finite")?;
    if !major_r.is_finite() || !minor_r.is_finite() || minor_r <= 0.0 || minor_r >= major_r {
        let msg = format!(
            "torus minor radius must be smaller than the major radius and more than 0: got minor_radius ({minor_r}) and major_radius ({major_r}) in cm"
        );
        return Err(PrimarySurfaceError::InvalidInput(msg));
    }
    let ax = vec_normalize(axis)
        .ok_or_else(|| PrimarySurfaceError::InvalidInput("torus axis must be non-zero".into()))?;
    let generatrix = torus_generatrix(center, ax, major_r, minor_r)?;
    revolve_nurbs_surface(&generatrix, center, ax, sweep_rad)
}

const CIRCLE_OFFSETS: [(f64, f64); 9] = [
    (1.0, 0.0),
    (1.0, 1.0),
    (0.0, 1.0),
    (-1.0, 1.0),
    (-1.0, 0.0),
    (-1.0, -1.0),
    (0.0, -1.0),
    (1.0, -1.0),
    (1.0, 0.0),
];

const CIRCLE_KNOTS: [f64; 12] = [
    0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0,
];

fn torus_generatrix(
    center: [f64; 3],
    axis_hat: [f64; 3],
    major_r: f64,
    r: f64,
) -> Result<NurbsCurve3D, PrimarySurfaceError> {
    let rad = orthogonal_unit(axis_hat);
    let tc = vec_add(center, vec_scale(rad, major_r));
    let pts = CIRCLE_OFFSETS
        .map(|(dr, da)| torus_circle_point(tc, rad, axis_hat, (dr * r, da * r)))
        .to_vec();
    let w = FRAC_1_SQRT_2;
    let weights = Some(vec![1.0, w, 1.0, w, 1.0, w, 1.0, w, 1.0]);
    NurbsCurve3D::from_explicit(2, pts, weights, CIRCLE_KNOTS.to_vec())
        .map_err(PrimarySurfaceError::InvalidInput)
}

fn torus_circle_point(
    tc: [f64; 3],
    rad: [f64; 3],
    axis_hat: [f64; 3],
    (dr, da): (f64, f64),
) -> [f64; 3] {
    vec_add(tc, vec_add(vec_scale(rad, dr), vec_scale(axis_hat, da)))
}

/// Construct a 6-face closed NURBS box primitive starting at `origin = [x0, y0, z0]` with
/// positive extents `(size_x, size_y, size_z)` and outward-pointing face normals.
///
/// Analytic total surface area is `2 * (size_x * size_y + size_y * size_z + size_z * size_x)`.
///
/// Example:
/// ```ignore
/// let faces = primitive_cube([0.0; 3], 4.0, 3.0, 2.0)?;
/// assert_eq!(faces.len(), 6);
/// ```ignore
pub fn primitive_cube(
    origin: [f64; 3],
    sx: f64,
    sy: f64,
    sz: f64,
) -> Result<Vec<NurbsSurfacePatch>, PrimarySurfaceError> {
    check_finite_pt(origin, "cube origin must be finite")?;
    if [sx, sy, sz].iter().any(|&s| !s.is_finite() || s <= 0.0) {
        let msg = format!("cube sizes ({sx}, {sy}, {sz}) must be positive and finite");
        return Err(PrimarySurfaceError::InvalidInput(msg));
    }
    cube_face_specs(origin, sx, sy, sz)
        .into_iter()
        .map(|(o, u, v, w, h)| primitive_plane(o, u, v, w, h))
        .collect()
}

type CubeFaceSpec = ([f64; 3], [f64; 3], [f64; 3], f64, f64);

fn cube_face_specs([x, y, z]: [f64; 3], sx: f64, sy: f64, sz: f64) -> [CubeFaceSpec; 6] {
    [
        ([x, y, z], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0], sy, sx),
        ([x, y, z + sz], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], sx, sy),
        ([x, y, z], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], sx, sz),
        ([x, y + sy, z], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], sz, sx),
        ([x, y, z], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0], sz, sy),
        ([x + sx, y, z], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], sy, sz),
    ]
}
