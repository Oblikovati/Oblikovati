// SPDX-License-Identifier: GPL-2.0-only
//! Authored Part Freeform feature recipe, validation, and resolution (#3918).
mod box_spec;
mod cylinder;
mod plane;
mod quadball;
mod sphere;

pub use box_spec::{
    DEFAULT_BOX_FACES, DEFAULT_BOX_HEIGHT_CM, DEFAULT_BOX_LENGTH_CM, DEFAULT_BOX_WIDTH_CM,
    FreeformBoxDirection, FreeformBoxSpec, MAX_BOX_FACES, ResolvedFreeformBox,
};
pub use cylinder::{
    DEFAULT_CYLINDER_DIAMETER_FACES, DEFAULT_CYLINDER_HEIGHT_CM, DEFAULT_CYLINDER_HEIGHT_FACES,
    DEFAULT_CYLINDER_RADIUS_CM, FreeformCylinderDirection, FreeformCylinderSpec,
    MAX_CYLINDER_FACES, MIN_CYLINDER_DIAMETER_FACES, ResolvedFreeformCylinder,
};
pub use plane::{
    DEFAULT_PLANE_FACES, DEFAULT_PLANE_LENGTH_CM, DEFAULT_PLANE_WIDTH_CM,
    FreeformPlaneSpec, ResolvedFreeformPlane,
};
pub use quadball::{
    DEFAULT_QUADBALL_FACES, DEFAULT_QUADBALL_RADIUS_CM, FreeformQuadballSpec, MAX_QUADBALL_FACES,
    MIN_QUADBALL_FACES, ResolvedFreeformQuadball,
};
pub use sphere::{
    DEFAULT_SPHERE_LATITUDE, DEFAULT_SPHERE_LONGITUDE, DEFAULT_SPHERE_RADIUS_CM,
    FreeformSphereSpec, MAX_SPHERE_SUBDIVISIONS, ResolvedFreeformSphere,
};

use super::{
    FeatureId, FeatureReadFootprint, FeatureReadKey,
    work_plane::{WorkPlaneDefinition, WorkPlaneError, WorkPlaneReference},
};
use crate::sketch::SketchPlane;

#[path = "../freeform_torus.rs"]
mod torus;
pub use torus::{
    DEFAULT_TORUS_RADIUS_CM, DEFAULT_TORUS_RADIUS_FACES, DEFAULT_TORUS_RING_CM,
    DEFAULT_TORUS_RING_FACES, FreeformTorusSpec, MAX_TORUS_FACES, MIN_TORUS_FACES,
    ResolvedFreeformTorus,
};

/// Extensible Freeform primitive union inside a Form feature.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub enum FreeformPrimitive {
    Box(FreeformBoxSpec),
    Sphere(FreeformSphereSpec),
    Cylinder(FreeformCylinderSpec),
    Torus(FreeformTorusSpec),
    Quadball(FreeformQuadballSpec),
    Plane(FreeformPlaneSpec),
}

impl FreeformPrimitive {
    /// Validate primitive parameters; example: `primitive.validate()?`.
    pub fn validate(&self) -> Result<(), String> {
        match self {
            Self::Box(spec) => spec.validate(),
            Self::Sphere(spec) => spec.validate(),
            Self::Cylinder(spec) => spec.validate(),
            Self::Torus(spec) => spec.validate(),
            Self::Quadball(spec) => spec.validate(),
            Self::Plane(spec) => spec.validate(),
        }
    }

    /// Placement plane reference read by this primitive.
    pub fn plane_reference(&self) -> &WorkPlaneReference {
        match self {
            Self::Box(spec) => &spec.plane,
            Self::Sphere(spec) => &spec.plane,
            Self::Cylinder(spec) => &spec.plane,
            Self::Torus(spec) => &spec.plane,
            Self::Quadball(spec) => &spec.plane,
            Self::Plane(spec) => &spec.plane,
        }
    }
}

/// Persisted Part Freeform feature recipe (Box: v87/v77; Sphere: v90/v80; Cylinder: v92/v82; Torus: v93/v83).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FreeformRecipe {
    pub version: u32,
    pub finished: bool,
    pub primitives: Vec<FreeformPrimitive>,
}

