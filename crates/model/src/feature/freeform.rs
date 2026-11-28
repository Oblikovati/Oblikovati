// SPDX-License-Identifier: GPL-2.0-only
//! Authored Part Freeform feature recipe, validation, and resolution (#3918).
use super::{
    FeatureId, FeatureReadFootprint, FeatureReadKey,
    work_plane::{WorkPlaneDefinition, WorkPlaneError, WorkPlaneOrigin, WorkPlaneReference},
};
use crate::sketch::SketchPlane;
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
/// Default Freeform Sphere radius in internal model units (50 mm = 5.0 cm).
pub const DEFAULT_SPHERE_RADIUS_CM: f64 = 5.0;
/// Default Freeform Sphere longitude subdivision count.
pub const DEFAULT_SPHERE_LONGITUDE: u32 = 4;
/// Default Freeform Sphere latitude subdivision count.
pub const DEFAULT_SPHERE_LATITUDE: u32 = 4;
/// Maximum allowed Freeform Sphere longitude/latitude subdivision count.
pub const MAX_SPHERE_SUBDIVISIONS: u32 = 64;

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
            if !value.is_finite() || value <= 1.0e-5 {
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
        if !self.radius_cm.is_finite() || self.radius_cm <= 1.0e-5 {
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

/// Extensible Freeform primitive union inside a Form feature.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub enum FreeformPrimitive {
    Box(FreeformBoxSpec),
    Sphere(FreeformSphereSpec),
}

impl FreeformPrimitive {
    /// Validate primitive parameters; example: `primitive.validate()?`.
    pub fn validate(&self) -> Result<(), String> {
        match self {
            Self::Box(spec) => spec.validate(),
            Self::Sphere(spec) => spec.validate(),
        }
    }

    /// Placement plane reference read by this primitive.
    pub fn plane_reference(&self) -> &WorkPlaneReference {
        match self {
            Self::Box(spec) => &spec.plane,
            Self::Sphere(spec) => &spec.plane,
        }
    }
}

/// Persisted Part Freeform feature recipe (Box: Program v87/Source v77; Sphere: Program v90/Source v80).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FreeformRecipe {
    pub version: u32,
    pub finished: bool,
    pub primitives: Vec<FreeformPrimitive>,
}

impl FreeformRecipe {
    /// True when the recipe contains at least one Sphere primitive (requires Program v90 / Source v80).
    pub fn has_sphere(&self) -> bool {
        self.primitives
            .iter()
            .any(|primitive| matches!(primitive, FreeformPrimitive::Sphere(_)))
    }
}

/// Validated authored Freeform feature definition (`Form1`, etc.).
#[derive(Clone, Debug, PartialEq)]
pub struct FreeformDefinition {
    recipe: FreeformRecipe,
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

/// Resolved Freeform primitive ready for B-rep solid conversion.
#[derive(Clone, Debug, PartialEq)]
pub enum ResolvedFreeformPrimitive {
    Box(ResolvedFreeformBox),
    Sphere(ResolvedFreeformSphere),
}

/// Resolved Freeform feature ready for Martensite B-rep evaluation.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedFreeform {
    pub primitives: Vec<ResolvedFreeformPrimitive>,
}

impl FreeformDefinition {
    /// Validate and construct a Freeform definition from its serialized recipe.
    /// Example: `FreeformDefinition::from_recipe(recipe)?`.
    pub fn from_recipe(recipe: FreeformRecipe) -> Result<Self, String> {
        if recipe.version != 1 {
            return Err(format!(
                "freeform recipe version {}: expected 1",
                recipe.version
            ));
        }
        if recipe.primitives.is_empty() {
            return Err("freeform primitives []: expected at least one primitive".into());
        }
        for primitive in &recipe.primitives {
            primitive.validate()?;
        }
        Ok(Self { recipe })
    }

    /// Construct a single-box Freeform definition; example: `FreeformDefinition::from_box(spec, false)?`.
    pub fn from_box(spec: FreeformBoxSpec, finished: bool) -> Result<Self, String> {
        Self::from_recipe(FreeformRecipe {
            version: 1,
            finished,
            primitives: vec![FreeformPrimitive::Box(spec)],
        })
    }

    /// Construct a single-sphere Freeform definition; example: `FreeformDefinition::from_sphere(spec, false)?`.
    pub fn from_sphere(spec: FreeformSphereSpec, finished: bool) -> Result<Self, String> {
        Self::from_recipe(FreeformRecipe {
            version: 1,
            finished,
            primitives: vec![FreeformPrimitive::Sphere(spec)],
        })
    }

    /// Clone the serialized recipe for persistence.
    pub fn recipe(&self) -> FreeformRecipe {
        self.recipe.clone()
    }

    /// Whether Finish Freeform has converted this Form to B-rep solid body(ies).
    pub fn is_finished(&self) -> bool {
        self.recipe.finished
    }

    /// Return a copy with updated finished status.
    pub fn with_finished(&self, finished: bool) -> Self {
        let mut recipe = self.recipe.clone();
        recipe.finished = finished;
        Self { recipe }
    }

    /// Return a copy with an additional validated primitive appended.
    pub fn with_appended_primitive(&self, primitive: FreeformPrimitive) -> Result<Self, String> {
        primitive.validate()?;
        let mut recipe = self.recipe.clone();
        recipe.primitives.push(primitive);
        Ok(Self { recipe })
    }

