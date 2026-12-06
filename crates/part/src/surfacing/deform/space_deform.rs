// SPDX-License-Identifier: GPL-2.0-only
//! Global space deformers (Bend, Twist, Taper, Stretch) operating on 3D points,
//! NURBS curves, and tensor-product NURBS surface patches (Milestone M49 P4, #4259).

use super::DeformError;
use crate::surfacing::curves::NurbsCurve3D;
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
    Bend {
        a_hat: [f64; 3],
        b_hat: [f64; 3],
        c_hat: [f64; 3],
        origin: [f64; 3],
        angle_rad: f64,
    },
    Twist {
        a_hat: [f64; 3],
        origin: [f64; 3],
        rate_rad_per_unit: f64,
    },
    Taper {
        a_hat: [f64; 3],
        origin: [f64; 3],
        factor_per_unit: f64,
    },
    Stretch {
        a_hat: [f64; 3],
        origin: [f64; 3],
        scale: f64,
    },
}

impl PreparedDeformer {
    fn prepare(deformer: &SpaceDeformer) -> Result<Self, DeformError> {
        match *deformer {
            SpaceDeformer::Bend {
                axis,
                bend_dir,
                origin,
                angle_rad,
            } => {
                check_finite_vec3(origin, "bend origin")?;
                if !angle_rad.is_finite() {
                    return Err(DeformError::InvalidInput(
                        "bend angle_rad must be finite".into(),
                    ));
                }
                let a_hat = normalize_axis(axis, "bend axis")?;
                check_finite_vec3(bend_dir, "bend_dir")?;
                let proj = vec3::scale(a_hat, vec3::dot(bend_dir, a_hat));
                let ortho = vec3::sub(bend_dir, proj);
                let b_hat = vec3::normalize(ortho, GEOM_EPS).ok_or_else(|| {
                    DeformError::InvalidInput(
                        "bend_dir must not be zero or collinear with axis".into(),
                    )
                })?;
                let c_hat = vec3::cross(a_hat, b_hat);
                Ok(Self::Bend {
                    a_hat,
                    b_hat,
                    c_hat,
                    origin,
                    angle_rad,
                })
            }
            SpaceDeformer::Twist {
                axis,
                origin,
                rate_rad_per_unit,
            } => {
                check_finite_vec3(origin, "twist origin")?;
                if !rate_rad_per_unit.is_finite() {
                    return Err(DeformError::InvalidInput(
                        "twist rate_rad_per_unit must be finite".into(),
                    ));
                }
                let a_hat = normalize_axis(axis, "twist axis")?;
                Ok(Self::Twist {
                    a_hat,
                    origin,
                    rate_rad_per_unit,
                })
            }
            SpaceDeformer::Taper {
                axis,
                origin,
                factor_per_unit,
            } => {
                check_finite_vec3(origin, "taper origin")?;
                if !factor_per_unit.is_finite() {
                    return Err(DeformError::InvalidInput(
                        "taper factor_per_unit must be finite".into(),
                    ));
                }
                let a_hat = normalize_axis(axis, "taper axis")?;
                Ok(Self::Taper {
                    a_hat,
                    origin,
                    factor_per_unit,
                })
            }
            SpaceDeformer::Stretch {
                axis,
                origin,
                scale,
            } => {
                check_finite_vec3(origin, "stretch origin")?;
                if !scale.is_finite() || scale <= GEOM_EPS {
                    return Err(DeformError::InvalidInput(format!(
                        "stretch scale ({scale}) must be finite and > 0"
                    )));
                }
                let a_hat = normalize_axis(axis, "stretch axis")?;
                Ok(Self::Stretch {
                    a_hat,
                    origin,
                    scale,
                })
            }
        }
    }