impl FreeformRecipe {
    pub fn has_sphere(&self) -> bool {
        self.primitives
            .iter()
            .any(|p| matches!(p, FreeformPrimitive::Sphere(_)))
    }
    pub fn has_cylinder(&self) -> bool {
        self.primitives
            .iter()
            .any(|p| matches!(p, FreeformPrimitive::Cylinder(_)))
    }
    pub fn has_torus(&self) -> bool {
        self.primitives
            .iter()
            .any(|p| matches!(p, FreeformPrimitive::Torus(_)))
    }
    pub fn has_quadball(&self) -> bool {
        self.primitives
            .iter()
            .any(|p| matches!(p, FreeformPrimitive::Quadball(_)))
    }
    pub fn has_plane(&self) -> bool {
        self.primitives
            .iter()
            .any(|p| matches!(p, FreeformPrimitive::Plane(_)))
    }
}

/// Validated authored Freeform feature definition (`Form1`, etc.).
#[derive(Clone, Debug, PartialEq)]
pub struct FreeformDefinition {
    recipe: FreeformRecipe,
}

/// Resolved Freeform primitive ready for B-rep solid or surface conversion.
#[derive(Clone, Debug, PartialEq)]
pub enum ResolvedFreeformPrimitive {
    Box(ResolvedFreeformBox),
    Sphere(ResolvedFreeformSphere),
    Cylinder(ResolvedFreeformCylinder),
    Torus(ResolvedFreeformTorus),
    Quadball(ResolvedFreeformQuadball),
    Plane(ResolvedFreeformPlane),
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

    pub fn from_sphere(spec: FreeformSphereSpec, finished: bool) -> Result<Self, String> {
        Self::from_recipe(FreeformRecipe {
            version: 1,
            finished,
            primitives: vec![FreeformPrimitive::Sphere(spec)],
        })
    }
    pub fn from_cylinder(spec: FreeformCylinderSpec, finished: bool) -> Result<Self, String> {
        Self::from_recipe(FreeformRecipe {
            version: 1,
            finished,
            primitives: vec![FreeformPrimitive::Cylinder(spec)],
        })
    }
    pub fn from_torus(spec: FreeformTorusSpec, finished: bool) -> Result<Self, String> {
        Self::from_recipe(FreeformRecipe {
            version: 1,
            finished,
            primitives: vec![FreeformPrimitive::Torus(spec)],
        })
    }
    pub fn from_quadball(spec: FreeformQuadballSpec, finished: bool) -> Result<Self, String> {
        Self::from_recipe(FreeformRecipe {
            version: 1,
            finished,
            primitives: vec![FreeformPrimitive::Quadball(spec)],
        })
    }
    pub fn from_plane(spec: FreeformPlaneSpec, finished: bool) -> Result<Self, String> {
        Self::from_recipe(FreeformRecipe {
            version: 1,
            finished,
            primitives: vec![FreeformPrimitive::Plane(spec)],
        })
    }

    /// Clone the serialized recipe for persistence.
    pub fn recipe(&self) -> FreeformRecipe {
        self.recipe.clone()
    }