    /// Authored primitives inside this Form.
    pub fn primitives(&self) -> &[FreeformPrimitive] {
        &self.recipe.primitives
    }

    /// Dependency footprint read by this Freeform feature.
    pub fn reads(&self) -> FeatureReadFootprint {
        let mut footprint = FeatureReadFootprint::default();
        for primitive in &self.recipe.primitives {
            match primitive.plane_reference() {
                WorkPlaneReference::Origin(_) => {}
                WorkPlaneReference::Feature(id) => {
                    footprint.keys.insert(FeatureReadKey::Feature(*id));
                }
                WorkPlaneReference::Face(face) | WorkPlaneReference::GoPrismFace(face) => {
                    footprint
                        .keys
                        .insert(FeatureReadKey::Feature(face.source()));
                }
            }
        }
        footprint
    }

    /// Resolve all placement planes into concrete frames for kernel evaluation.
    pub fn resolve<F>(&self, mut resolve_plane: F) -> Result<ResolvedFreeform, String>
    where
        F: FnMut(&WorkPlaneReference) -> Result<SketchPlane, String>,
    {
        let mut primitives = Vec::with_capacity(self.recipe.primitives.len());
        for primitive in &self.recipe.primitives {
            match primitive {
                FreeformPrimitive::Box(spec) => {
                    let plane = resolve_plane(&spec.plane)?;
                    primitives.push(ResolvedFreeformPrimitive::Box(ResolvedFreeformBox {
                        plane,
                        center_cm: spec.center_cm,
                        length_cm: spec.length_cm,
                        width_cm: spec.width_cm,
                        height_cm: spec.height_cm,
                        length_faces: spec.length_faces,
                        width_faces: spec.width_faces,
                        height_faces: spec.height_faces,
                        direction: spec.direction,
                        symmetry_length: spec.symmetry_length,
                        symmetry_width: spec.symmetry_width,
                        symmetry_height: spec.symmetry_height,
                    }));
                }
                FreeformPrimitive::Sphere(spec) => {
                    let plane = resolve_plane(&spec.plane)?;
                    primitives.push(ResolvedFreeformPrimitive::Sphere(ResolvedFreeformSphere {
                        plane,
                        center_cm: spec.center_cm,
                        radius_cm: spec.radius_cm,
                        longitude: spec.longitude,
                        latitude: spec.latitude,
                        symmetry_x: spec.symmetry_x,
                        symmetry_y: spec.symmetry_y,
                        symmetry_z: spec.symmetry_z,
                    }));
                }
            }
        }
        Ok(ResolvedFreeform { primitives })
    }

    /// Feature IDs of work planes or faces referenced by this Form.
    pub fn referenced_features(&self) -> Vec<FeatureId> {
        let mut ids = Vec::new();
        for primitive in &self.recipe.primitives {
            match primitive.plane_reference() {
                WorkPlaneReference::Origin(_) => {}
                WorkPlaneReference::Feature(id) => ids.push(*id),
                WorkPlaneReference::Face(face) | WorkPlaneReference::GoPrismFace(face) => {
                    ids.push(face.source());
                }
            }
        }
        ids
    }
}

pub(crate) fn restore_definition(
    recipe: FreeformRecipe,
) -> Result<WorkPlaneDefinition, WorkPlaneError> {
    FreeformDefinition::from_recipe(recipe)
        .map(|definition| WorkPlaneDefinition::Freeform(Box::new(definition)))
        .map_err(WorkPlaneError::BodyReference)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::feature::part::PartFeatureDefinition;

    #[test]
    fn freeform_box_validates_and_roundtrips_v77_v87() {
        let spec = FreeformBoxSpec::default();
        let def = FreeformDefinition::from_box(spec.clone(), true).unwrap();
        assert!(def.is_finished());
        assert_eq!(def.primitives().len(), 1);

        let wrapped = PartFeatureDefinition::Freeform(Box::new(def.clone()));
        let recipe = wrapped.recipe();
        assert_eq!(recipe.version, 77);
        let restored = PartFeatureDefinition::from_recipe(recipe).unwrap();
        assert_eq!(restored, wrapped);

        let mut bad_length = spec.clone();
        bad_length.length_cm = 0.0;
        assert!(FreeformDefinition::from_box(bad_length, false).is_err());

        let mut bad_faces = spec;
        bad_faces.length_faces = 0;
        assert!(FreeformDefinition::from_box(bad_faces, false).is_err());
    }

    #[test]
    fn freeform_sphere_validates_and_roundtrips_v80_v90() {
        let spec = FreeformSphereSpec::default();
        let def = FreeformDefinition::from_sphere(spec.clone(), true).unwrap();
        let wrapped = PartFeatureDefinition::Freeform(Box::new(def));
        let recipe = wrapped.recipe();
        assert_eq!(recipe.version, 80);
        let restored = PartFeatureDefinition::from_recipe(recipe).unwrap();
        assert_eq!(restored, wrapped);

        let mut bad_radius = spec.clone();
        bad_radius.radius_cm = 0.0;
        assert!(FreeformDefinition::from_sphere(bad_radius, false).is_err());

        let mut bad_lon = spec;
        bad_lon.longitude = 0;
        assert!(FreeformDefinition::from_sphere(bad_lon, false).is_err());
    }
}
