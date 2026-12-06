// SPDX-License-Identifier: GPL-2.0-only
//! Option-aware NURBS primitive builders supporting `degree`, `spans`, `sweep`, planar `caps`,
//! and 6-face `primitive_cube` options (S1, S2, S3; #4251).

use super::{
    NurbsSurfacePatch, PrimarySurfaceError, orthogonal_unit,
    primitives::{
        primitive_cone, primitive_cube, primitive_cylinder, primitive_plane, primitive_sphere,
        primitive_torus,
    },
    primitives_caps::append_planar_cap,
    revolve::revolve_nurbs_surface,
    vec_add, vec_normalize, vec_scale,
};
use crate::feature::non_parametric_base::{
    BrepBodyModel, BrepFaceModel, BrepLumpModel, BrepShellModel, BrepSurfaceModel,
};
use crate::surfacing::align_rebuild::rebuild_surface;
use crate::surfacing::curves::NurbsCurve3D;
use std::f64::consts::{FRAC_1_SQRT_2, TAU};

fn validate_degree_spans(
    degree: Option<usize>,
    spans: Option<usize>,
) -> Result<(), PrimarySurfaceError> {
    if let Some(d) = degree
        && !(1..=7).contains(&d)
    {
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "primitive degree ({d}) must be in 1..=7"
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
    match sweep_deg {
        None => Ok(TAU),
        Some(deg) => {
            if !deg.is_finite() || !(0.1..=360.0).contains(&deg) {
                return Err(PrimarySurfaceError::InvalidInput(format!(
                    "primitive sweep ({deg}) must be finite and in 0.1..=360.0 degrees"
                )));
            }
            Ok(deg.to_radians().min(TAU))
        }
    }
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
    let u_deg = degree.unwrap_or(patch.u_degree);
    let v_deg = degree.unwrap_or(patch.v_degree);
    let u_spans = spans.unwrap_or(1);
    let v_spans = spans.unwrap_or(1);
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
    let patch = if (sweep_rad - TAU).abs() < crate::tolerances::DIRECTION_TOL {
        primitive_sphere(center, radius)?
    } else {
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
        revolve_nurbs_surface(&meridian, center, [0.0, 0.0, 1.0], sweep_rad)?
    };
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
    let patch = if (sweep_rad - TAU).abs() < crate::tolerances::DIRECTION_TOL {
        primitive_torus(center, axis, major_radius, minor_radius)?
    } else {
        if center.iter().any(|c| !c.is_finite()) {
            return Err(PrimarySurfaceError::InvalidInput(
                "torus center must be finite".into(),
            ));
        }
        if !major_radius.is_finite()
            || major_radius <= 0.0
            || !minor_radius.is_finite()
            || minor_radius <= 0.0
            || minor_radius >= major_radius
        {
            return Err(PrimarySurfaceError::InvalidInput(format!(
                "torus major_radius ({major_radius}) and minor_radius ({minor_radius}) must be finite with major_radius > minor_radius > 0"
            )));
        }
        let axis_hat = vec_normalize(axis).ok_or_else(|| {
            PrimarySurfaceError::InvalidInput("torus axis must be non-zero".into())
        })?;
        let radial_hat = orthogonal_unit(axis_hat);
        let tube_center = vec_add(center, vec_scale(radial_hat, major_radius));
        let r = minor_radius;
        let pt = |dr: f64, da: f64| {
            vec_add(
                tube_center,
                vec_add(vec_scale(radial_hat, dr), vec_scale(axis_hat, da)),
            )
        };
        let w = FRAC_1_SQRT_2;
        let generatrix = NurbsCurve3D::from_explicit(
            2,
            vec![
                pt(r, 0.0),
                pt(r, r),
                pt(0.0, r),
                pt(-r, r),
                pt(-r, 0.0),
                pt(-r, -r),
                pt(0.0, -r),
                pt(r, -r),
                pt(r, 0.0),
            ],
            Some(vec![1.0, w, 1.0, w, 1.0, w, 1.0, w, 1.0]),
            vec![
                0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0,
            ],
        )
        .map_err(PrimarySurfaceError::InvalidInput)?;
        revolve_nurbs_surface(&generatrix, center, axis_hat, sweep_rad)?
    };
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
    let patches = primitive_cube(origin, size_x, size_y, size_z)?;
    let mut faces = Vec::with_capacity(6);
    for patch in patches {
        let p = maybe_rebuild_patch(patch, degree, spans)?;
        faces.push(BrepFaceModel {
            surface: BrepSurfaceModel {
                kind: "bspline".to_string(),
                bspline: Some(p.to_bspline_surface_model()),
                ..Default::default()
            },
            ..Default::default()
        });
    }
    Ok(BrepBodyModel {
        solid: false,
        vertices: Vec::new(),
        edges: Vec::new(),
        faces,
        lumps: vec![BrepLumpModel {
            shells: vec![BrepShellModel {
                faces: vec![0, 1, 2, 3, 4, 5],
            }],
            wires: Vec::new(),
        }],
    })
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
    let sweep_rad = resolve_sweep_rad(sweep_deg)?;
    let cap_count = validate_caps(caps)?;
    let base = if (sweep_rad - TAU).abs() < crate::tolerances::DIRECTION_TOL {
        primitive_cylinder(origin, axis, radius, height)?
    } else {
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
        revolve_nurbs_surface(
            &NurbsCurve3D::line(p_start, p_end),
            origin,
            axis_hat,
            sweep_rad,
        )?
    };
    let lateral = maybe_rebuild_patch(base, degree, spans)?;
    let mut body = lateral.to_brep_body_model();
    if cap_count == 0 {
        return Ok(body);
    }
    let axis_hat = vec_normalize(axis).unwrap_or([0.0, 0.0, 1.0]);
    let radial_hat = orthogonal_unit(axis_hat);
    let neg_axis = [-axis_hat[0], -axis_hat[1], -axis_hat[2]];
    append_planar_cap(
        &mut body, origin, neg_axis, axis_hat, radial_hat, radius, sweep_rad,
    );
    if cap_count >= 2 {
        let top_center = vec_add(origin, vec_scale(axis_hat, height));
        append_planar_cap(
            &mut body, top_center, axis_hat, axis_hat, radial_hat, radius, sweep_rad,
        );
    }
    Ok(body)
}

/// Construct a conical NURBS `BrepBodyModel` with optional `degree`, `spans`, `sweep` (deg),
/// and planar `caps` (`0`, `1`, or `2` on non-zero-radius ends).
#[allow(clippy::too_many_arguments)]
pub fn primitive_cone_with_options(
    origin: [f64; 3],
    axis: [f64; 3],
    bottom_radius: f64,
    top_radius: f64,
    height: f64,
    degree: Option<usize>,
    spans: Option<usize>,
    sweep_deg: Option<f64>,
    caps: Option<u8>,
) -> Result<BrepBodyModel, PrimarySurfaceError> {
    let sweep_rad = resolve_sweep_rad(sweep_deg)?;
    let cap_count = validate_caps(caps)?;
    let base = if (sweep_rad - TAU).abs() < crate::tolerances::DIRECTION_TOL {
        primitive_cone(origin, axis, bottom_radius, top_radius, height)?
    } else {
        if origin.iter().any(|c| !c.is_finite()) {
            return Err(PrimarySurfaceError::InvalidInput(
                "cone origin must be finite".into(),
            ));
        }
        if !bottom_radius.is_finite()
            || bottom_radius < 0.0
            || !top_radius.is_finite()
            || top_radius < 0.0
            || (bottom_radius == 0.0 && top_radius == 0.0)
        {
            return Err(PrimarySurfaceError::InvalidInput(format!(
                "cone bottom_radius ({bottom_radius}) and top_radius ({top_radius}) must be finite, non-negative, and not both zero"
            )));
        }
        if !height.is_finite() || height <= 0.0 {
            return Err(PrimarySurfaceError::InvalidInput(format!(
                "cone height ({height}) must be positive and finite"
            )));
        }
        let axis_hat = vec_normalize(axis).ok_or_else(|| {
            PrimarySurfaceError::InvalidInput("cone axis must be non-zero".into())
        })?;
        let radial_hat = orthogonal_unit(axis_hat);
        let p_bottom = vec_add(origin, vec_scale(radial_hat, bottom_radius));
        let p_top = vec_add(
            vec_add(origin, vec_scale(axis_hat, height)),
            vec_scale(radial_hat, top_radius),
        );
        revolve_nurbs_surface(
            &NurbsCurve3D::line(p_bottom, p_top),
            origin,
            axis_hat,
            sweep_rad,
        )?
    };
    let lateral = maybe_rebuild_patch(base, degree, spans)?;
    let mut body = lateral.to_brep_body_model();
    if cap_count == 0 {
        return Ok(body);
    }
    let axis_hat = vec_normalize(axis).unwrap_or([0.0, 0.0, 1.0]);
    let radial_hat = orthogonal_unit(axis_hat);
    let neg_axis = [-axis_hat[0], -axis_hat[1], -axis_hat[2]];
    let mut added = 0u8;
    if bottom_radius > crate::tolerances::DIRECTION_TOL && added < cap_count {
        append_planar_cap(
            &mut body,
            origin,
            neg_axis,
            axis_hat,
            radial_hat,
            bottom_radius,
            sweep_rad,
        );
        added += 1;
    }
    if top_radius > crate::tolerances::DIRECTION_TOL && added < cap_count {
        let top_center = vec_add(origin, vec_scale(axis_hat, height));
        append_planar_cap(
            &mut body, top_center, axis_hat, axis_hat, radial_hat, top_radius, sweep_rad,
        );
    }
    Ok(body)
}
