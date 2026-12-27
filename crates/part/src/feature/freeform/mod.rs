// SPDX-License-Identifier: GPL-2.0-only
//! Authored Part Freeform feature recipe, validation, and resolution (#3918).
mod box_spec;
mod cylinder;
mod plane;
mod quadball;
mod sphere;
mod thicken;

pub use box_spec::{
    DEFAULT_BOX_FACES, DEFAULT_BOX_HEIGHT_CM, DEFAULT_BOX_LENGTH_CM, DEFAULT_BOX_WIDTH_CM,
    FreeformBoxDirection, FreeformBoxSpec, MAX_BOX_FACES, ResolvedFreeformBox,
};
pub use cylinder::{FreeformCylinderDirection, FreeformCylinderSpec, ResolvedFreeformCylinder};
pub use plane::{
    DEFAULT_PLANE_FACES, DEFAULT_PLANE_LENGTH_CM, DEFAULT_PLANE_WIDTH_CM, FreeformPlaneSpec,
    ResolvedFreeformPlane,
};
pub use quadball::{
    DEFAULT_QUADBALL_FACES, DEFAULT_QUADBALL_RADIUS_CM, FreeformQuadballSpec,
    ResolvedFreeformQuadball,
};
pub use sphere::{FreeformSphereSpec, ResolvedFreeformSphere};
#[cfg(test)]
pub use thicken::{DEFAULT_THICKEN_THICKNESS_CM, FreeformThickenType};
pub use thicken::{FreeformThickenDirection, FreeformThickenOp, ResolvedFreeformThicken};

use super::{
    FeatureId, FeatureReadFootprint, FeatureReadKey,
    work_axis::WorkAxisReference,
    work_plane::{WorkPlaneDefinition, WorkPlaneError, WorkPlaneReference},
};
use crate::sketch::SketchPlane;

mod torus;
pub use torus::{FreeformTorusSpec, ResolvedFreeformTorus};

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

/// Persisted Part Freeform feature recipe (Box: v87/v77; Sphere: v90/v80; Cylinder: v92/v82; Torus: v93/v83; Quadball: v94/v84; Plane: v95/v85; Thicken: v96/v86).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FreeformRecipe {
    pub version: u32,
    pub finished: bool,
    pub primitives: Vec<FreeformPrimitive>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub thickens: Vec<FreeformThickenOp>,
}

impl FreeformRecipe {
    /// Return whether the recipe contains at least one sphere primitive.
    pub fn has_sphere(&self) -> bool {
        self.primitives
            .iter()
            .any(|p| matches!(p, FreeformPrimitive::Sphere(_)))
    }
    /// Return whether the recipe contains at least one cylinder primitive.
    pub fn has_cylinder(&self) -> bool {
        self.primitives
            .iter()
            .any(|p| matches!(p, FreeformPrimitive::Cylinder(_)))
    }
    /// Return whether the recipe contains at least one torus primitive.
    pub fn has_torus(&self) -> bool {
        self.primitives
            .iter()
            .any(|p| matches!(p, FreeformPrimitive::Torus(_)))
    }
    /// Return whether the recipe contains at least one quadball primitive.
    pub fn has_quadball(&self) -> bool {
        self.primitives
            .iter()
            .any(|p| matches!(p, FreeformPrimitive::Quadball(_)))
    }
    /// Return whether the recipe contains at least one plane primitive.
    pub fn has_plane(&self) -> bool {
        self.primitives
            .iter()
            .any(|p| matches!(p, FreeformPrimitive::Plane(_)))
    }
    /// Return whether the recipe contains at least one thicken operation.
    pub fn has_thicken(&self) -> bool {
        !self.thickens.is_empty()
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
    pub thickens: Vec<ResolvedFreeformThicken>,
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
        for op in &recipe.thickens {
            op.validate(recipe.primitives.len())?;
        }
        Ok(Self { recipe })
    }

    /// Construct a single-box Freeform definition; example: `FreeformDefinition::from_box(spec, false)?`.
    pub fn from_box(spec: FreeformBoxSpec, finished: bool) -> Result<Self, String> {
        Self::from_recipe(FreeformRecipe {
            version: 1,
            finished,
            primitives: vec![FreeformPrimitive::Box(spec)],
            thickens: Vec::new(),
        })
    }