    /// Whether Finish Freeform has converted this Form to B-rep solid/surface body(ies).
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
                FreeformPrimitive::Quadball(spec) => {
                    let plane = resolve_plane(&spec.plane)?;
                    primitives.push(ResolvedFreeformPrimitive::Quadball(
                        ResolvedFreeformQuadball {
                            plane,
                            center_cm: spec.center_cm,
                            radius_cm: spec.radius_cm,
                            faces: spec.faces,
                            symmetry_x: spec.symmetry_x,
                            symmetry_y: spec.symmetry_y,
                            symmetry_z: spec.symmetry_z,
                        },
                    ));
                }
                FreeformPrimitive::Plane(spec) => {
                    let plane = resolve_plane(&spec.plane)?;
                    primitives.push(ResolvedFreeformPrimitive::Plane(
                        ResolvedFreeformPlane {
                            plane,
                            center_cm: spec.center_cm,
                            length_cm: spec.length_cm,
                            width_cm: spec.width_cm,
                            length_faces: spec.length_faces,
                            width_faces: spec.width_faces,
                            symmetry_length: spec.symmetry_length,
                            symmetry_width: spec.symmetry_width,
                        },
                    ));
                }
                FreeformPrimitive::Torus(spec) => {
                    let plane = resolve_plane(&spec.plane)?;
                    primitives.push(ResolvedFreeformPrimitive::Torus(ResolvedFreeformTorus {
                        plane,
                        center_cm: spec.center_cm,
                        radius_cm: spec.radius_cm,
                        ring_cm: spec.ring_cm,
                        radius_faces: spec.radius_faces,
                        ring_faces: spec.ring_faces,
                        symmetry_x: spec.symmetry_x,
                        symmetry_y: spec.symmetry_y,
                        symmetry_z: spec.symmetry_z,
                    }));
                }
                FreeformPrimitive::Cylinder(spec) => {
                    let plane = resolve_plane(&spec.plane)?;
                    primitives.push(ResolvedFreeformPrimitive::Cylinder(
                        ResolvedFreeformCylinder {
                            plane,
                            center_cm: spec.center_cm,
                            radius_cm: spec.radius_cm,
                            height_cm: spec.height_cm,
                            diameter_faces: spec.diameter_faces,
                            height_faces: spec.height_faces,
                            direction: spec.direction,
                            capped: spec.capped,
                            symmetry_x: spec.symmetry_x,
                            symmetry_y: spec.symmetry_y,
                            symmetry_z: spec.symmetry_z,
                        },
                    ));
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
        let wrapped = PartFeatureDefinition::Freeform(Box::new(def));
        let recipe = wrapped.recipe();
        assert_eq!(recipe.version, 77);
        assert_eq!(PartFeatureDefinition::from_recipe(recipe).unwrap(), wrapped);
        let mut bad = spec;
        bad.length_cm = 0.0;
        assert!(FreeformDefinition::from_box(bad, false).is_err());
    }

    #[test]
    fn freeform_sphere_and_cylinder_roundtrip() {
        let sphere = FreeformDefinition::from_sphere(FreeformSphereSpec::default(), true).unwrap();
        let recipe = PartFeatureDefinition::Freeform(Box::new(sphere.clone())).recipe();
        assert_eq!(recipe.version, 80);
        assert_eq!(
            PartFeatureDefinition::from_recipe(recipe).unwrap(),
            PartFeatureDefinition::Freeform(Box::new(sphere))
        );
        let cyl = FreeformDefinition::from_cylinder(
            FreeformCylinderSpec {
                capped: false,
                diameter_faces: 5,
                symmetry_x: true,
                ..FreeformCylinderSpec::default()
            },
            true,
        )
        .unwrap();
        let recipe = PartFeatureDefinition::Freeform(Box::new(cyl.clone())).recipe();
        assert_eq!(recipe.version, 82);
        assert_eq!(
            PartFeatureDefinition::from_recipe(recipe).unwrap(),
            PartFeatureDefinition::Freeform(Box::new(cyl))
        );
    }

    #[test]
    fn freeform_torus_validates_and_roundtrips_v83_v93() {
        let spec = FreeformTorusSpec::default();
        let def = FreeformDefinition::from_torus(spec.clone(), true).unwrap();
        assert!(def.is_finished());
        assert_eq!(def.primitives().len(), 1);

        let wrapped = PartFeatureDefinition::Freeform(Box::new(def));
        let recipe = wrapped.recipe();
        assert_eq!(recipe.version, 83);
        let restored = PartFeatureDefinition::from_recipe(recipe).unwrap();
        assert_eq!(restored, wrapped);

        let mut self_intersecting = spec.clone();
        self_intersecting.ring_cm = self_intersecting.radius_cm;
        assert!(FreeformDefinition::from_torus(self_intersecting, false).is_err());

        let mut bad_faces = spec;
        bad_faces.ring_faces = 2;
        assert!(FreeformDefinition::from_torus(bad_faces, false).is_err());
    }
}