    fn apply_point(&self, p: [f64; 3]) -> Result<[f64; 3], DeformError> {
        check_finite_vec3(p, "input point")?;
        let out = match *self {
            Self::Bend {
                a_hat,
                b_hat,
                c_hat,
                origin,
                angle_rad,
            } => {
                if angle_rad.abs() <= GEOM_EPS {
                    return Ok(p);
                }
                let rel = vec3::sub(p, origin);
                let z = vec3::dot(rel, a_hat);
                let x = vec3::dot(rel, b_hat);
                let y = vec3::dot(rel, c_hat);
                let radius = 1.0 / angle_rad;
                let theta = angle_rad * z;
                let (sin_t, cos_t) = theta.sin_cos();
                let radial = radius - x;
                let x_new = radius - radial * cos_t;
                let z_new = radial * sin_t;
                vec3::add(
                    origin,
                    vec3::add(
                        vec3::add(vec3::scale(a_hat, z_new), vec3::scale(b_hat, x_new)),
                        vec3::scale(c_hat, y),
                    ),
                )
            }
            Self::Twist {
                a_hat,
                origin,
                rate_rad_per_unit,
            } => {
                let rel = vec3::sub(p, origin);
                let z = vec3::dot(rel, a_hat);
                let axial = vec3::scale(a_hat, z);
                let perp = vec3::sub(rel, axial);
                let theta = rate_rad_per_unit * z;
                let (sin_t, cos_t) = theta.sin_cos();
                let rot_perp = vec3::add(
                    vec3::scale(perp, cos_t),
                    vec3::scale(vec3::cross(a_hat, perp), sin_t),
                );
                vec3::add(origin, vec3::add(axial, rot_perp))
            }
            Self::Taper {
                a_hat,
                origin,
                factor_per_unit,
            } => {
                let rel = vec3::sub(p, origin);
                let z = vec3::dot(rel, a_hat);
                let axial = vec3::scale(a_hat, z);
                let perp = vec3::sub(rel, axial);
                let factor = 1.0 + factor_per_unit * z;
                vec3::add(origin, vec3::add(axial, vec3::scale(perp, factor)))
            }
            Self::Stretch {
                a_hat,
                origin,
                scale,
            } => {
                let rel = vec3::sub(p, origin);
                let z = vec3::dot(rel, a_hat);
                let axial = vec3::scale(a_hat, z);
                let perp = vec3::sub(rel, axial);
                vec3::add(origin, vec3::add(vec3::scale(a_hat, z * scale), perp))
            }
        };
        check_finite_vec3(out, "deformed point")?;
        Ok(out)
    }
}

/// Apply a `SpaceDeformer` to a single 3D point.
///
/// Example: `let q = apply_space_deformer_to_point([1.0, 0.0, 2.0], &deformer)?;`
pub fn apply_space_deformer_to_point(
    point: [f64; 3],
    deformer: &SpaceDeformer,
) -> Result<[f64; 3], DeformError> {
    let prepared = PreparedDeformer::prepare(deformer)?;
    prepared.apply_point(point)
}

/// Apply a `SpaceDeformer` to a 3D NURBS curve, transforming its control points while
/// preserving degree, knot vector, rational weights, and periodicity.
///
/// Example: `let deformed = apply_space_deformer_to_curve(&curve, &deformer)?;`
pub fn apply_space_deformer_to_curve(
    curve: &NurbsCurve3D,
    deformer: &SpaceDeformer,
) -> Result<NurbsCurve3D, DeformError> {
    let prepared = PreparedDeformer::prepare(deformer)?;
    let mut control_points = Vec::with_capacity(curve.control_points.len());
    for &pt in &curve.control_points {
        control_points.push(prepared.apply_point(pt)?);
    }
    Ok(NurbsCurve3D {
        degree: curve.degree,
        control_points,
        weights: curve.weights.clone(),
        knots: curve.knots.clone(),
        periodic: curve.periodic,
    })
}

/// Apply a `SpaceDeformer` to a tensor-product NURBS surface patch, transforming its
/// control vertex grid while preserving degrees, knot vectors, and rational weights.
///
/// Example: `let deformed = apply_space_deformer_to_surface(&patch, &deformer)?;`
pub fn apply_space_deformer_to_surface(
    patch: &NurbsSurfacePatch,
    deformer: &SpaceDeformer,
) -> Result<NurbsSurfacePatch, DeformError> {
    let prepared = PreparedDeformer::prepare(deformer)?;
    let mut cv_grid = Vec::with_capacity(patch.cv_grid.len());
    for row in &patch.cv_grid {
        let mut new_row = Vec::with_capacity(row.len());
        for &pt in row {
            new_row.push(prepared.apply_point(pt)?);
        }
        cv_grid.push(new_row);
    }
    Ok(NurbsSurfacePatch::new(
        patch.u_degree,
        patch.v_degree,
        patch.u_knots.clone(),
        patch.v_knots.clone(),
        cv_grid,
        patch.weights.clone(),
    )?)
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
