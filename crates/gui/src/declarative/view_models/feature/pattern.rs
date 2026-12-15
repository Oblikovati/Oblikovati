// SPDX-License-Identifier: GPL-2.0-only
//! GUI view-model DTOs for Part pattern, mirror, and iMate dialogs (#4308).

use oblikovati_foundation::DatumFeatureId as FeatureId;

/// Whether a rectangular pattern replicates selected features or whole solid bodies.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PatternTargetMode {
    #[default]
    Features,
    Solid,
}

/// Authored direction reference preserved across reopen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PatternDirectionRef {
    OriginX,
    OriginY,
    OriginZ,
    WorkAxis(FeatureId),
    Custom([f64; 3]),
}

impl PatternDirectionRef {
    pub fn label(self) -> String {
        match self {
            Self::OriginX => "X Axis".into(),
            Self::OriginY => "Y Axis".into(),
            Self::OriginZ => "Z Axis".into(),
            Self::WorkAxis(id) => format!("Work Axis {}", id.0),
            Self::Custom(_) => "1 Edge".into(),
        }
    }

    pub fn unit_vector(self) -> Option<[f64; 3]> {
        match self {
            Self::OriginX => Some([1.0, 0.0, 0.0]),
            Self::OriginY => Some([0.0, 1.0, 0.0]),
            Self::OriginZ => Some([0.0, 0.0, 1.0]),
            Self::WorkAxis(_) => None,
            Self::Custom(v) => {
                let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
                (len > 1.0e-12).then(|| [v[0] / len, v[1] / len, v[2] / len])
            }
        }
    }
}

/// Distribution strategy along one rectangular pattern direction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RectangularDistribution {
    #[default]
    Spacing,
    Distance,
    CurveLength,
}

impl RectangularDistribution {
    pub fn label(self) -> &'static str {
        match self {
            Self::Spacing => "Spacing",
            Self::Distance => "Distance",
            Self::CurveLength => "Curve Length",
        }
    }
}

/// Compute / creation strategy offered under Advanced Properties.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PatternCreationMethod {
    #[default]
    Optimized,
    Identical,
    Adjust,
}

impl PatternCreationMethod {
    pub fn label(self) -> &'static str {
        match self {
            Self::Optimized => "Optimized",
            Self::Identical => "Identical",
            Self::Adjust => "Adjust",
        }
    }
}

/// Orientation rule for patterned occurrences.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PatternOrientation {
    #[default]
    Identical,
    Direction1,
}

impl PatternOrientation {
    pub fn label(self) -> &'static str {
        match self {
            Self::Identical => "Identical",
            Self::Direction1 => "Direction 1",
        }
    }
}

/// Boundary extent inclusion mode for rectangular patterns.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PatternBoundaryInclusion {
    #[default]
    AllInside,
    Centroid,
    OccurrenceBase,
}

impl PatternBoundaryInclusion {
    pub fn label(self) -> &'static str {
        match self {
            Self::AllInside => "All Inside",
            Self::Centroid => "Centroid",
            Self::OccurrenceBase => "Occurrence Base",
        }
    }
}

/// Reference point used when `PatternBoundaryInclusion::OccurrenceBase` is active.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PatternPointRef {
    OriginCenter,
    Point([f64; 3]),
}

impl PatternPointRef {
    pub fn coordinates(self) -> [f64; 3] {
        match self {
            Self::OriginCenter => [0.0, 0.0, 0.0],
            Self::Point(coords) => coords,
        }
    }
}

/// How the authored angle determines the interval between circular occurrences.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CircularPatternSpacing {
    Sweep,
    Between,
    Fitted,
}

/// Built-in origin axis shortcut for circular pattern rotation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CircularPatternOriginAxis {
    X,
    Y,
    Z,
}

impl CircularPatternOriginAxis {
    pub const fn label(self) -> &'static str {
        match self {
            Self::X => "X Axis",
            Self::Y => "Y Axis",
            Self::Z => "Z Axis",
        }
    }

    pub const fn direction(self) -> [f64; 3] {
        match self {
            Self::X => [1.0, 0.0, 0.0],
            Self::Y => [0.0, 1.0, 0.0],
            Self::Z => [0.0, 0.0, 1.0],
        }
    }
}

