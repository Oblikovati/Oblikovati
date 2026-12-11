// SPDX-License-Identifier: GPL-2.0-only
//! GUI view-model DTOs for Part Modify feature dialogs (#4308).

use super::{HoleOriginPlane, PrismBoolean};
use oblikovati_foundation::{
    DatumFeatureId as FeatureId, DocumentSketchId, SketchLocalEntityId as SketchEntityId,
};
use std::fmt;

/// Which field in the Partial chamfer table is computed from the other two and edge length.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChamferDrivenDimension {
    ToStart,
    #[default]
    Chamfer,
    ToEnd,
}

/// Chamfer sizing mode selectable in the Chamfer dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChamferMode {
    #[default]
    EqualDistance,
    DistanceAndAngle,
    TwoDistances,
}

/// Advanced Properties flags persisted on a Fillet feature.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FilletAdvancedOptions {
    pub roll_along_sharp_edges: bool,
    pub rolling_ball_where_possible: bool,
    pub preserve_all_features: bool,
    pub automatic_edge_chain: bool,
}

impl Default for FilletAdvancedOptions {
    fn default() -> Self {
        Self {
            roll_along_sharp_edges: false,
            rolling_ball_where_possible: true,
            preserve_all_features: true,
            automatic_edge_chain: false,
        }
    }
}

/// Cross-section continuity across filleted faces.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FilletContinuity {
    #[default]
    Tangent,
    SmoothG2,
}

/// Primary mode of a Part Modify Fillet feature.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FilletMode {
    #[default]
    Constant,
    Variable,
    CornerSetback,
}

/// Approximation tolerance mode when `allow_approximation` is enabled.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ShellApproximationTolerance {
    #[default]
    Optimized,
    Specified,
}

/// Approximation bias mode when `allow_approximation` is enabled.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ShellApproximationType {
    #[default]
    Mean,
    NeverTooThin,
    NeverTooThick,
}

/// The side on which the shell wall is constructed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ShellDirection {
    #[default]
    Inside,
    Outside,
    Both,
}

/// Corner join / behavior mode in the Shell Properties panel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ShellType {
    #[default]
    Sharp,
    Rounded,
}

/// Extended v2 Shell options.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShellOptions {
    pub shell_type: ShellType,
    pub allow_approximation: bool,
    pub approximation_type: ShellApproximationType,
    pub approximation_tolerance: ShellApproximationTolerance,
    pub approximation_percent: f64,
}

impl Default for ShellOptions {
    fn default() -> Self {
        Self {
            shell_type: ShellType::Sharp,
            allow_approximation: false,
            approximation_type: ShellApproximationType::Mean,
            approximation_tolerance: ShellApproximationTolerance::Optimized,
            approximation_percent: 25.0,
        }
    }
}

/// Angle interpretation in the Draft Options drawer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DraftAngleMode {
    #[default]
    Absolute,
    Relative,
}

/// Neutral-element method used by a Part Modify Draft feature.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DraftMode {
    #[default]
    FixedEdge,
    FixedPlane,
    PartingTool,
}

/// Neutral parting geometry for `DraftMode::PartingTool`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DraftPartingTool {
    OriginPlane(HoleOriginPlane),
    WorkPlane(FeatureId),
    Face(Vec<u8>),
}

/// Boolean operation selected for a Part Modify Combine feature.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CombineOperation {
    #[default]
    Join,
    Cut,
    Intersect,
}

impl CombineOperation {
    /// Map to the shared solid Boolean kind.
    pub fn prism_boolean(self) -> PrismBoolean {
        match self {
            Self::Join => PrismBoolean::Join,
            Self::Cut => PrismBoolean::Cut,
            Self::Intersect => PrismBoolean::Intersect,
        }
    }
}

impl fmt::Display for CombineOperation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Join => f.write_str("Join"),
            Self::Cut => f.write_str("Cut"),
            Self::Intersect => f.write_str("Intersect"),
        }
    }
}

/// Which side(s) of a split solid body to retain in `SplitMode::Solid`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SplitKeepSide {
    #[default]
    Both,
    SideA,
    SideB,
}

