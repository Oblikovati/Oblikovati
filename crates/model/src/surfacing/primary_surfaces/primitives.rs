// SPDX-License-Identifier: GPL-2.0-only
//! Exact rational NURBS surface primitives (`primitive_plane`, `primitive_cylinder`,
//! `primitive_sphere`) matching `NURBS-API.md` conventions (#4251).

use super::{
    NurbsSurfacePatch, PrimarySurfaceError, orthogonal_unit, revolve::revolve_nurbs_surface,
    vec_add, vec_cross, vec_norm, vec_normalize, vec_scale,
};
use crate::surfacing::curves::NurbsCurve3D;
use std::f64::consts::{FRAC_1_SQRT_2, TAU};

/// Construct an exact bilinear (`degree 1 x 1`) NURBS planar surface patch starting at `origin`
/// with direction vectors `u_vec` (length `width`) and `v_vec` (length `height`).
///
/// Example:
/// ```ignore
/// let plane = primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 10.0, 5.0)?;
/// ```
pub fn primitive_plane(
    origin: [f64; 3],
    u_vec: [f64; 3],
    v_vec: [f64; 3],
    width: f64,
    height: f64,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    if origin.iter().any(|c| !c.is_finite()) {
        return Err(PrimarySurfaceError::InvalidInput(
            "plane origin must be finite".into(),
        ));
    }
    if !width.is_finite() || width <= 0.0 || !height.is_finite() || height <= 0.0 {
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "plane width ({width}) and height ({height}) must be positive and finite"
        )));
    }
    let u_hat = vec_normalize(u_vec)
        .ok_or_else(|| PrimarySurfaceError::InvalidInput("plane u_vec must be non-zero".into()))?;
    let v_hat = vec_normalize(v_vec)
        .ok_or_else(|| PrimarySurfaceError::InvalidInput("plane v_vec must be non-zero".into()))?;
    if vec_norm(vec_cross(u_hat, v_hat)) < 1e-9 {
        return Err(PrimarySurfaceError::DegenerateGeometry(
            "plane u_vec and v_vec must not be collinear".into(),
        ));
    }

    let du = vec_scale(u_hat, width);
    let dv = vec_scale(v_hat, height);
    let p00 = origin;
    let p10 = vec_add(origin, du);
    let p01 = vec_add(origin, dv);
    let p11 = vec_add(p10, dv);

    NurbsSurfacePatch::new(
        1,
        1,
        vec![0.0, 0.0, 1.0, 1.0],
        vec![0.0, 0.0, 1.0, 1.0],
        vec![vec![p00, p01], vec![p10, p11]],
        None,
    )
}

/// Construct an exact rational NURBS cylindrical surface (`degree 2 x 1`, `9 x 2` poles)
/// centered at `origin` along `axis` with `radius > 0` and `height > 0`.
///
/// Analytic surface area is `2 * pi * radius * height`.
///
/// Example:
/// ```ignore
/// let cyl = primitive_cylinder([0.0; 3], [0.0, 0.0, 1.0], 2.0, 5.0)?;
/// ```
pub fn primitive_cylinder(
    origin: [f64; 3],
    axis: [f64; 3],
    radius: f64,
    height: f64,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    if origin.iter().any(|c| !c.is_finite()) {
        return Err(PrimarySurfaceError::InvalidInput(
            "cylinder origin must be finite".into(),
        ));
    }
    if !radius.is_finite() || radius <= 0.0 || !height.is_finite() || height <= 0.0 {
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "cylinder radius ({radius}) and height ({height}) must be positive and finite"
        )));
    }
    let axis_hat = vec_normalize(axis).ok_or_else(|| {
        PrimarySurfaceError::InvalidInput("cylinder axis must be non-zero".into())
    })?;
    let radial_hat = orthogonal_unit(axis_hat);
    let p_start = vec_add(origin, vec_scale(radial_hat, radius));
    let p_end = vec_add(p_start, vec_scale(axis_hat, height));
    let generatrix = NurbsCurve3D::line(p_start, p_end);
    revolve_nurbs_surface(&generatrix, origin, axis_hat, TAU)
}

/// Construct an exact rational NURBS spherical surface (`degree 2 x 2`, `9 x 5` poles)
/// centered at `center` with `radius > 0`.
///
/// Analytic surface area is `4 * pi * radius^2`.
///
/// Example:
/// ```ignore
/// let sphere = primitive_sphere([0.0; 3], 3.0)?;
/// ```
pub fn primitive_sphere(
    center: [f64; 3],
    radius: f64,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    if center.iter().any(|c| !c.is_finite()) {
        return Err(PrimarySurfaceError::InvalidInput(
            "sphere center must be finite".into(),
        ));
    }
    if !radius.is_finite() || radius <= 0.0 {
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "sphere radius ({radius}) must be positive and finite"
        )));
    }
    let [cx, cy, cz] = center;
    let r = radius;
    // Exact rational quadratic semicircle meridian from south pole (0,0,-r) to north pole (0,0,+r).
    let meridian = NurbsCurve3D::from_explicit(
        2,
        vec![
            [cx, cy, cz - r],
            [cx + r, cy, cz - r],
            [cx + r, cy, cz],
            [cx + r, cy, cz + r],
            [cx, cy, cz + r],
        ],
        Some(vec![1.0, FRAC_1_SQRT_2, 1.0, FRAC_1_SQRT_2, 1.0]),
        vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0],
    )
    .map_err(PrimarySurfaceError::InvalidInput)?;
    revolve_nurbs_surface(&meridian, center, [0.0, 0.0, 1.0], TAU)
}
