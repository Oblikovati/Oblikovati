// SPDX-License-Identifier: GPL-2.0-only
//! Authored Part Freeform Cylinder primitive specification, validation, and resolution (#3918).
use super::super::work_plane::{WorkPlaneOrigin, WorkPlaneReference};
use crate::sketch::SketchPlane;
use std::fmt;

/// Default Freeform Cylinder radius in internal model units (50 mm = 5.0 cm).
pub const DEFAULT_CYLINDER_RADIUS_CM: f64 = 5.0;
/// Default Freeform Cylinder height in internal model units (50 mm = 5.0 cm).
pub const DEFAULT_CYLINDER_HEIGHT_CM: f64 = 5.0;
/// Default Freeform Cylinder circumferential face count.
pub const DEFAULT_CYLINDER_DIAMETER_FACES: u32 = 4;
/// Default Freeform Cylinder height face count.
pub const DEFAULT_CYLINDER_HEIGHT_FACES: u32 = 2;
/// Minimum allowed Freeform Cylinder circumferential face count.
pub const MIN_CYLINDER_DIAMETER_FACES: u32 = 3;
/// Maximum allowed Freeform Cylinder subdivision face count per axis.
pub const MAX_CYLINDER_FACES: u32 = 64;

/// Height placement direction relative to the selected placement plane.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum FreeformCylinderDirection {
    /// Direction 1: spans `[0, +height]` along the placement plane normal.
    OneSide,
    /// Direction 2 (default): spans `[-height/2, +height/2]` symmetrically about the placement plane.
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

/// Authored Freeform Cylinder primitive parameters (stored in internal cm units).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FreeformCylinderSpec {
    pub plane: WorkPlaneReference,
    pub center_cm: [f64; 2],
    pub radius_cm: f64,
    pub height_cm: f64,
    pub diameter_faces: u32,
    pub height_faces: u32,
    #[serde(default)]
    pub direction: FreeformCylinderDirection,
    #[serde(default = "default_capped")]
    pub capped: bool,
    #[serde(default)]
    pub symmetry_x: bool,
    #[serde(default)]
    pub symmetry_y: bool,
    #[serde(default)]
    pub symmetry_z: bool,
}

fn default_capped() -> bool {
    true
}

impl Default for FreeformCylinderSpec {
    fn default() -> Self {
        Self {
            plane: WorkPlaneReference::Origin(WorkPlaneOrigin::XY),
            center_cm: [0.0, 0.0],
            radius_cm: DEFAULT_CYLINDER_RADIUS_CM,
            height_cm: DEFAULT_CYLINDER_HEIGHT_CM,
            diameter_faces: DEFAULT_CYLINDER_DIAMETER_FACES,
            height_faces: DEFAULT_CYLINDER_HEIGHT_FACES,
            direction: FreeformCylinderDirection::Symmetric,
            capped: true,
            symmetry_x: false,
            symmetry_y: false,
            symmetry_z: false,
        }
    }
}

impl FreeformCylinderSpec {
    /// Validate radius, height, face counts, and center coordinates; example: `spec.validate()?`.
    pub fn validate(&self) -> Result<(), String> {
        for (name, value) in [
            ("center_x", self.center_cm[0]),
            ("center_y", self.center_cm[1]),
        ] {
            if !value.is_finite() {
                return Err(format!(
                    "freeform cylinder {name} {value}: expected finite cm"
                ));
            }
        }
        for (name, value) in [("radius", self.radius_cm), ("height", self.height_cm)] {
            if !value.is_finite() || value <= crate::tolerances::COARSE_SOLVER_TOL {
                return Err(format!(
                    "freeform cylinder {name} {value}: expected finite positive cm > 1e-5"
                ));
            }
        }
        if !(MIN_CYLINDER_DIAMETER_FACES..=MAX_CYLINDER_FACES).contains(&self.diameter_faces) {
            return Err(format!(
                "freeform cylinder diameter_faces {}: expected {MIN_CYLINDER_DIAMETER_FACES}..={MAX_CYLINDER_FACES}",
                self.diameter_faces
            ));
        }
        if !(1..=MAX_CYLINDER_FACES).contains(&self.height_faces) {
            return Err(format!(
                "freeform cylinder height_faces {}: expected 1..={MAX_CYLINDER_FACES}",
                self.height_faces
            ));
        }
        Ok(())
    }
}

/// Resolved Freeform Cylinder primitive with concrete placement frame for Martensite evaluation.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedFreeformCylinder {
    pub plane: SketchPlane,
    pub center_cm: [f64; 2],
    pub radius_cm: f64,
    pub height_cm: f64,
    pub diameter_faces: u32,
    pub height_faces: u32,
    pub direction: FreeformCylinderDirection,
    pub capped: bool,
    pub symmetry_x: bool,
    pub symmetry_y: bool,
    pub symmetry_z: bool,
}