/// Authored rotation axis reference.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CircularPatternAxisRef {
    Origin(CircularPatternOriginAxis),
    WorkAxis(FeatureId),
    Custom {
        origin: [f64; 3],
        direction: [f64; 3],
    },
}

/// Occurrence orientation mode along the circular path.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CircularPatternOrientation {
    #[default]
    Rotational,
    Fixed,
}

impl CircularPatternOrientation {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Rotational => "Rotational",
            Self::Fixed => "Fixed",
        }
    }
}

/// Point reference for Orientation Base Point or Extents Occurrence Base.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CircularPatternPointRef {
    OriginCenter,
    WorkPoint(FeatureId),
    Custom([f64; 3]),
}

impl CircularPatternPointRef {
    pub const fn short_label(self) -> &'static str {
        match self {
            Self::OriginCenter => "Center Point",
            Self::WorkPoint(_) => "Work Point",
            Self::Custom(_) => "Point",
        }
    }
}

/// Custom angular override for a specific non-seed occurrence.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CircularPatternIrregularMember {
    pub member_index: u32,
    pub angle_radians: f64,
}

/// Creation / compute method offered for circular patterns.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CircularPatternComputeMethod {
    Optimized,
    #[default]
    Identical,
    Adjust,
}

impl CircularPatternComputeMethod {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Optimized => "Optimized",
            Self::Identical => "Identical",
            Self::Adjust => "Adjust",
        }
    }
}

/// Extents boundary inclusion test mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CircularPatternInclusion {
    #[default]
    Centroid,
    Entire,
    BasePoint,
}

impl CircularPatternInclusion {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Centroid => "Centroid",
            Self::Entire => "Entire",
            Self::BasePoint => "Base Point",
        }
    }
}

/// Mirror target mode: individual features or an entire solid body.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MirrorMode {
    #[default]
    Features,
    Solid,
}

/// Creation / compute method offered for feature mirrors.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MirrorComputeMethod {
    Optimized,
    #[default]
    Identical,
    Adjust,
}

impl MirrorComputeMethod {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Optimized => "Optimized",
            Self::Identical => "Identical",
            Self::Adjust => "Adjust",
        }
    }
}

/// Solid-body mirror output mode when retaining the original body.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MirrorSolidOperation {
    #[default]
    NewSolid,
    Join,
}

/// Built-in origin plane shortcut for a mirror plane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MirrorOriginPlane {
    Xy,
    Yz,
    Xz,
}

impl MirrorOriginPlane {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Xy => "XY Plane",
            Self::Yz => "YZ Plane",
            Self::Xz => "XZ Plane",
        }
    }

    pub const fn normal(self) -> [f64; 3] {
        match self {
            Self::Xy => [0.0, 0.0, 1.0],
            Self::Yz => [1.0, 0.0, 0.0],
            Self::Xz => [0.0, 1.0, 0.0],
        }
    }
}

/// Authored mirror plane reference.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MirrorPlaneRef {
    Origin(MirrorOriginPlane),
    WorkPlane(FeatureId),
    Custom { origin: [f64; 3], normal: [f64; 3] },
}

/// Occurrence orientation mode for a Sketch Driven Pattern.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SketchDrivenPatternOrientation {
    #[default]
    Identical,
    ReferenceFace,
}

impl SketchDrivenPatternOrientation {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Identical => "Identical",
            Self::ReferenceFace => "Reference Face",
        }
    }
}

/// Creation / compute method offered for Sketch Driven Pattern features.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SketchDrivenPatternComputeMethod {
    Optimized,
    #[default]
    Identical,
    Adjust,
}

impl SketchDrivenPatternComputeMethod {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Optimized => "Optimized",
            Self::Identical => "Identical",
            Self::Adjust => "Adjust",
        }
    }
}

/// Optional explicit base point for shifting patterned occurrences.
#[derive(Clone, Debug, PartialEq)]
pub enum SketchDrivenPatternBasePoint {
    Vertex(Vec<u8>),
    Coordinates([f64; 3]),
}

impl SketchDrivenPatternBasePoint {
    pub fn same_recipe(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Vertex(a), Self::Vertex(b)) => a == b,
            (Self::Coordinates(a), Self::Coordinates(b)) => {
                a.map(f64::to_bits) == b.map(f64::to_bits)
            }
            _ => false,
        }
    }
}
