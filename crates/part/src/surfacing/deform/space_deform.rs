// SPDX-License-Identifier: GPL-2.0-only
//! Global space deformers (Bend, Twist, Taper, Stretch) operating on 3D points,
//! NURBS curves, and tensor-product NURBS surface patches (Milestone M49 P4, #4259).

use super::DeformError;
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use crate::vec3;
use serde::{Deserialize, Serialize};

const GEOM_EPS: f64 = 1e-12;

/// Global analytic space deformation operator (Barr, 1984).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SpaceDeformer {
    /// Bend along `axis` toward `bend_dir` around `origin` with curvature `angle_rad` (rad/unit).
    /// Neutral axis at `origin` bends isometrically; `angle_rad == 0` is identity.
    Bend {
        axis: [f64; 3],
        bend_dir: [f64; 3],
        origin: [f64; 3],
        angle_rad: f64,
    },
    /// Twist around `axis` through `origin` by `rate_rad_per_unit * axial_distance`.
    Twist {
        axis: [f64; 3],
        origin: [f64; 3],
        rate_rad_per_unit: f64,
    },
    /// Linearly taper cross-sections perpendicular to `axis` by `1 + factor_per_unit * axial_distance`.
    Taper {
        axis: [f64; 3],
        origin: [f64; 3],
        factor_per_unit: f64,
    },
    /// Stretch coordinates along `axis` relative to `origin` by `scale > 0`.
    Stretch {
        axis: [f64; 3],
        origin: [f64; 3],
        scale: f64,
    },
}

enum PreparedDeformer {
    Bend(([f64; 3], [f64; 3], [f64; 3]), [f64; 3], f64),
    Twist([f64; 3], [f64; 3], f64),
    Taper([f64; 3], [f64; 3], f64),
    Stretch([f64; 3], [f64; 3], f64),
}

impl PreparedDeformer {
    fn prepare(deformer: &SpaceDeformer) -> Result<Self, DeformError> {
        match *deformer {
            SpaceDeformer::Bend {
                axis,
                bend_dir,
                origin,
                angle_rad,
            } => prepare_bend(axis, bend_dir, origin, angle_rad),
            _ => prepare_axial_deformer(deformer),
        }
    }

    fn apply_point(&self, p: [f64; 3]) -> Result<[f64; 3], DeformError> {
        check_finite_vec3(p, "input point")?;
        let out = match *self {
            Self::Bend(frame, origin, angle) => apply_bend(p, frame, origin, angle),
            Self::Twist(a, origin, rate) => apply_twist(p, a, origin, rate),
            Self::Taper(a, origin, factor) => apply_taper(p, a, origin, factor),
            Self::Stretch(a, origin, scale) => apply_stretch(p, a, origin, scale),
        };
        check_finite_vec3(out, "deformed point")?;
        Ok(out)
    }
}

fn prepare_axial_deformer(deformer: &SpaceDeformer) -> Result<PreparedDeformer, DeformError> {
    match *deformer {
        SpaceDeformer::Twist {
            axis,
            origin,
            rate_rad_per_unit: r,
        } => prepare_twist(axis, origin, r),
        SpaceDeformer::Taper {
            axis,
            origin,
            factor_per_unit: f,
        } => prepare_taper(axis, origin, f),
        SpaceDeformer::Stretch {
            axis,
            origin,
            scale,
        } => prepare_stretch(axis, origin, scale),
        SpaceDeformer::Bend { .. } => unreachable!("bend handled before axial dispatch"),
    }
}

fn prepare_bend(
    axis: [f64; 3],
    bend_dir: [f64; 3],
    origin: [f64; 3],
    angle_rad: f64,
) -> Result<PreparedDeformer, DeformError> {
    let a = prepare_axial(axis, origin, angle_rad, "bend", "angle_rad")?;
    check_finite_vec3(bend_dir, "bend_dir")?;
    let ortho = vec3::sub(bend_dir, vec3::scale(a, vec3::dot(bend_dir, a)));
    let b = vec3::normalize(ortho, GEOM_EPS).ok_or_else(|| {
        DeformError::InvalidInput("bend_dir must not be zero or collinear with axis".into())
    })?;
    Ok(PreparedDeformer::Bend(
        (a, b, vec3::cross(a, b)),
        origin,
        angle_rad,
    ))
}

fn prepare_axial(
    axis: [f64; 3],
    origin: [f64; 3],
    scalar: f64,
    kind: &str,
    field: &str,
) -> Result<[f64; 3], DeformError> {
    check_finite_vec3(origin, &format!("{kind} origin"))?;
    if !scalar.is_finite() {
        return Err(DeformError::InvalidInput(format!(
            "{kind} {field} must be finite"
        )));
    }
    normalize_axis(axis, &format!("{kind} axis"))
}

fn prepare_twist(
    axis: [f64; 3],
    origin: [f64; 3],
    rate: f64,
) -> Result<PreparedDeformer, DeformError> {
    let a = prepare_axial(axis, origin, rate, "twist", "rate_rad_per_unit")?;
    Ok(PreparedDeformer::Twist(a, origin, rate))
}

