// SPDX-License-Identifier: GPL-2.0-only
//! Option-aware NURBS primitive builders supporting `degree`, `spans`, `sweep`, planar `caps`,
//! and 6-face `primitive_cube` options (S1, S2, S3; #4251).

use super::{
    NurbsSurfacePatch, PrimarySurfaceError,
    no_pole_sphere::no_pole_sphere,
    orthogonal_unit,
    primitives::{
        primitive_cone, primitive_cone_swept, primitive_cube, primitive_cylinder,
        primitive_cylinder_swept, primitive_plane, primitive_sphere_swept, primitive_torus_swept,
    },
    primitives_caps::append_planar_cap,
    vec_add, vec_normalize, vec_scale,
};
use crate::feature::non_parametric_base::{
    BrepBodyModel, BrepFaceModel, BrepLumpModel, BrepShellModel, BrepSurfaceModel,
};
use crate::surfacing::{MAX_DEGREE, align_rebuild::rebuild_surface};
use std::f64::consts::TAU;

fn validate_degree_spans(
    degree: Option<usize>,
    spans: Option<usize>,
) -> Result<(), PrimarySurfaceError> {
    if let Some(d) = degree
        && !(1..=MAX_DEGREE).contains(&d)
    {
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "primitive degree ({d}) must be in 1..={MAX_DEGREE}"
        )));
    }
    if let Some(s) = spans
        && !(1..=64).contains(&s)
    {
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "primitive spans ({s}) must be in 1..=64"
        )));
    }
    Ok(())
}

fn resolve_sweep_rad(sweep_deg: Option<f64>) -> Result<f64, PrimarySurfaceError> {
    let Some(deg) = sweep_deg else {
        return Ok(TAU);
    };
    if !deg.is_finite() || !(0.1..=360.0).contains(&deg) {
        let msg = format!("primitive sweep ({deg}) must be finite and in 0.1..=360.0 degrees");
        return Err(PrimarySurfaceError::InvalidInput(msg));
    }
    Ok(deg.to_radians().min(TAU))
}

fn validate_caps(caps: Option<u8>) -> Result<u8, PrimarySurfaceError> {
    match caps {
        None => Ok(0),
        Some(c) if c <= 2 => Ok(c),
        Some(c) => Err(PrimarySurfaceError::InvalidInput(format!(
            "primitive caps ({c}) must be 0, 1, or 2"
        ))),
    }
}

fn maybe_rebuild_patch(
    patch: NurbsSurfacePatch,
    degree: Option<usize>,
    spans: Option<usize>,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    validate_degree_spans(degree, spans)?;
    if degree.is_none() && spans.is_none() {
        return Ok(patch);
    }
    let (u_deg, v_deg) = (
        degree.unwrap_or(patch.u_degree),
        degree.unwrap_or(patch.v_degree),
    );
    let (u_spans, v_spans) = (spans.unwrap_or(1), spans.unwrap_or(1));
    rebuild_surface(&patch, u_deg, v_deg, u_spans, v_spans)
        .map(|res| res.patch)
        .map_err(PrimarySurfaceError::InvalidInput)
}

/// Construct a planar NURBS primitive with optional `degree` and `spans`.
pub fn primitive_plane_with_options(
    origin: [f64; 3],
    u_vec: [f64; 3],
    v_vec: [f64; 3],
    width: f64,
    height: f64,
    degree: Option<usize>,
    spans: Option<usize>,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let base = primitive_plane(origin, u_vec, v_vec, width, height)?;
    maybe_rebuild_patch(base, degree, spans)
}

/// Construct a spherical NURBS primitive with optional `degree`, `spans`, and `sweep` (degrees).
pub fn primitive_sphere_with_options(
    center: [f64; 3],
    radius: f64,
    degree: Option<usize>,
    spans: Option<usize>,
    sweep_deg: Option<f64>,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let sweep_rad = resolve_sweep_rad(sweep_deg)?;
    let patch = primitive_sphere_swept(center, radius, sweep_rad)?;
    maybe_rebuild_patch(patch, degree, spans)
}

/// Construct a toroidal NURBS primitive with optional `degree`, `spans`, and `sweep` (degrees).
pub fn primitive_torus_with_options(
    center: [f64; 3],
    axis: [f64; 3],
    major_radius: f64,
    minor_radius: f64,
    degree: Option<usize>,
    spans: Option<usize>,
    sweep_deg: Option<f64>,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let sweep_rad = resolve_sweep_rad(sweep_deg)?;
    let patch = primitive_torus_swept(center, axis, (major_radius, minor_radius), sweep_rad)?;
    maybe_rebuild_patch(patch, degree, spans)
}

