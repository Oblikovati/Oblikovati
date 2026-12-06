// SPDX-License-Identifier: GPL-2.0-only
//! Freeform Plane primitive recipe, validation, and resolved frame (#3918).
use super::MAX_BOX_FACES;
use crate::{
    feature::work_plane::{WorkPlaneOrigin, WorkPlaneReference},
    sketch::SketchPlane,
};

/// Default Freeform Plane length in internal model units (75 mm = 7.5 cm).
pub const DEFAULT_PLANE_LENGTH_CM: f64 = 7.5;
/// Default Freeform Plane width in internal model units (50 mm = 5.0 cm).
pub const DEFAULT_PLANE_WIDTH_CM: f64 = 5.0;
/// Default Freeform Plane subdivision face count per axis.
pub const DEFAULT_PLANE_FACES: u32 = 2;

/// Authored Freeform Plane primitive parameters (stored in internal cm units).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FreeformPlaneSpec {
    pub plane: WorkPlaneReference,
    pub center_cm: [f64; 2],
    pub length_cm: f64,
    pub width_cm: f64,
    pub length_faces: u32,
    pub width_faces: u32,
    #[serde(default)]
    pub symmetry_length: bool,
    #[serde(default)]
    pub symmetry_width: bool,
}

impl Default for FreeformPlaneSpec {
    fn default() -> Self {
        Self {
            plane: WorkPlaneReference::Origin(WorkPlaneOrigin::XY),
            center_cm: [0.0, 0.0],
            length_cm: DEFAULT_PLANE_LENGTH_CM,
            width_cm: DEFAULT_PLANE_WIDTH_CM,
            length_faces: DEFAULT_PLANE_FACES,
            width_faces: DEFAULT_PLANE_FACES,
            symmetry_length: false,
            symmetry_width: false,
        }
    }
}

impl FreeformPlaneSpec {
    /// Validate dimensions, face counts, and center coordinates; example: `spec.validate()?`.
    pub fn validate(&self) -> Result<(), String> {
        for (name, value) in [
            ("center_x", self.center_cm[0]),
            ("center_y", self.center_cm[1]),
        ] {
            if !value.is_finite() {
                return Err(format!("freeform plane {name} {value}: expected finite cm"));
            }
        }
        for (name, value) in [("length", self.length_cm), ("width", self.width_cm)] {
            if !value.is_finite() || value <= crate::tolerances::COARSE_SOLVER_TOL {
                return Err(format!(
                    "freeform plane {name} {value}: expected finite positive cm > 1e-5"
                ));
            }
        }
        for (name, faces) in [
            ("length_faces", self.length_faces),
            ("width_faces", self.width_faces),
        ] {
            if !(1..=MAX_BOX_FACES).contains(&faces) {
                return Err(format!(
                    "freeform plane {name} {faces}: expected 1..={MAX_BOX_FACES}"
                ));
            }
        }
        Ok(())
    }
}

/// Resolved Freeform Plane primitive with concrete placement frame for Martensite evaluation.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedFreeformPlane {
    pub plane: SketchPlane,
    pub center_cm: [f64; 2],
    pub length_cm: f64,
    pub width_cm: f64,
    pub length_faces: u32,
    pub width_faces: u32,
    pub symmetry_length: bool,
    pub symmetry_width: bool,
}
