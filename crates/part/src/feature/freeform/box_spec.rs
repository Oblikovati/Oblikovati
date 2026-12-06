// SPDX-License-Identifier: GPL-2.0-only
//! Freeform Box primitive recipe, validation, and resolved frame (#3918).
use crate::{
    feature::work_plane::{WorkPlaneOrigin, WorkPlaneReference},
    sketch::SketchPlane,
};
use std::fmt;

/// Default Freeform Box length in internal model units (75 mm = 7.5 cm).
pub const DEFAULT_BOX_LENGTH_CM: f64 = 7.5;
/// Default Freeform Box width in internal model units (50 mm = 5.0 cm).
pub const DEFAULT_BOX_WIDTH_CM: f64 = 5.0;
/// Default Freeform Box height in internal model units (25 mm = 2.5 cm).
pub const DEFAULT_BOX_HEIGHT_CM: f64 = 2.5;
/// Default Freeform Box subdivision face count per axis.
pub const DEFAULT_BOX_FACES: u32 = 2;
/// Maximum allowed Freeform Box subdivision face count per axis.
pub const MAX_BOX_FACES: u32 = 64;

/// Height placement direction relative to the selected placement plane.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum FreeformBoxDirection {
    /// Box spans `[0, +height]` along the placement plane normal.
    #[default]
    OneSide,
    /// Box spans `[-height/2, +height/2]` symmetrically about the placement plane.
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

/// Authored Freeform Box primitive parameters (stored in internal cm units).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FreeformBoxSpec {
    pub plane: WorkPlaneReference,
    pub center_cm: [f64; 2],
    pub length_cm: f64,
    pub width_cm: f64,
    pub height_cm: f64,
    pub length_faces: u32,
    pub width_faces: u32,
    pub height_faces: u32,
    #[serde(default)]
    pub direction: FreeformBoxDirection,
    #[serde(default)]
    pub symmetry_length: bool,
    #[serde(default)]
    pub symmetry_width: bool,
    #[serde(default)]
    pub symmetry_height: bool,
}

impl Default for FreeformBoxSpec {
    fn default() -> Self {
        Self {
            plane: WorkPlaneReference::Origin(WorkPlaneOrigin::XY),
            center_cm: [0.0, 0.0],
            length_cm: DEFAULT_BOX_LENGTH_CM,
            width_cm: DEFAULT_BOX_WIDTH_CM,
            height_cm: DEFAULT_BOX_HEIGHT_CM,
            length_faces: DEFAULT_BOX_FACES,
            width_faces: DEFAULT_BOX_FACES,
            height_faces: DEFAULT_BOX_FACES,
            direction: FreeformBoxDirection::OneSide,
            symmetry_length: false,
            symmetry_width: false,
            symmetry_height: false,
        }
    }
}

impl FreeformBoxSpec {
    /// Validate dimensions, face counts, and center coordinates; example: `spec.validate()?`.
    pub fn validate(&self) -> Result<(), String> {
        for (name, value) in [
            ("center_x", self.center_cm[0]),
            ("center_y", self.center_cm[1]),
        ] {
            if !value.is_finite() {
                return Err(format!("freeform box {name} {value}: expected finite cm"));
            }
        }
        for (name, value) in [
            ("length", self.length_cm),
            ("width", self.width_cm),
            ("height", self.height_cm),
        ] {
            if !value.is_finite() || value <= crate::tolerances::COARSE_SOLVER_TOL {
                return Err(format!(
                    "freeform box {name} {value}: expected finite positive cm > 1e-5"
                ));
            }
        }
        for (name, faces) in [
            ("length_faces", self.length_faces),
            ("width_faces", self.width_faces),
            ("height_faces", self.height_faces),
        ] {
            if !(1..=MAX_BOX_FACES).contains(&faces) {
                return Err(format!(
                    "freeform box {name} {faces}: expected 1..={MAX_BOX_FACES}"
                ));
            }
        }
        Ok(())
    }
}

/// Resolved Freeform Box primitive with concrete placement frame for Martensite evaluation.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedFreeformBox {
    pub plane: SketchPlane,
    pub center_cm: [f64; 2],
    pub length_cm: f64,
    pub width_cm: f64,
    pub height_cm: f64,
    pub length_faces: u32,
    pub width_faces: u32,
    pub height_faces: u32,
    pub direction: FreeformBoxDirection,
    pub symmetry_length: bool,
    pub symmetry_width: bool,
    pub symmetry_height: bool,
}