/// Construct a 6-face NURBS cube `BrepBodyModel` with optional `degree` and `spans`.
pub fn primitive_cube_with_options(
    origin: [f64; 3],
    size_x: f64,
    size_y: f64,
    size_z: f64,
    degree: Option<usize>,
    spans: Option<usize>,
) -> Result<BrepBodyModel, PrimarySurfaceError> {
    validate_degree_spans(degree, spans)?;
    let faces = primitive_cube(origin, size_x, size_y, size_z)?
        .into_iter()
        .map(|p| maybe_rebuild_patch(p, degree, spans).map(bspline_face))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(cube_shell_body(faces))
}

/// The closed shell of the six patches of a sphere without poles.
///
/// Example: `no_pole_sphere_body([0.0; 3], 2.5)?.faces.len() == 6`.
pub(crate) fn no_pole_sphere_body(
    center: [f64; 3],
    radius: f64,
) -> Result<BrepBodyModel, PrimarySurfaceError> {
    let patches = no_pole_sphere(center, radius)?;
    Ok(cube_shell_body(
        patches.into_iter().map(bspline_face).collect(),
    ))
}

fn bspline_face(p: NurbsSurfacePatch) -> BrepFaceModel {
    BrepFaceModel {
        surface: BrepSurfaceModel {
            kind: "bspline".to_string(),
            bspline: Some(p.to_bspline_surface_model()),
            ..Default::default()
        },
        ..Default::default()
    }
}

fn cube_shell_body(faces: Vec<BrepFaceModel>) -> BrepBodyModel {
    let shells = vec![BrepShellModel {
        faces: vec![0, 1, 2, 3, 4, 5],
    }];
    BrepBodyModel {
        solid: false,
        vertices: Vec::new(),
        edges: Vec::new(),
        faces,
        lumps: vec![BrepLumpModel {
            shells,
            wires: Vec::new(),
        }],
    }
}

/// Construct a cylindrical NURBS `BrepBodyModel` with optional `degree`, `spans`, `sweep` (deg),
/// and planar `caps` (`0`, `1` bottom cap, `2` bottom + top caps).
#[allow(clippy::too_many_arguments)]
pub fn primitive_cylinder_with_options(
    origin: [f64; 3],
    axis: [f64; 3],
    radius: f64,
    height: f64,
    degree: Option<usize>,
    spans: Option<usize>,
    sweep_deg: Option<f64>,
    caps: Option<u8>,
) -> Result<BrepBodyModel, PrimarySurfaceError> {
    let (sw, n) = (resolve_sweep_rad(sweep_deg)?, validate_caps(caps)?);
    let base = match sweep_deg {
        None => primitive_cylinder(origin, axis, radius, height)?,
        Some(_) => primitive_cylinder_swept(origin, axis, radius, height, sw)?,
    };
    let mut body = maybe_rebuild_patch(base, degree, spans)?.to_brep_body_model();
    append_end_caps(&mut body, (origin, axis), (radius, radius, height), (sw, n));
    Ok(body)
}

/// Construct a conical NURBS `BrepBodyModel` with optional `degree`, `spans`, `sweep` (deg),
/// and planar `caps` (`0`, `1`, or `2` on non-zero-radius ends).
#[allow(clippy::too_many_arguments)]
pub fn primitive_cone_with_options(
    origin: [f64; 3],
    axis: [f64; 3],
    r_bot: f64,
    r_top: f64,
    height: f64,
    degree: Option<usize>,
    spans: Option<usize>,
    sweep_deg: Option<f64>,
    caps: Option<u8>,
) -> Result<BrepBodyModel, PrimarySurfaceError> {
    let (sw, n) = (resolve_sweep_rad(sweep_deg)?, validate_caps(caps)?);
    let base = match sweep_deg {
        None => primitive_cone(origin, axis, r_bot, r_top, height)?,
        Some(_) => primitive_cone_swept(origin, axis, (r_bot, r_top), height, sw)?,
    };
    let mut body = maybe_rebuild_patch(base, degree, spans)?.to_brep_body_model();
    append_end_caps(&mut body, (origin, axis), (r_bot, r_top, height), (sw, n));
    Ok(body)
}

fn append_end_caps(
    body: &mut BrepBodyModel,
    (origin, axis): ([f64; 3], [f64; 3]),
    (r_bot, r_top, height): (f64, f64, f64),
    (sw, n): (f64, u8),
) {
    let ax = vec_normalize(axis).unwrap_or([0.0, 0.0, 1.0]);
    let rad = orthogonal_unit(ax);
    let mut added = 0u8;
    if r_bot > crate::tolerances::DIRECTION_TOL && added < n {
        let neg = [-ax[0], -ax[1], -ax[2]];
        append_planar_cap(body, (origin, neg, ax, rad), (r_bot, sw));
        added += 1;
    }
    if r_top > crate::tolerances::DIRECTION_TOL && added < n {
        let top = vec_add(origin, vec_scale(ax, height));
        append_planar_cap(body, (top, ax, ax, rad), (r_top, sw));
    }
}
