// SPDX-License-Identifier: GPL-2.0-only
//! GUI view-model DTOs for sketch-based solid, hole, slot, and thread dialogs (#4308).

use oblikovati_foundation::{
    DatumFeatureId as FeatureId, SketchLocalEntityId as SketchEntityId, WorkAxisReference,
};

/// Boolean operations that replace a named extrusion target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrismBoolean {
    Cut,
    Join,
    Intersect,
}

impl std::fmt::Display for PrismBoolean {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Cut => f.write_str("Cut"),
            Self::Join => f.write_str("Join"),
            Self::Intersect => f.write_str("Intersect"),
        }
    }
}

/// Placement of an extrusion span relative to its source sketch plane.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SketchPrismDirection {
    #[default]
    Positive,
    Negative,
    Symmetric,
    Asymmetric,
}

/// One authored curve in a directed boundary; reversal changes traversal, not identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SketchDirectedCurve {
    pub curve: SketchEntityId,
    pub reversed: bool,
}

/// Explicit ordered boundaries over shared authored endpoints.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SketchPrismSelection {
    pub outer: Vec<SketchDirectedCurve>,
    pub holes: Vec<Vec<SketchDirectedCurve>>,
}

/// Direction of an angular revolution around its axis.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SketchRevolveDirection {
    #[default]
    Positive,
    Negative,
    Symmetric,
    Asymmetric,
}

/// Axis source for a Coil: an origin/work axis or an explicit sketch line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoilAxisSource {
    WorkAxis(WorkAxisReference),
    SketchLine(SketchEntityId),
}

/// Winding sense about the coil axis.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CoilHandedness {
    #[default]
    Left,
    Right,
}

/// Coil sizing method (two of pitch/revolutions/height, or flat outward spiral).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CoilMethod {
    #[default]
    PitchAndRevolution,
    RevolutionAndHeight,
    PitchAndHeight,
    Spiral,
}

/// Emboss flavour (raise off face, engrave into face, or level to sketch plane).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EmbossType {
    #[default]
    EmbossFromFace,
    EngraveFromFace,
    EmbossEngraveFromPlane,
}

/// Orientation of the rib wall relative to its profile sketch plane.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RibDirection {
    #[default]
    NormalToSketchPlane,
    ParallelToSketchPlane,
}

/// Which side of the open profile curve the rib thickness grows on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RibThickenSide {
    #[default]
    Symmetric,
    Side1,
    Side2,
}

/// Which end holds the nominal rib thickness when draft is applied.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RibThicknessPlane {
    #[default]
    AtTop,
    AtRoot,
}

/// Clearance fit selection for fastener-based clearance holes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HoleFastenerFit {
    Close,
    #[default]
    Normal,
    Loose,
}

impl HoleFastenerFit {
    /// Human-readable fit name for the Clearance Hole UI.
    pub fn label(self) -> &'static str {
        match self {
            Self::Close => "Close",
            Self::Normal => "Normal",
            Self::Loose => "Loose",
        }
    }
}

/// Authored fastener clearance selection stored on Clearance holes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HoleFastenerSpec {
    pub standard: String,
    pub fastener_type: String,
    pub size: String,
    pub fit: HoleFastenerFit,
}

/// Hole feature classification matching the four Hole Properties type icons.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HoleKind {
    #[default]
    Simple,
    Clearance,
    Tapped,
    TaperTapped,
}

/// Canonical Part origin plane selectable as a Hole `To Surface` terminator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HoleOriginPlane {
    Xy,
    Xz,
    Yz,
}

impl HoleOriginPlane {
    /// Return the origin point and unit normal for this canonical plane.
    pub fn frame(self) -> ([f64; 3], [f64; 3]) {
        match self {
            Self::Xy => ([0., 0., 0.], [0., 0., 1.]),
            Self::Xz => ([0., 0., 0.], [0., 1., 0.]),
            Self::Yz => ([0., 0., 0.], [1., 0., 0.]),
        }
    }

    /// Return the browser display name for this origin plane.
    pub fn label(self) -> &'static str {
        match self {
            Self::Xy => "XY Plane",
            Self::Xz => "XZ Plane",
            Self::Yz => "YZ Plane",
        }
    }

    /// Parse a canonical browser plane label into an origin plane.
    pub fn from_label(label: &str) -> Option<Self> {
        let normalized = label.trim().to_ascii_lowercase();
        if normalized.starts_with("xy") {
            Some(Self::Xy)
        } else if normalized.starts_with("xz") {
            Some(Self::Xz)
        } else if normalized.starts_with("yz") {
            Some(Self::Yz)
        } else {
            None
        }
    }
}

/// Named surface, origin plane, or custom work plane terminating a `To Surface` Hole or Slot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HoleTerminationSurface {
    OriginPlane(HoleOriginPlane),
    WorkPlane(FeatureId),
    Face(Vec<u8>),
}

/// Authored thread metadata stored on Tapped and Taper Tapped holes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HoleThreadSpec {
    pub profile: String,
    pub designation: String,
    pub full_depth: bool,
    pub left_hand: bool,
}

/// Center-mark display choice retained on a Slot feature.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SlotCenterMarks {
    #[default]
    None,
    Center,
    EndCenters,
    All,
}

/// End geometry of a machined slot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SlotShape {
    #[default]
    Rounded,
    Rectangular,
}

/// Helical direction of a standard thread.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThreadHandedness {
    #[default]
    RightHand,
    LeftHand,
}

/// Authored thread standard, nominal size, designation, class, and hand.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThreadSpecification {
    pub thread_type: String,
    pub size: String,
    pub designation: String,
    pub class: String,
    pub handedness: ThreadHandedness,
}

/// Output body kind for a Loft feature.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SketchLoftOutput {
    #[default]
    Solid,
    Surface,
}

/// First section takeoff tangent angle and dimensionless weight for a Loft surface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LoftTakeoffCondition {
    pub angle_degrees: f64,
    pub weight: f64,
}

impl LoftTakeoffCondition {
    /// Validate a weighted tangent, e.g. `LoftTakeoffCondition::new(90., 1.)?`.
    pub fn new(angle_degrees: f64, weight: f64) -> Result<Self, String> {
        if !angle_degrees.is_finite()
            || !(0. ..=180.).contains(&angle_degrees)
            || !weight.is_finite()
            || weight <= 0.
        {
            return Err(format!(
                "Loft takeoff ({angle_degrees}, {weight}): expected 0 to 180 degrees and a finite positive weight"
            ));
        }
        Ok(Self {
            angle_degrees,
            weight,
        })
    }
}

/// Intermediate placed section along a Loft centerline.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SketchLoftPlacedSection {
    pub position: f64,
    pub area_scale: f64,
}

impl SketchLoftPlacedSection {
    /// Validate one intermediate section, e.g. `SketchLoftPlacedSection::new(0.5, 1.0)?`.
    pub fn new(position: f64, area_scale: f64) -> Result<Self, String> {
        if !position.is_finite()
            || position <= 0.
            || position >= 1.
            || !area_scale.is_finite()
            || area_scale <= 0.
        {
            return Err(format!(
                "placed Loft section ({position}, {area_scale}): expected a position strictly between 0 and 1 and a finite positive area multiplier"
            ));
        }
        Ok(Self {
            position,
            area_scale,
        })
    }
}
