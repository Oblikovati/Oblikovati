// SPDX-License-Identifier: GPL-2.0-only
//! Freeform Quadball primitive recipe, validation, and resolved frame (#3918).
use crate::{
    feature::work_plane::{WorkPlaneOrigin, WorkPlaneReference},
    sketch::SketchPlane,
};

/// Default Freeform Quadball radius in internal model units (50 mm = 5.0 cm).
pub const DEFAULT_QUADBALL_RADIUS_CM: f64 = 5.0;
/// Default Freeform Quadball span count (`2 Span`).
pub const DEFAULT_QUADBALL_FACES: u32 = 2;
/// Minimum allowed Freeform Quadball span count (`1 Span`).
pub const MIN_QUADBALL_FACES: u32 = 1;
/// Maximum allowed Freeform Quadball span count.
pub const MAX_QUADBALL_FACES: u32 = 64;

/// Authored Freeform Quadball primitive parameters (stored in internal cm units).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FreeformQuadballSpec {
    pub plane: WorkPlaneReference,
    pub center_cm: [f64; 2],
    pub radius_cm: f64,
    pub faces: u32,
    #[serde(default)]
    pub symmetry_x: bool,
    #[serde(default)]
    pub symmetry_y: bool,
    #[serde(default)]
    pub symmetry_z: bool,
}

impl Default for FreeformQuadballSpec {
    fn default() -> Self {
        Self {
            plane: WorkPlaneReference::Origin(WorkPlaneOrigin::XY),
            center_cm: [0.0, 0.0],
            radius_cm: DEFAULT_QUADBALL_RADIUS_CM,
            faces: DEFAULT_QUADBALL_FACES,
            symmetry_x: false,
            symmetry_y: false,
            symmetry_z: false,
        }
    }
}

impl FreeformQuadballSpec {
    /// Validate radius, span count, and center coordinates; example: `spec.validate()?`.
    pub fn validate(&self) -> Result<(), String> {
        super::validate_center("quadball", self.center_cm)?;
        super::validate_positive_dims("quadball", &[("radius", self.radius_cm)])?;
        super::validate_face_counts(
            "quadball",
            &[("faces", self.faces)],
            MIN_QUADBALL_FACES..=MAX_QUADBALL_FACES,
        )
    }
}

/// Resolved Freeform Quadball primitive with concrete placement frame for Martensite evaluation.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedFreeformQuadball {
    pub plane: SketchPlane,
    pub center_cm: [f64; 2],
    pub radius_cm: f64,
    pub faces: u32,
    pub symmetry_x: bool,
    pub symmetry_y: bool,
    pub symmetry_z: bool,
}
