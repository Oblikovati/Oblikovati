// SPDX-License-Identifier: GPL-2.0-only
//! Primary Class-A NURBS surface generation: tensor-product `NurbsSurfacePatch`, Skin (loft),
//! Square (Coons patch), Monorail/Birail sweep, Revolve, and exact NURBS Primitives
//! (Milestone M49 P1, #4251).

pub(crate) mod basis;
mod closest_point;
mod compat;
pub mod coons;
pub mod options;
pub mod patch;
pub mod primitives;
mod primitives_caps;
pub mod primitives_ext;
pub mod rail;
pub mod revolve;
pub mod skin;

#[cfg(test)]
mod skin_crown_tests;
#[cfg(test)]
mod tests;

pub(crate) use compat::make_curves_compatible;
pub use coons::{
    SquareBoundarySpec, apply_boundary_tangent_angle, square_coons_patch,
    square_patch_from_boundaries,
};
pub use options::{
    PrimitivesOptionWindowState, RevolveAxisOption, RevolveOptionWindowState, RevolveSurfaceType,
    SpherePrimitiveType, SquareBlendType, SquareBoundaryRow, SquareOptionWindowState,
    TorusPrimitiveOptions,
};
pub use patch::NurbsSurfacePatch;
pub use primitives::{
    primitive_cone, primitive_cube, primitive_cube_bicubic, primitive_cube_brep_body,
    primitive_cylinder, primitive_plane, primitive_sphere, primitive_sphere_no_pole,
    primitive_torus,
};
pub use primitives_ext::{
    primitive_cone_with_options, primitive_cube_with_options, primitive_cylinder_with_options,
    primitive_plane_with_options, primitive_sphere_with_options, primitive_torus_with_options,
};
pub use rail::{RailOptions, RailTransformControl, rail_surface, rail_surface_multi};
pub use revolve::revolve_nurbs_surface;
pub use skin::{
    SkinCrownMode, SkinFlowControl, SkinOptions, SkinTopology, skin_surface,
    skin_surface_with_options,
};

use std::fmt;

/// Error returned by primary NURBS surface builders and patch validation.
#[derive(Clone, Debug, PartialEq)]
pub enum PrimarySurfaceError {
    InvalidInput(String),
    CornerMismatch {
        corner: &'static str,
        distance: f64,
        tolerance: f64,
    },
    DegenerateGeometry(String),
}

impl fmt::Display for PrimarySurfaceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput(msg) => write!(f, "invalid primary surface input: {msg}"),
            Self::CornerMismatch {
                corner,
                distance,
                tolerance,
            } => write!(
                f,
                "Coons boundary corner {corner} does not close (gap {distance:.3e} > tolerance {tolerance:.3e})"
            ),
            Self::DegenerateGeometry(msg) => write!(f, "degenerate surface geometry: {msg}"),
        }
    }
}

impl std::error::Error for PrimarySurfaceError {}

pub(crate) fn vec_add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub(crate) fn vec_sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(crate) fn vec_scale(a: [f64; 3], s: f64) -> [f64; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}

pub(crate) fn vec_dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(crate) fn vec_cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub(crate) fn vec_norm(a: [f64; 3]) -> f64 {
    vec_dot(a, a).sqrt()
}

pub(crate) fn vec_dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    vec_norm(vec_sub(a, b))
}

pub(crate) fn vec_normalize(a: [f64; 3]) -> Option<[f64; 3]> {
    let n = vec_norm(a);
    if !n.is_finite() || n < crate::tolerances::SINGULARITY_TOL {
        return None;
    }
    Some([a[0] / n, a[1] / n, a[2] / n])
}

/// Build an arbitrary unit vector orthogonal to unit vector `dir`.
pub(crate) fn orthogonal_unit(dir: [f64; 3]) -> [f64; 3] {
    let candidate = if dir[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    vec_normalize(vec_cross(dir, candidate)).unwrap_or([0.0, 0.0, 1.0])
}
