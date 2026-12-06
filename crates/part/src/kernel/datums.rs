// SPDX-License-Identifier: GPL-2.0-only
//! Analytic datum resolution for all WorkPlane, WorkAxis, and WorkPoint constructors.

use super::profile_wire::unit_vec3;
use crate::graph::{WorkAxisRecipe, WorkPlaneRecipe, WorkPointRecipe};
use crate::tolerances::DIRECTION_TOL;
use oblikovati_foundation::{DomainError, FeatureId, Vec3};
use oblikovati_parameters::ParameterSheet;
use oblikovati_sketch::{SketchPlane, SketchPlaneOptions};
use std::collections::BTreeMap;

/// Evaluated analytic datum result (WorkPlane frame, WorkAxis line, or WorkPoint position).
#[derive(Clone, Debug, PartialEq)]
pub enum EvaluatedDatum {
    Plane(SketchPlane),
    Axis {
        origin: [f64; 3],
        direction: [f64; 3],
    },
    Point([f64; 3]),
}

/// Evaluate a [`WorkPlaneRecipe`] analytically using prior evaluated datums and parameters.
pub(crate) fn evaluate_work_plane(
    recipe: &WorkPlaneRecipe,
    datums: &BTreeMap<FeatureId, EvaluatedDatum>,
    parameters: &ParameterSheet,
) -> Result<EvaluatedDatum, DomainError> {
    let plane = match recipe {
        WorkPlaneRecipe::Fixed {
            origin,
            x_axis,
            y_axis,
        } => make_plane(*origin, *x_axis, *y_axis)?,
        WorkPlaneRecipe::Offset {
            base_plane,
            base_origin,
            base_normal,
            distance,
        } => {
            let (origin, normal) =
                resolve_base_plane(*base_plane, *base_origin, *base_normal, datums)?;
            let d = distance.resolve(parameters)?;
            plane_from_origin_normal(Vec3::add(origin, Vec3::scale(normal, d)), normal)?
        }
        WorkPlaneRecipe::ParallelThroughPoint {
            base_plane,
            base_normal,
            point,
        } => {
            let (_, normal) = resolve_base_plane(*base_plane, [0.0; 3], *base_normal, datums)?;
            plane_from_origin_normal(*point, normal)?
        }
        WorkPlaneRecipe::ThroughThreePoints { points } => {
            let n = Vec3::cross(
                Vec3::sub(points[1], points[0]),
                Vec3::sub(points[2], points[0]),
            );
            plane_from_origin_normal(points[0], unit_vec3(n, "ThroughThreePoints")?)?
        }
        WorkPlaneRecipe::LineThroughPoint {
            line_origin,
            line_dir,
            point,
        } => {
            let n = Vec3::cross(*line_dir, Vec3::sub(*point, *line_origin));
            plane_from_origin_normal(*line_origin, unit_vec3(n, "LineThroughPoint")?)?
        }
        WorkPlaneRecipe::NormalToAxis {
            axis_dir, point, ..
        } => plane_from_origin_normal(*point, unit_vec3(*axis_dir, "NormalToAxis")?)?,
        WorkPlaneRecipe::AtAngleAboutAxis {
            axis_origin,
            axis_dir,
            base_normal,
            angle_rad,
        } => {
            let axis = unit_vec3(*axis_dir, "AtAngleAboutAxis")?;
            let base = unit_vec3(*base_normal, "AtAngleBaseNormal")?;
            let rotated = rodrigues(base, axis, angle_rad.resolve(parameters)?);
            plane_from_origin_normal(*axis_origin, unit_vec3(rotated, "RotatedNormal")?)?
        }
        WorkPlaneRecipe::ThroughTwoAxes { axis_1, axis_2 } => {
            let n = Vec3::cross(axis_1.1, axis_2.1);
            plane_from_origin_normal(axis_1.0, unit_vec3(n, "ThroughTwoAxes")?)?
        }
    };
    Ok(EvaluatedDatum::Plane(plane))
}

