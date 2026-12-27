// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{
    feature::{
        FeatureReadKey,
        work_geometry::plane_key,
        work_plane::{WorkPlaneReference, WorkPlaneReferenceExt, WorkPlaneResolver},
    },
    sketch::SketchPlane,
};

/// Associative bounds projected onto the profile normal, in document units.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub enum SketchPrismExtent {
    ThroughAll {
        direction: ThroughAllDirection,
    },
    ToFace {
        to: WorkPlaneReference,
    },
    DistanceFromPlane {
        from: WorkPlaneReference,
    },
    FromTo {
        from: WorkPlaneReference,
        to: WorkPlaneReference,
    },
    /// Independent Direction 1 and optional Direction 2 end conditions (#4228).
    Directional {
        first: ExtrudeEndCondition,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        second: Option<ExtrudeEndCondition>,
    },
}

/// Resolved non-planar, non-parallel, or body-bounded surface bound for extrusions (#4224, #4228).
pub enum SurfaceExtrudeBound<'a, Body> {
    Face(&'a Body, &'a [u8]),
    OffsetFace {
        body: &'a Body,
        key: &'a [u8],
        translation: [f64; 3],
        offset: f64,
        reverse_offset: bool,
    },
    Plane([f64; 3], [f64; 3]),
    UpToNext(&'a Body),
    UpToBody(&'a Body),
    ThroughAll(&'a Body),
}

/// Resolved bounds for a surface- or body-terminated extrusion (#4224, #4228).
pub struct SurfaceExtrudeBounds<'a, Body> {
    pub from: Option<SurfaceExtrudeBound<'a, Body>>,
    pub to: Option<SurfaceExtrudeBound<'a, Body>>,
    pub direction: SketchPrismDirection,
    /// When true, `to` is Direction 1 (along `direction`) and `from` is optional Direction 2
    /// (along `-direction`). When false, legacy `ToFace`/`FromTo` semantics apply.
    pub directional: bool,
}

/// Sides of the sketch plane covered by a through-all Cut.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ThroughAllDirection {
    Positive,
    Negative,
    Symmetric,
}

pub(super) fn missing_target_bounds(
    _plane: SketchPlane,
    _direction: ThroughAllDirection,
) -> Result<(f64, f64), String> {
    Err("through-all extent: expected current target body bounds".into())
}

impl SketchPrismDefinition {
    /// Start a numeric extrusion at an associative plane parallel to the profile.
    /// Example: `definition.with_start_plane(WorkPlaneReference::Feature(id))?`.
    pub fn with_start_plane(mut self, from: WorkPlaneReference) -> Result<Self, SketchPrismError> {
        self.extent = Some(SketchPrismExtent::DistanceFromPlane { from });
        validation::validate_sources(&self).map_err(|cause| self.decline(cause))?;
        Ok(self)
    }

    /// Author a prism bounded by associative geometry.
    /// Example: `SketchPrismDefinition::between_planes(sketch, selection, extent)?`.
    pub fn between_planes(
        sketch: DocumentSketchId,
        selection: SketchPrismSelection,
        extent: SketchPrismExtent,
    ) -> Result<Self, SketchPrismError> {
        let definition = Self {
            sketch,
            selection,
            additional_outputs: Vec::new(),
            displacement: [DatumLength::Constant(0.); 3],
            direction: SketchPrismDirection::Positive,
            second_depth: None,
            taper: None,
            second_taper: None,
            extent: Some(extent),
            boolean_target: None,
            additional_boolean_targets: Vec::new(),
            auto_boolean: None,
            flip_side_to_cut: false,
            thin_feature: None,
        };
        validation::validate_sources(&definition).map_err(|cause| definition.decline(cause))?;
        Ok(definition)
    }

