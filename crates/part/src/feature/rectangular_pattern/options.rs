// SPDX-License-Identifier: GPL-2.0-only
//! Extended v2 rectangular pattern options (direction refs, irregular spacing, distribution, boundary).
use crate::feature::FeatureId;

/// Whether the pattern replicates selected features or whole solid bodies.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PatternTargetMode {
    #[default]
    Features,
    Solid,
}

/// Authored direction reference preserved across reopen.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PatternDirectionRef {
    OriginX,
    OriginY,
    OriginZ,
    WorkAxis(FeatureId),
    Custom([f64; 3]),
}

impl PatternDirectionRef {
    /// Display caption shown in the Properties panel. Example: `axis.label()`.
    pub fn label(self) -> String {
        match self {
            Self::OriginX => "X Axis".into(),
            Self::OriginY => "Y Axis".into(),
            Self::OriginZ => "Z Axis".into(),
            Self::WorkAxis(id) => format!("Work Axis {}", id.0),
            Self::Custom(_) => "1 Edge".into(),
        }
    }

    /// Analytic unit vector for origin or custom directions. Example: `axis.unit_vector()`.
    pub fn unit_vector(self) -> Option<[f64; 3]> {
        match self {
            Self::OriginX => Some([1.0, 0.0, 0.0]),
            Self::OriginY => Some([0.0, 1.0, 0.0]),
            Self::OriginZ => Some([0.0, 0.0, 1.0]),
            Self::WorkAxis(_) => None,
            Self::Custom(v) => normalize(v),
        }
    }
}

/// Distribution strategy along one rectangular pattern direction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RectangularDistribution {
    #[default]
    Spacing,
    Distance,
    CurveLength,
}

impl RectangularDistribution {
    /// Display caption for the Distribution selector. Example: `dist.label()`.
    pub fn label(self) -> &'static str {
        match self {
            Self::Spacing => "Spacing",
            Self::Distance => "Distance",
            Self::CurveLength => "Curve Length",
        }
    }
}

/// One local irregular-distance override for selected pattern grid cells along a direction.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IrregularPatternDistance {
    pub members: Vec<[i64; 2]>,
    pub distance_cm: f64,
}

/// Compute / creation strategy offered under Advanced Properties.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PatternCreationMethod {
    #[default]
    Optimized,
    Identical,
    Adjust,
}

impl PatternCreationMethod {
    /// Display caption for the Creation Method selector. Example: `method.label()`.
    pub fn label(self) -> &'static str {
        match self {
            Self::Optimized => "Optimized",
            Self::Identical => "Identical",
            Self::Adjust => "Adjust",
        }
    }
}

/// Orientation rule for patterned occurrences.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PatternOrientation {
    #[default]
    Identical,
    Direction1,
}

impl PatternOrientation {
    /// Display caption for Orientation. Example: `orientation.label()`.
    pub fn label(self) -> &'static str {
        match self {
            Self::Identical => "Identical",
            Self::Direction1 => "Direction 1",
        }
    }
}

/// Boundary extent inclusion mode for rectangular patterns.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PatternBoundaryInclusion {
    #[default]
    AllInside,
    Centroid,
    OccurrenceBase,
}

impl PatternBoundaryInclusion {
    /// Display caption for Inclusion. Example: `inclusion.label()`.
    pub fn label(self) -> &'static str {
        match self {
            Self::AllInside => "All Inside",
            Self::Centroid => "Centroid",
            Self::OccurrenceBase => "Occurrence Base",
        }
    }
}

/// Reference point used when `PatternBoundaryInclusion::OccurrenceBase` is active.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PatternPointRef {
    OriginCenter,
    Point([f64; 3]),
}

impl PatternPointRef {
    /// Resolve model-space coordinates in centimeters. Example: `point.coordinates()`.
    pub fn coordinates(self) -> [f64; 3] {
        match self {
            Self::OriginCenter => [0.0, 0.0, 0.0],
            Self::Point(coords) => coords,
        }
    }
}

/// Optional Extents boundary face and inclusion settings.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PatternBoundaryOptions {
    pub face: Vec<u8>,
    #[serde(default)]
    pub offset_cm: f64,
    #[serde(default)]
    pub inclusion: PatternBoundaryInclusion,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub occurrence_base: Option<PatternPointRef>,
}

/// Extended v2 authored rectangular pattern options; default serializes identically to v1.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RectangularPatternOptions {
    #[serde(default)]
    pub pattern_mode: PatternTargetMode,
    #[serde(default)]
    pub direction_axes: [Option<PatternDirectionRef>; 2],
    #[serde(default)]
    pub direction_reversed: [bool; 2],
    #[serde(default)]
    pub distribution: [RectangularDistribution; 2],
    #[serde(default)]
    pub irregular_distances: [Vec<IrregularPatternDistance>; 2],
    #[serde(default)]
    pub creation_method: PatternCreationMethod,
    #[serde(default)]
    pub orientation: PatternOrientation,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boundary: Option<PatternBoundaryOptions>,
}

impl RectangularPatternOptions {
    /// True when no v2-only fields are populated. Example: `options.is_default()`.
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    /// Validate all v2 option invariants. Example: `options.validate()?`.
    pub fn validate(&self) -> Result<(), String> {
        for (axis, rows) in self.irregular_distances.iter().enumerate() {
            for row in rows {
                if !row.distance_cm.is_finite() || row.distance_cm <= 0.0 {
                    return Err(format!(
                        "rectangular pattern direction {axis} irregular distance {}: expected a positive finite length",
                        row.distance_cm
                    ));
                }
            }
        }
        if let Some(boundary) = &self.boundary {
            if boundary.face.is_empty() {
                return Err("rectangular pattern boundary: expected a named boundary face".into());
            }
            if !boundary.offset_cm.is_finite() {
                return Err(format!(
                    "rectangular pattern boundary offset {}: expected a finite length",
                    boundary.offset_cm
                ));
            }
            if boundary.inclusion == PatternBoundaryInclusion::OccurrenceBase
                && boundary.occurrence_base.is_none()
            {
                return Err(
                    "rectangular pattern boundary: Occurrence Base inclusion requires a base point"
                        .into(),
                );
            }
        }
        Ok(())
    }
}

pub(super) fn normalize(v: [f64; 3]) -> Option<[f64; 3]> {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if !len.is_finite() || len <= crate::tolerances::SINGULARITY_TOL {
        return None;
    }
    Some([v[0] / len, v[1] / len, v[2] / len])
}
