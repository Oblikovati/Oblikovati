// SPDX-License-Identifier: GPL-2.0-only
//! Authored Freeform Torus primitive parameters, validation, and resolution (#3918).
use crate::{
    feature::work_plane::{WorkPlaneOrigin, WorkPlaneReference},
    sketch::SketchPlane,
};

/// Default Freeform Torus major radius in internal model units (50 mm = 5.0 cm).
pub const DEFAULT_TORUS_RADIUS_CM: f64 = 5.0;
/// Default Freeform Torus ring (tube) radius in internal model units (12 mm = 1.2 cm).
pub const DEFAULT_TORUS_RING_CM: f64 = 1.2;
/// Default Freeform Torus face count around the major radius.
pub const DEFAULT_TORUS_RADIUS_FACES: u32 = 8;
/// Default Freeform Torus face count around the minor ring cross-section.
pub const DEFAULT_TORUS_RING_FACES: u32 = 4;
/// Minimum allowed Freeform Torus face count around either closed loop.
pub const MIN_TORUS_FACES: u32 = 3;
/// Maximum allowed Freeform Torus face count around either closed loop.
pub const MAX_TORUS_FACES: u32 = 64;

/// Authored Freeform Torus primitive parameters (stored in internal cm units).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FreeformTorusSpec {
    pub plane: WorkPlaneReference,
    pub center_cm: [f64; 2],
    pub radius_cm: f64,
    pub ring_cm: f64,
    pub radius_faces: u32,
    pub ring_faces: u32,
    #[serde(default)]
    pub symmetry_x: bool,
    #[serde(default)]
    pub symmetry_y: bool,
    #[serde(default)]
    pub symmetry_z: bool,
}

impl Default for FreeformTorusSpec {
    fn default() -> Self {
        Self {
            plane: WorkPlaneReference::Origin(WorkPlaneOrigin::XY),
            center_cm: [0.0, 0.0],
            radius_cm: DEFAULT_TORUS_RADIUS_CM,
            ring_cm: DEFAULT_TORUS_RING_CM,
            radius_faces: DEFAULT_TORUS_RADIUS_FACES,
            ring_faces: DEFAULT_TORUS_RING_FACES,
            symmetry_x: false,
            symmetry_y: false,
            symmetry_z: false,
        }
    }
}

impl FreeformTorusSpec {
    /// Validate radii, face counts, and center coordinates; example: `spec.validate()?`.
    pub fn validate(&self) -> Result<(), String> {
        super::validate_center("torus", self.center_cm)?;
        let dims = [("radius", self.radius_cm), ("ring", self.ring_cm)];
        super::validate_positive_dims("torus", &dims)?;
        if self.radius_cm <= self.ring_cm + crate::tolerances::COARSE_SOLVER_TOL {
            let msg = format!(
                "freeform torus radius {} <= ring {}: expected major radius strictly greater than ring radius",
                self.radius_cm, self.ring_cm
            );
            return Err(msg);
        }
        let counts = [
            ("radius_faces", self.radius_faces),
            ("ring_faces", self.ring_faces),
        ];
        super::validate_face_counts("torus", &counts, MIN_TORUS_FACES..=MAX_TORUS_FACES)
    }
}

/// Resolved Freeform Torus primitive with concrete placement frame for Martensite evaluation.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedFreeformTorus {
    pub plane: SketchPlane,
    pub center_cm: [f64; 2],
    pub radius_cm: f64,
    pub ring_cm: f64,
    pub radius_faces: u32,
    pub ring_faces: u32,
    pub symmetry_x: bool,
    pub symmetry_y: bool,
    pub symmetry_z: bool,
}
