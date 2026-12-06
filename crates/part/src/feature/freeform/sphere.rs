// SPDX-License-Identifier: GPL-2.0-only
//! Freeform Sphere primitive recipe, validation, and resolved frame (#3918).
use crate::{
    feature::work_plane::{WorkPlaneOrigin, WorkPlaneReference},
    sketch::SketchPlane,
};

/// Default Freeform Sphere radius in internal model units (50 mm = 5.0 cm).
pub const DEFAULT_SPHERE_RADIUS_CM: f64 = 5.0;
/// Default Freeform Sphere longitude subdivision count.
pub const DEFAULT_SPHERE_LONGITUDE: u32 = 4;
/// Default Freeform Sphere latitude subdivision count.
pub const DEFAULT_SPHERE_LATITUDE: u32 = 4;
/// Maximum allowed Freeform Sphere longitude/latitude subdivision count.
pub const MAX_SPHERE_SUBDIVISIONS: u32 = 64;

/// Authored Freeform Sphere primitive parameters (stored in internal cm units).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FreeformSphereSpec {
    pub plane: WorkPlaneReference,
    pub center_cm: [f64; 2],
    pub radius_cm: f64,
    pub longitude: u32,
    pub latitude: u32,
    #[serde(default)]
    pub symmetry_x: bool,
    #[serde(default)]
    pub symmetry_y: bool,
    #[serde(default)]
    pub symmetry_z: bool,
}

impl Default for FreeformSphereSpec {
    fn default() -> Self {
        Self {
            plane: WorkPlaneReference::Origin(WorkPlaneOrigin::XY),
            center_cm: [0.0, 0.0],
            radius_cm: DEFAULT_SPHERE_RADIUS_CM,
            longitude: DEFAULT_SPHERE_LONGITUDE,
            latitude: DEFAULT_SPHERE_LATITUDE,
            symmetry_x: false,
            symmetry_y: false,
            symmetry_z: false,
        }
    }
}

impl FreeformSphereSpec {
    /// Validate radius, subdivision counts, and center coordinates; example: `spec.validate()?`.
    pub fn validate(&self) -> Result<(), String> {
        for (name, value) in [
            ("center_x", self.center_cm[0]),
            ("center_y", self.center_cm[1]),
        ] {
            if !value.is_finite() {
                return Err(format!(
                    "freeform sphere {name} {value}: expected finite cm"
                ));
            }
        }
        if !self.radius_cm.is_finite() || self.radius_cm <= crate::tolerances::COARSE_SOLVER_TOL {
            return Err(format!(
                "freeform sphere radius {}: expected finite positive cm > 1e-5",
                self.radius_cm
            ));
        }
        for (name, count) in [("longitude", self.longitude), ("latitude", self.latitude)] {
            if !(1..=MAX_SPHERE_SUBDIVISIONS).contains(&count) {
                return Err(format!(
                    "freeform sphere {name} {count}: expected 1..={MAX_SPHERE_SUBDIVISIONS}"
                ));
            }
        }
        Ok(())
    }
}

/// Resolved Freeform Sphere primitive with concrete placement frame for Martensite evaluation.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedFreeformSphere {
    pub plane: SketchPlane,
    pub center_cm: [f64; 2],
    pub radius_cm: f64,
    pub longitude: u32,
    pub latitude: u32,
    pub symmetry_x: bool,
    pub symmetry_y: bool,
    pub symmetry_z: bool,
}