/// Evaluate a [`WorkAxisRecipe`] analytically.
pub(crate) fn evaluate_work_axis(recipe: &WorkAxisRecipe) -> Result<EvaluatedDatum, DomainError> {
    match recipe {
        WorkAxisRecipe::Line { origin, direction } => Ok(EvaluatedDatum::Axis {
            origin: *origin,
            direction: unit_vec3(*direction, "WorkAxis.Line")?,
        }),
        WorkAxisRecipe::ThroughPoints { start, end } => Ok(EvaluatedDatum::Axis {
            origin: *start,
            direction: unit_vec3(Vec3::sub(*end, *start), "WorkAxis.ThroughPoints")?,
        }),
    }
}

/// Evaluate a [`WorkPointRecipe`] analytically.
pub(crate) fn evaluate_work_point(
    recipe: &WorkPointRecipe,
    datums: &BTreeMap<FeatureId, EvaluatedDatum>,
    parameters: &ParameterSheet,
) -> Result<EvaluatedDatum, DomainError> {
    match recipe {
        WorkPointRecipe::Coordinates([x, y, z]) => Ok(EvaluatedDatum::Point([
            x.resolve(parameters)?,
            y.resolve(parameters)?,
            z.resolve(parameters)?,
        ])),
        WorkPointRecipe::AtReference {
            source_feature,
            position,
        } => {
            if let Some(id) = source_feature
                && let Some(EvaluatedDatum::Point(p)) = datums.get(id)
            {
                return Ok(EvaluatedDatum::Point(*p));
            }
            Ok(EvaluatedDatum::Point(*position))
        }
    }
}

fn resolve_base_plane(
    base_plane: Option<FeatureId>,
    fallback_origin: [f64; 3],
    fallback_normal: [f64; 3],
    datums: &BTreeMap<FeatureId, EvaluatedDatum>,
) -> Result<([f64; 3], [f64; 3]), DomainError> {
    if let Some(id) = base_plane {
        match datums.get(&id) {
            Some(EvaluatedDatum::Plane(p)) => return Ok((p.recipe().origin, p.normal())),
            _ => {
                return Err(DomainError::Validation {
                    subject: format!("{id}"),
                    expected: "evaluated base WorkPlane datum".into(),
                });
            }
        }
    }
    Ok((
        fallback_origin,
        unit_vec3(fallback_normal, "BasePlaneNormal")?,
    ))
}

fn plane_from_origin_normal(
    origin: [f64; 3],
    normal: [f64; 3],
) -> Result<SketchPlane, DomainError> {
    let n = unit_vec3(normal, "PlaneNormal")?;
    let ref_axis = if n[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let x = unit_vec3(Vec3::cross(ref_axis, n), "PlaneXAxis")?;
    let y = unit_vec3(Vec3::cross(n, x), "PlaneYAxis")?;
    make_plane(origin, x, y)
}

fn make_plane(origin: [f64; 3], x: [f64; 3], y: [f64; 3]) -> Result<SketchPlane, DomainError> {
    let ux = unit_vec3(x, "PlaneX")?;
    let uy = unit_vec3(y, "PlaneY")?;
    if Vec3::dot(ux, uy).abs() > DIRECTION_TOL {
        let n = unit_vec3(Vec3::cross(ux, uy), "PlaneNormal")?;
        let ortho_y = unit_vec3(Vec3::cross(n, ux), "PlaneOrthoY")?;
        return SketchPlane::new(origin, ux, ortho_y, SketchPlaneOptions::default()).map_err(|e| {
            DomainError::Validation {
                subject: "SketchPlane".into(),
                expected: e.to_string(),
            }
        });
    }
    SketchPlane::new(origin, ux, uy, SketchPlaneOptions::default()).map_err(|e| {
        DomainError::Validation {
            subject: "SketchPlane".into(),
            expected: e.to_string(),
        }
    })
}

fn rodrigues(v: [f64; 3], axis: [f64; 3], angle: f64) -> [f64; 3] {
    let (s, c) = angle.sin_cos();
    let dot = Vec3::dot(v, axis);
    let cr = Vec3::cross(axis, v);
    [
        v[0] * c + cr[0] * s + axis[0] * dot * (1.0 - c),
        v[1] * c + cr[1] * s + axis[1] * dot * (1.0 - c),
        v[2] * c + cr[2] * s + axis[2] * dot * (1.0 - c),
    ]
}