impl fmt::Display for SplitKeepSide {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Both => f.write_str("Keep Both"),
            Self::SideA => f.write_str("Keep Side A"),
            Self::SideB => f.write_str("Keep Side B"),
        }
    }
}

/// Mode of a Part Modify Split feature.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SplitMode {
    #[default]
    Faces,
    Solid,
}

impl fmt::Display for SplitMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Faces => f.write_str("Split Face"),
            Self::Solid => f.write_str("Split Solid"),
        }
    }
}

/// Splitting tool reference (open sketch curve, Origin plane, or Work Plane).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SplitTool {
    SketchCurve {
        sketch: DocumentSketchId,
        entity: SketchEntityId,
    },
    OriginPlane(HoleOriginPlane),
    WorkPlane(FeatureId),
}

/// Tolerance policy used when `allow_approximation` is enabled.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThickenApproximationTolerance {
    #[default]
    Optimized,
    Specified,
}

/// Approximation bias used when `allow_approximation` is enabled.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThickenApproximationType {
    #[default]
    Mean,
    NeverTooThin,
    NeverTooThick,
}

impl ThickenApproximationType {
    /// Display caption in the Thicken/Offset Advanced Properties dropdown.
    pub const fn label(self) -> &'static str {
        match self {
            Self::NeverTooThin => "Never too thin",
            Self::NeverTooThick => "Never too thick",
            Self::Mean => "Mean",
        }
    }
}

/// Solid Boolean output option for Thicken/Offset in Solid mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThickenBoolean {
    #[default]
    Join,
    Cut,
    Intersect,
    NewSolid,
}

impl fmt::Display for ThickenBoolean {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Join => f.write_str("Join"),
            Self::Cut => f.write_str("Cut"),
            Self::Intersect => f.write_str("Intersect"),
            Self::NewSolid => f.write_str("New Solid"),
        }
    }
}

/// Offset/thicken direction relative to the selected face normal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThickenDirection {
    Negative,
    #[default]
    Positive,
    Symmetric,
}

/// Output mode selected for a Part Modify Thicken/Offset feature.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThickenOutputMode {
    #[default]
    Solid,
    Surface,
}

impl ThickenOutputMode {
    /// Whether this feature creates an offset surface shell rather than a thickened solid.
    pub const fn is_surface(self) -> bool {
        matches!(self, Self::Surface)
    }
}

/// Bend direction relative to the bend-line sketch plane normal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BendDirection {
    #[default]
    Up,
    Down,
}

impl BendDirection {
    pub const ALL: [Self; 2] = [Self::Up, Self::Down];
    pub const fn label(self) -> &'static str {
        match self {
            Self::Up => "Direction 1",
            Self::Down => "Direction 2",
        }
    }
}

impl fmt::Display for BendDirection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

/// Parameter pair controlling bend geometry in Part Modify Bend Part.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BendMethod {
    #[default]
    RadiusAndAngle,
    RadiusAndArcLength,
    ArcLengthAndAngle,
}

impl BendMethod {
    pub const ALL: [Self; 3] = [
        Self::RadiusAndAngle,
        Self::RadiusAndArcLength,
        Self::ArcLengthAndAngle,
    ];
    pub const fn label(self) -> &'static str {
        match self {
            Self::RadiusAndAngle => "Radius and Angle",
            Self::RadiusAndArcLength => "Radius and Arc Length",
            Self::ArcLengthAndAngle => "Arc Length and Angle",
        }
    }
}

impl fmt::Display for BendMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

/// Which side(s) of the bend line deform while bending the part.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BendSide {
    #[default]
    First,
    Second,
    Both,
}

impl BendSide {
    pub const ALL: [Self; 3] = [Self::First, Self::Second, Self::Both];
    pub const fn label(self) -> &'static str {
        match self {
            Self::First => "Side 1",
            Self::Second => "Side 2",
            Self::Both => "Both Sides",
        }
    }
}

impl fmt::Display for BendSide {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}
