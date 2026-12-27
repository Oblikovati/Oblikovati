// SPDX-License-Identifier: GPL-2.0-only
//! Independent per-direction extrusion end conditions (#4228).
use super::{SketchPrismCause, extent};
use crate::{
    feature::{
        FeatureReadKey,
        work_geometry::{DatumLength, plane_key},
        work_plane::{WorkPlaneReference, WorkPlaneResolver},
    },
    parameter::ParameterCollection,
    sketch::SketchPlane,
};

pub(super) type TargetSpanFn<'a> =
    &'a mut dyn FnMut(SketchPlane, super::ThroughAllDirection) -> Result<(f64, f64), String>;

/// Independent end condition for one direction of an extrusion (#4228).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub enum ExtrudeEndCondition {
    /// Extrude by an explicit distance along this direction.
    Blind { distance: DatumLength },
    /// Extrude through the entire target body in this direction.
    ThroughAll,
    /// Extrude until the first intersection with the target body in this direction.
    UpToNext,
    /// Extrude up to a target face or plane (planar, cylindrical, conical, etc.).
    UpToSurface { target: WorkPlaneReference },
    /// Extrude up to a target face or plane offset along the extrusion axis.
    OffsetFromSurface {
        target: WorkPlaneReference,
        offset: DatumLength,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        reverse_offset: bool,
    },
    /// Extrude up to a plane parallel to the sketch plane passing through `point` (working units).
    UpToVertex { point: [f64; 3] },
    /// Extrude up to the boundary of a target body (or the active Boolean target when `None`).
    UpToBody {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        body_key: Option<Vec<u8>>,
    },
}

impl ExtrudeEndCondition {
    /// Compare exact authored values including signed zero on scalar fields.
    pub fn same_recipe(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Blind { distance: a }, Self::Blind { distance: b }) => a.same_recipe(*b),
            (Self::ThroughAll, Self::ThroughAll) | (Self::UpToNext, Self::UpToNext) => true,
            (Self::UpToSurface { target: a }, Self::UpToSurface { target: b }) => a == b,
            (Self::OffsetFromSurface { .. }, Self::OffsetFromSurface { .. }) => {
                same_offset_surface(self, other)
            }
            (Self::UpToVertex { point: a }, Self::UpToVertex { point: b }) => {
                a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits())
            }
            (Self::UpToBody { body_key: a }, Self::UpToBody { body_key: b }) => a == b,
            _ => false,
        }
    }

    /// Collect all direct parameter, datum, and feature read keys referenced by this condition.
    pub(super) fn reads(&self) -> Vec<FeatureReadKey> {
        let mut keys = Vec::new();
        match self {
            Self::Blind { distance } => {
                keys.extend(distance.parameter().map(FeatureReadKey::Parameter))
            }
            Self::UpToSurface { target } => keys.extend(plane_key(target)),
            Self::OffsetFromSurface { target, offset, .. } => {
                keys.extend(plane_key(target));
                keys.extend(offset.parameter().map(FeatureReadKey::Parameter));
            }
            Self::ThroughAll | Self::UpToNext | Self::UpToVertex { .. } | Self::UpToBody { .. } => {
            }
        }
        keys
    }

    /// Validate authored scalar sources and vertex coordinates before adoption.
    pub(super) fn validate(&self) -> Result<(), SketchPrismCause> {
        match self {
            Self::Blind { distance } => validate_positive_length(*distance, "blind distance"),
            Self::OffsetFromSurface { offset, .. } => {
                validate_finite_length(*offset, "surface offset")
            }
            Self::UpToVertex { point } if !point.iter().all(|v| v.is_finite()) => {
                Err(SketchPrismCause::Definition(format!(
                    "up-to-vertex point {point:?}: expected three finite coordinates"
                )))
            }
            _ => Ok(()),
        }
    }

    /// Resolve a purely planar end condition to a signed offset along `sketch.normal()`.
    /// Returns `Ok(None)` when the condition requires curved/angled/body surface trimming.
    pub(super) fn try_resolve_planar_offset(
        &self,
        sketch: SketchPlane,
        sign: f64,
        parameters: &ParameterCollection<u64>,
        resolver: &impl WorkPlaneResolver,
        target_span: TargetSpanFn<'_>,
    ) -> Result<Option<f64>, SketchPrismCause> {
        match self {
            Self::Blind { distance } => resolve_blind_offset(*distance, sign, parameters),
            Self::ThroughAll => resolve_through_all_offset(sketch, sign, target_span),
            Self::UpToVertex { point } => resolve_vertex_offset(sketch, *point),
            Self::UpToSurface { .. } | Self::OffsetFromSurface { .. } => {
                self.resolve_surface_planar_offset((sketch, sign), parameters, resolver)
            }
            Self::UpToNext | Self::UpToBody { .. } => Ok(None),
        }
    }

    fn resolve_surface_planar_offset(
        &self,
        (sketch, sign): (SketchPlane, f64),
        parameters: &ParameterCollection<u64>,
        resolver: &impl WorkPlaneResolver,
    ) -> Result<Option<f64>, SketchPrismCause> {
        match self {
            Self::UpToSurface { target } => Ok(extent::plane_offset(sketch, target, resolver).ok()),
            Self::OffsetFromSurface {
                target,
                offset,
                reverse_offset,
            } => {
                let args = (*offset, *reverse_offset, sign);
                resolve_surface_offset(sketch, target, args, parameters, resolver)
            }
            _ => Ok(None),
        }
    }

    /// Return a mutable reference to the distance/offset scalar source if this condition owns one.
    pub fn with_length_source(&self, source: DatumLength) -> Self {
        match self {
            Self::Blind { .. } => Self::Blind { distance: source },
            Self::OffsetFromSurface {
                target,
                reverse_offset,
                ..
            } => Self::OffsetFromSurface {
                target: target.clone(),
                offset: source,
                reverse_offset: *reverse_offset,
            },
            other => other.clone(),
        }
    }
}