fn prepare_taper(
    axis: [f64; 3],
    origin: [f64; 3],
    factor: f64,
) -> Result<PreparedDeformer, DeformError> {
    let a = prepare_axial(axis, origin, factor, "taper", "factor_per_unit")?;
    Ok(PreparedDeformer::Taper(a, origin, factor))
}

fn prepare_stretch(
    axis: [f64; 3],
    origin: [f64; 3],
    scale: f64,
) -> Result<PreparedDeformer, DeformError> {
    check_finite_vec3(origin, "stretch origin")?;
    if !scale.is_finite() || scale <= GEOM_EPS {
        return Err(DeformError::InvalidInput(format!(
            "stretch scale ({scale}) must be finite and > 0"
        )));
    }
    Ok(PreparedDeformer::Stretch(
        normalize_axis(axis, "stretch axis")?,
        origin,
        scale,
    ))
}

fn apply_bend(
    p: [f64; 3],
    (a, b, c): ([f64; 3], [f64; 3], [f64; 3]),
    origin: [f64; 3],
    angle_rad: f64,
) -> [f64; 3] {
    if angle_rad.abs() <= GEOM_EPS {
        return p;
    }
    let rel = vec3::sub(p, origin);
    let (z, x, y) = (vec3::dot(rel, a), vec3::dot(rel, b), vec3::dot(rel, c));
    let (radius, (sin_t, cos_t)) = (1.0 / angle_rad, (angle_rad * z).sin_cos());
    let radial = radius - x;
    let delta = vec3::add(
        vec3::scale(a, radial * sin_t),
        vec3::scale(b, radius - radial * cos_t),
    );
    vec3::add(origin, vec3::add(delta, vec3::scale(c, y)))
}

fn apply_twist(p: [f64; 3], a_hat: [f64; 3], origin: [f64; 3], rate: f64) -> [f64; 3] {
    let rel = vec3::sub(p, origin);
    let z = vec3::dot(rel, a_hat);
    let axial = vec3::scale(a_hat, z);
    let perp = vec3::sub(rel, axial);
    let (sin_t, cos_t) = (rate * z).sin_cos();
    let rot = vec3::add(
        vec3::scale(perp, cos_t),
        vec3::scale(vec3::cross(a_hat, perp), sin_t),
    );
    vec3::add(origin, vec3::add(axial, rot))
}

fn apply_taper(p: [f64; 3], a_hat: [f64; 3], origin: [f64; 3], factor: f64) -> [f64; 3] {
    let rel = vec3::sub(p, origin);
    let z = vec3::dot(rel, a_hat);
    let axial = vec3::scale(a_hat, z);
    let perp = vec3::sub(rel, axial);
    vec3::add(
        origin,
        vec3::add(axial, vec3::scale(perp, 1.0 + factor * z)),
    )
}

fn apply_stretch(p: [f64; 3], a_hat: [f64; 3], origin: [f64; 3], scale: f64) -> [f64; 3] {
    let rel = vec3::sub(p, origin);
    let z = vec3::dot(rel, a_hat);
    let perp = vec3::sub(rel, vec3::scale(a_hat, z));
    vec3::add(origin, vec3::add(vec3::scale(a_hat, z * scale), perp))
}

/// Apply a `SpaceDeformer` to a tensor-product NURBS surface patch, transforming its
/// control vertex grid while preserving degrees, knot vectors, and rational weights.
///
/// Example: `let deformed = apply_space_deformer_to_surface(&patch, &deformer)?;`
pub fn apply_space_deformer_to_surface(
    patch: &NurbsSurfacePatch,
    deformer: &SpaceDeformer,
) -> Result<NurbsSurfacePatch, DeformError> {
    let prep = PreparedDeformer::prepare(deformer)?;
    let cv_grid = deform_cv_grid(&patch.cv_grid, &prep)?;
    Ok(NurbsSurfacePatch::new(
        patch.u_degree,
        patch.v_degree,
        patch.u_knots.clone(),
        patch.v_knots.clone(),
        cv_grid,
        patch.weights.clone(),
    )?)
}

fn deform_cv_grid(
    grid: &[Vec<[f64; 3]>],
    prep: &PreparedDeformer,
) -> Result<Vec<Vec<[f64; 3]>>, DeformError> {
    grid.iter()
        .map(|r| r.iter().map(|&p| prep.apply_point(p)).collect())
        .collect()
}

fn check_finite_vec3(v: [f64; 3], label: &str) -> Result<(), DeformError> {
    if v.iter().any(|c| !c.is_finite()) {
        return Err(DeformError::InvalidInput(format!("{label} must be finite")));
    }
    Ok(())
}

fn normalize_axis(axis: [f64; 3], label: &str) -> Result<[f64; 3], DeformError> {
    check_finite_vec3(axis, label)?;
    vec3::normalize(axis, GEOM_EPS)
        .ok_or_else(|| DeformError::InvalidInput(format!("{label} must be non-zero")))
}