    /// Construct a single-sphere Freeform definition.
    pub fn from_sphere(spec: FreeformSphereSpec, finished: bool) -> Result<Self, String> {
        Self::from_recipe(FreeformRecipe {
            version: 1,
            finished,
            primitives: vec![FreeformPrimitive::Sphere(spec)],
            thickens: Vec::new(),
        })
    }
    /// Construct a single-cylinder Freeform definition.
    pub fn from_cylinder(spec: FreeformCylinderSpec, finished: bool) -> Result<Self, String> {
        Self::from_recipe(FreeformRecipe {
            version: 1,
            finished,
            primitives: vec![FreeformPrimitive::Cylinder(spec)],
            thickens: Vec::new(),
        })
    }
    /// Construct a single-torus Freeform definition.
    pub fn from_torus(spec: FreeformTorusSpec, finished: bool) -> Result<Self, String> {
        Self::from_recipe(FreeformRecipe {
            version: 1,
            finished,
            primitives: vec![FreeformPrimitive::Torus(spec)],
            thickens: Vec::new(),
        })
    }
    /// Construct a single-quadball Freeform definition.
    pub fn from_quadball(spec: FreeformQuadballSpec, finished: bool) -> Result<Self, String> {
        Self::from_recipe(FreeformRecipe {
            version: 1,
            finished,
            primitives: vec![FreeformPrimitive::Quadball(spec)],
            thickens: Vec::new(),
        })
    }
    /// Construct a single-plane Freeform definition.
    pub fn from_plane(spec: FreeformPlaneSpec, finished: bool) -> Result<Self, String> {
        Self::from_recipe(FreeformRecipe {
            version: 1,
            finished,
            primitives: vec![FreeformPrimitive::Plane(spec)],
            thickens: Vec::new(),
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

    /// Return a copy with an additional validated Freeform Thicken operation appended.
    pub fn with_appended_thicken(&self, op: FreeformThickenOp) -> Result<Self, String> {
        op.validate(self.recipe.primitives.len())?;
        let mut recipe = self.recipe.clone();
        recipe.thickens.push(op);
        Ok(Self { recipe })
    }

    /// Authored primitives inside this Form.
    pub fn primitives(&self) -> &[FreeformPrimitive] {
        &self.recipe.primitives
    }

    /// Authored thicken operations inside this Form.
    pub fn thickens(&self) -> &[FreeformThickenOp] {
        &self.recipe.thickens
    }

    /// Dependency footprint read by this Freeform feature.
    pub fn reads(&self) -> FeatureReadFootprint {
        let mut footprint = FeatureReadFootprint::default();
        for primitive in &self.recipe.primitives {
            if let Some(id) = plane_feature_id(primitive.plane_reference()) {
                footprint.keys.insert(FeatureReadKey::Feature(id));
            }
        }
        for op in &self.recipe.thickens {
            if let FreeformThickenDirection::Axis(WorkAxisReference::Feature(id)) = op.direction {
                footprint.keys.insert(FeatureReadKey::Feature(id));
            }
        }
        footprint
    }

    /// Resolve all placement planes and thicken axes into concrete frames for kernel evaluation.
    pub fn resolve<F, G>(
        &self,
        mut resolve_plane: F,
        mut resolve_axis: G,
    ) -> Result<ResolvedFreeform, String>
    where
        F: FnMut(&WorkPlaneReference) -> Result<SketchPlane, String>,
        G: FnMut(WorkAxisReference) -> Result<[f64; 3], String>,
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
                    primitives.push(ResolvedFreeformPrimitive::Plane(ResolvedFreeformPlane {
                        plane,
                        center_cm: spec.center_cm,
                        length_cm: spec.length_cm,
                        width_cm: spec.width_cm,
                        length_faces: spec.length_faces,
                        width_faces: spec.width_faces,
                        symmetry_length: spec.symmetry_length,
                        symmetry_width: spec.symmetry_width,
                    }));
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
        let mut thickens = Vec::with_capacity(self.recipe.thickens.len());
        for op in &self.recipe.thickens {
            let axis_direction = match op.direction {
                FreeformThickenDirection::Normal => None,
                FreeformThickenDirection::Axis(axis_ref) => Some(resolve_axis(axis_ref)?),
            };
            thickens.push(ResolvedFreeformThicken {
                body_index: op.body_index,
                thicken_type: op.thicken_type,
                thickness_cm: op.thickness_cm,
                axis_direction,
                reverse: op.reverse,
            });
        }
        Ok(ResolvedFreeform {
            primitives,
            thickens,
        })
    }

    /// Feature IDs of work planes, axes, or faces referenced by this Form.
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
        for op in &self.recipe.thickens {
            if let FreeformThickenDirection::Axis(WorkAxisReference::Feature(id)) = op.direction {
                ids.push(id);
            }
        }
        ids
    }
}

fn plane_feature_id(plane: &WorkPlaneReference) -> Option<FeatureId> {
    match plane {
        WorkPlaneReference::Origin(_) => None,
        WorkPlaneReference::Feature(id) => Some(*id),
        WorkPlaneReference::Face(face) | WorkPlaneReference::GoPrismFace(face) => {
            Some(face.source())
        }
    }
}

pub(super) fn validate_center(kind: &str, center_cm: [f64; 2]) -> Result<(), String> {
    for (name, value) in [("center_x", center_cm[0]), ("center_y", center_cm[1])] {
        if !value.is_finite() {
            return Err(format!(
                "freeform {kind} {name} {value}: expected finite cm"
            ));
        }
    }
    Ok(())
}

pub(super) fn validate_positive_dims(kind: &str, dims: &[(&str, f64)]) -> Result<(), String> {
    for &(name, value) in dims {
        if !value.is_finite() || value <= crate::tolerances::COARSE_SOLVER_TOL {
            return Err(format!(
                "freeform {kind} {name} {value}: expected finite positive cm > 1e-5"
            ));
        }
    }
    Ok(())
}

pub(super) fn validate_face_counts(
    kind: &str,
    counts: &[(&str, u32)],
    range: std::ops::RangeInclusive<u32>,
) -> Result<(), String> {
    let (lo, hi) = (*range.start(), *range.end());
    for &(name, faces) in counts {
        if !range.contains(&faces) {
            return Err(format!(
                "freeform {kind} {name} {faces}: expected {lo}..={hi}"
            ));
        }
    }
    Ok(())
}

pub(crate) fn restore_definition(
    recipe: FreeformRecipe,
) -> Result<WorkPlaneDefinition, WorkPlaneError> {
    FreeformDefinition::from_recipe(recipe)
        .map(|definition| WorkPlaneDefinition::Freeform(Box::new(definition)))
        .map_err(WorkPlaneError::BodyReference)
}

#[cfg(test)]
mod tests;