    /// Author a prism with independent Direction 1 and optional Direction 2 end conditions (#4228).
    /// Example: `SketchPrismDefinition::directional(sketch, selection, SketchPrismDirection::Positive, first, second)?`.
    pub fn directional(
        sketch: DocumentSketchId,
        selection: SketchPrismSelection,
        direction: SketchPrismDirection,
        first: ExtrudeEndCondition,
        second: Option<ExtrudeEndCondition>,
    ) -> Result<Self, SketchPrismError> {
        let definition = Self {
            sketch,
            selection,
            additional_outputs: Vec::new(),
            displacement: [DatumLength::Constant(0.); 3],
            direction,
            second_depth: None,
            taper: None,
            second_taper: None,
            extent: Some(SketchPrismExtent::Directional { first, second }),
            boolean_target: None,
            additional_boolean_targets: Vec::new(),
            auto_boolean: None,
            flip_side_to_cut: false,
            thin_feature: None,
        };
        validation::validate_sources(&definition).map_err(|cause| definition.decline(cause))?;
        Ok(definition)
    }
}

impl SketchPrismExtent {
    /// Compare exact authored extent values, including signed zero on scalar fields.
    pub fn same_recipe(&self, other: &Self) -> bool {
        match (self, other) {
            (
                Self::Directional {
                    first: f1,
                    second: s1,
                },
                Self::Directional {
                    first: f2,
                    second: s2,
                },
            ) => {
                f1.same_recipe(f2)
                    && match (s1, s2) {
                        (None, None) => true,
                        (Some(a), Some(b)) => a.same_recipe(b),
                        _ => false,
                    }
            }
            _ => self == other,
        }
    }

    pub(super) fn reads(&self) -> Vec<FeatureReadKey> {
        if let Self::Directional { first, second } = self {
            let mut keys = first.reads();
            if let Some(cond) = second {
                keys.extend(cond.reads());
            }
            return keys;
        }
        self.references()
            .into_iter()
            .flatten()
            .filter_map(plane_key)
            .collect()
    }

    fn references(&self) -> [Option<&WorkPlaneReference>; 2] {
        match self {
            Self::ThroughAll { .. } | Self::Directional { .. } => [None, None],
            Self::DistanceFromPlane { from } => [Some(from), None],
            Self::ToFace { to } => [None, Some(to)],
            Self::FromTo { from, to } => [Some(from), Some(to)],
        }
    }

    pub(super) fn span(
        &self,
        sketch: SketchPlane,
        resolver: &impl WorkPlaneResolver,
        target_span: impl FnOnce(SketchPlane, ThroughAllDirection) -> Result<(f64, f64), String>,
    ) -> Result<(f64, f64), SketchPrismCause> {
        if let Self::ThroughAll { direction } = self {
            return target_span(sketch, *direction).map_err(SketchPrismCause::Definition);
        }
        let [start, end] = self.references().map(|reference| {
            reference
                .map(|plane| plane_offset(sketch, plane, resolver))
                .transpose()
        });
        let start = start?.unwrap_or(0.);
        let end = end?.unwrap_or(0.);
        let depth = (end - start).abs();
        if !depth.is_finite() || depth == 0. {
            return Err(SketchPrismCause::Definition(format!(
                "extent planes at offsets {start:?} and {end:?}: expected distinct finite bounds"
            )));
        }
        Ok((start.min(end), depth))
    }
}

pub(super) fn plane_offset(
    sketch: SketchPlane,
    reference: &WorkPlaneReference,
    resolver: &impl WorkPlaneResolver,
) -> Result<f64, SketchPrismCause> {
    let target = reference
        .clone()
        .frame(resolver)
        .map_err(SketchPrismCause::Extent)?;
    let normal = sketch.normal();
    let other = target.normal();
    let cross: [f64; 3] = std::array::from_fn(|axis| {
        let i = (axis + 1) % 3;
        let j = (axis + 2) % 3;
        normal[i] * other[j] - normal[j] * other[i]
    });
    if cross.into_iter().map(|v| v * v).sum::<f64>().sqrt() > sketch.options().angular_deviation {
        return Err(SketchPrismCause::Definition(format!(
            "extent plane {reference:?}: expected a plane parallel to the profile"
        )));
    }
    let origin = sketch.recipe().origin;
    let target = target.recipe().origin;
    Ok((0..3)
        .map(|axis| (target[axis] - origin[axis]) * normal[axis])
        .sum())
}