fn validate_positive_length(source: DatumLength, label: &str) -> Result<(), SketchPrismCause> {
    validate_finite_length(source, label)?;
    if let DatumLength::Constant(v) = source
        && v <= 0.0
    {
        return Err(SketchPrismCause::Definition(format!(
            "extrude {label} {v:?}: expected a finite positive length"
        )));
    }
    Ok(())
}

fn validate_finite_length(source: DatumLength, label: &str) -> Result<(), SketchPrismCause> {
    if source.parameter() == Some(0) {
        return Err(SketchPrismCause::Definition(format!(
            "extrude {label} {source:?}: expected a nonzero parameter identity"
        )));
    }
    source
        .validate_source()
        .map_err(|cause| SketchPrismCause::Definition(format!("extrude {label}: {cause}")))
}

fn resolve_length(
    source: DatumLength,
    parameters: &ParameterCollection<u64>,
    label: &str,
) -> Result<f64, SketchPrismCause> {
    source
        .resolve(parameters)
        .map_err(|cause| SketchPrismCause::Definition(format!("extrude {label}: {cause}")))
}

fn resolve_blind_offset(
    distance: DatumLength,
    sign: f64,
    parameters: &ParameterCollection<u64>,
) -> Result<Option<f64>, SketchPrismCause> {
    let d = resolve_length(distance, parameters, "blind distance")?;
    if !d.is_finite() || d <= 0.0 {
        return Err(SketchPrismCause::Definition(format!(
            "extrude blind distance {d:?}: expected a finite positive length"
        )));
    }
    Ok(Some(sign * d))
}

fn resolve_through_all_offset(
    sketch: SketchPlane,
    sign: f64,
    target_span: &mut dyn FnMut(
        SketchPlane,
        super::ThroughAllDirection,
    ) -> Result<(f64, f64), String>,
) -> Result<Option<f64>, SketchPrismCause> {
    let dir = if sign >= 0.0 {
        super::ThroughAllDirection::Positive
    } else {
        super::ThroughAllDirection::Negative
    };
    let (start, depth) = target_span(sketch, dir).map_err(SketchPrismCause::Definition)?;
    Ok(Some(start + depth))
}

fn resolve_vertex_offset(
    sketch: SketchPlane,
    point: [f64; 3],
) -> Result<Option<f64>, SketchPrismCause> {
    let origin = sketch.recipe().origin;
    let normal = sketch.normal();
    let z: f64 = (0..3).map(|i| (point[i] - origin[i]) * normal[i]).sum();
    if !z.is_finite() {
        return Err(SketchPrismCause::Definition(format!(
            "up-to-vertex point {point:?}: expected finite projection"
        )));
    }
    Ok(Some(z))
}

fn same_offset_surface(a: &ExtrudeEndCondition, b: &ExtrudeEndCondition) -> bool {
    let (
        ExtrudeEndCondition::OffsetFromSurface {
            target: ta,
            offset: oa,
            reverse_offset: ra,
        },
        ExtrudeEndCondition::OffsetFromSurface {
            target: tb,
            offset: ob,
            reverse_offset: rb,
        },
    ) = (a, b)
    else {
        return false;
    };
    ta == tb && oa.same_recipe(*ob) && ra == rb
}

fn resolve_surface_offset(
    sketch: SketchPlane,
    target: &WorkPlaneReference,
    (offset, reverse_offset, sign): (DatumLength, bool, f64),
    parameters: &ParameterCollection<u64>,
    resolver: &impl WorkPlaneResolver,
) -> Result<Option<f64>, SketchPrismCause> {
    let d = resolve_length(offset, parameters, "surface offset")?;
    if !d.is_finite() {
        let msg = format!("extrude surface offset {d:?}: expected a finite length");
        return Err(SketchPrismCause::Definition(msg));
    }
    let Ok(z) = extent::plane_offset(sketch, target, resolver) else {
        return Ok(None);
    };
    let delta = if reverse_offset { sign * d } else { -sign * d };
    Ok(Some(z + delta))
}
