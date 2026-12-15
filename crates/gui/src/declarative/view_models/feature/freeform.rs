// SPDX-License-Identifier: GPL-2.0-only
//! GUI view-model DTOs for Freeform primitive and thicken dialogs (#4308).

use oblikovati_foundation::WorkAxisReference;
use std::fmt;

/// Maximum allowed Freeform Box subdivision face count per axis.
pub const MAX_BOX_FACES: u32 = 64;
/// Maximum allowed Freeform Cylinder subdivision face count per axis.
pub const MAX_CYLINDER_FACES: u32 = 64;
/// Minimum allowed Freeform Cylinder circumferential face count.
pub const MIN_CYLINDER_DIAMETER_FACES: u32 = 3;
/// Default Freeform Quadball span count (`2 Span`).
pub const DEFAULT_QUADBALL_FACES: u32 = 2;
/// Minimum allowed Freeform Quadball span count (`1 Span`).
pub const MIN_QUADBALL_FACES: u32 = 1;
/// Maximum allowed Freeform Quadball span count.
pub const MAX_QUADBALL_FACES: u32 = 64;
/// Maximum allowed Freeform Sphere longitude/latitude subdivision count.
pub const MAX_SPHERE_SUBDIVISIONS: u32 = 64;
/// Minimum allowed Freeform Torus face count around either closed loop.
pub const MIN_TORUS_FACES: u32 = 3;
/// Maximum allowed Freeform Torus face count around either closed loop.
pub const MAX_TORUS_FACES: u32 = 64;

/// Height placement direction relative to the selected placement plane.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FreeformBoxDirection {
    #[default]
    OneSide,
    Symmetric,
}

impl FreeformBoxDirection {
    /// Human-readable label for UI tooltips and diagnostics.
    pub const fn label(self) -> &'static str {
        match self {
            Self::OneSide => "One Side",
            Self::Symmetric => "Symmetric",
        }
    }
}

impl fmt::Display for FreeformBoxDirection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

/// Height placement direction for Freeform Cylinder.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FreeformCylinderDirection {
    OneSide,
    #[default]
    Symmetric,
}

impl FreeformCylinderDirection {
    /// Human-readable label for UI tooltips and diagnostics.
    pub const fn label(self) -> &'static str {
        match self {
            Self::OneSide => "Direction 1",
            Self::Symmetric => "Direction 2",
        }
    }
}

impl fmt::Display for FreeformCylinderDirection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

/// Direction mode for Freeform Thicken.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FreeformThickenDirection {
    #[default]
    Normal,
    Axis(WorkAxisReference),
}

/// Corner/edge transition type for Freeform Thicken.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FreeformThickenType {
    #[default]
    Sharp,
    Soft,
    NoEdge,
}

impl FreeformThickenType {
    /// Human-readable UI label matching the Freeform Thicken dialog.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Sharp => "Sharp",
            Self::Soft => "Soft",
            Self::NoEdge => "No Edge",
        }
    }
}
