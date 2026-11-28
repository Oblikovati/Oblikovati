// SPDX-License-Identifier: GPL-2.0-only
//! Option types and resolved kernel inputs for Part Pattern Circular Pattern (v1/v2, #3918).
use crate::feature::{
    FeatureId, chamfer_options::ResolvedChamfer, extrusion_pattern::ExtrusionPatternOccurrence,
    fillet_options::ResolvedFillet, sketch_emboss::ResolvedSketchEmboss,
};

pub(super) fn is_default_inclusion(inclusion: &CircularPatternInclusion) -> bool {
    *inclusion == CircularPatternInclusion::Centroid
}

pub(super) fn is_zero_f64(value: &f64) -> bool {
    *value == 0.0
}

/// How the authored angle determines the interval between occurrences.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CircularPatternSpacing {
    Sweep,
    Between,
    Fitted,
}

/// Built-in origin axis shortcut for circular pattern rotation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CircularPatternOriginAxis {
    X,
    Y,
    Z,
}

impl CircularPatternOriginAxis {
    /// Display name matching the Model Browser Origin folder.
    pub const fn label(self) -> &'static str {
        match self {
            Self::X => "X Axis",
            Self::Y => "Y Axis",
            Self::Z => "Z Axis",
        }
    }

    /// Analytic unit axis direction in model space.
    pub const fn direction(self) -> [f64; 3] {
        match self {
            Self::X => [1.0, 0.0, 0.0],
            Self::Y => [0.0, 1.0, 0.0],
            Self::Z => [0.0, 0.0, 1.0],
        }
    }
}

/// Authored rotation axis reference (origin axis, work axis, or custom line).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CircularPatternAxisRef {
    Origin(CircularPatternOriginAxis),
    WorkAxis(FeatureId),
    Custom {
        origin: [f64; 3],
        direction: [f64; 3],
    },
}

/// Occurrence orientation mode along the circular path.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CircularPatternOrientation {
    #[default]
    Rotational,
    Fixed,
}

impl CircularPatternOrientation {
    /// UI caption for the Orientation selector.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Rotational => "Rotational",
            Self::Fixed => "Fixed",
        }
    }
}

/// Point reference for Orientation Base Point or Extents Occurrence Base.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CircularPatternPointRef {
    OriginCenter,
    WorkPoint(FeatureId),
    Custom([f64; 3]),
}

impl CircularPatternPointRef {
    /// Display label matching Model Browser Origin / point picks.
    pub const fn short_label(self) -> &'static str {
        match self {
            Self::OriginCenter => "Center Point",
            Self::WorkPoint(_) => "Work Point",
            Self::Custom(_) => "Point",
        }
    }
}

/// Custom angular override for a specific non-seed occurrence (1-based member index).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CircularPatternIrregularMember {
    pub member_index: u32,
    pub angle_radians: f64,
}

/// Creation / compute method offered for circular patterns.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CircularPatternComputeMethod {
    Optimized,
    #[default]
    Identical,
    Adjust,
}

impl CircularPatternComputeMethod {
    /// UI caption for the Creation Method menu.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Optimized => "Optimized",
            Self::Identical => "Identical",
            Self::Adjust => "Adjust",
        }
    }
}

/// Extents boundary inclusion test mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CircularPatternInclusion {
    #[default]
    Centroid,
    Entire,
    BasePoint,
}

impl CircularPatternInclusion {
    /// UI caption for the Extents Inclusion selector.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Centroid => "Centroid",
            Self::Entire => "Entire",
            Self::BasePoint => "Base Point",
        }
    }
}

/// Extents boundary settings persisted in v2 Circular Pattern recipes.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CircularPatternExtents {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boundary_face: Option<Vec<u8>>,
    #[serde(default, skip_serializing_if = "is_zero_f64")]
    pub offset_cm: f64,
    #[serde(default, skip_serializing_if = "is_default_inclusion")]
    pub inclusion: CircularPatternInclusion,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub occurrence_base: Option<CircularPatternPointRef>,
}

/// Resolved rotation axis coordinates for kernel evaluation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResolvedCircularAxis {
    pub origin: [f64; 3],
    pub direction: [f64; 3],
}

/// One resolved non-extrusion feature target for circular patterning.
#[derive(Debug)]
pub enum ResolvedCircularPatternFeatureKind<'a> {
    Emboss {
        source: FeatureId,
        emboss: ResolvedSketchEmboss<'a>,
    },
    Chamfer {
        source: FeatureId,
        edges: Vec<Vec<u8>>,
        chamfer: ResolvedChamfer,
    },
    Fillet {
        source: FeatureId,
        edges: Vec<Vec<u8>>,
        fillet: ResolvedFillet,
    },
}

/// Resolved circular-pattern feature inputs ready for Martensite evaluation.
#[derive(Debug)]
pub struct ResolvedCircularPatternFeature<'a> {
    pub axis: ResolvedCircularAxis,
    pub orientation: CircularPatternOrientation,
    pub base_point: Option<[f64; 3]>,
    pub compute_method: CircularPatternComputeMethod,
    pub occurrences: Vec<ExtrusionPatternOccurrence>,
    pub target: ResolvedCircularPatternFeatureKind<'a>,
}
