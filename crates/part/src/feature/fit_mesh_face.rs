// SPDX-License-Identifier: GPL-2.0-only
//! Authored Part Surface Fit Mesh Face feature recipe, validation, and resolution (#3918).
use super::{
    FeatureId, FeatureReadFootprint, FeatureReadKey,
    fillet::reference_identity,
    work_plane::{WorkPlaneDefinition, WorkPlaneError},
};
use std::{collections::BTreeSet, fmt};

/// Target analytic or freeform surface type for Fit Mesh Face.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum FitMeshFaceType {
    /// Automatically classify the selected mesh facets (defaults to planar when coplanar).
    #[default]
    Automatic,
    /// Planar rectangular surface fitted to selected mesh facets.
    Plane,
    /// Cylindrical analytic surface fitted to selected mesh facets.
    Cylinder,
    /// Conical analytic surface fitted to selected mesh facets.
    Cone,
    /// Spherical analytic surface fitted to selected mesh facets.
    Sphere,
    /// Toroidal (ring-shaped) analytic surface fitted to selected mesh facets.
    Torus,
    /// Freeform surface patch (rightmost Face Type choice) fitted to selected mesh facets.
    Freeform,
}

impl FitMeshFaceType {
    /// Ordered Face Type icon buttons displayed left-to-right in Fit Mesh Face.
    pub const ALL: [Self; 7] = [
        Self::Automatic,
        Self::Plane,
        Self::Cylinder,
        Self::Cone,
        Self::Sphere,
        Self::Torus,
        Self::Freeform,
    ];

    /// Display caption in tooltips and diagnostics.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Automatic => "Automatic",
            Self::Plane => "Plane",
            Self::Cylinder => "Cylinder",
            Self::Cone => "Cone",
            Self::Sphere => "Sphere",
            Self::Torus => "Torus",
            Self::Freeform => "Freeform",
        }
    }

    /// Compact button caption inside the Fit Mesh Face Properties panel.
    pub const fn short_label(self) -> &'static str {
        match self {
            Self::Automatic => "Auto",
            Self::Plane => "Plane",
            Self::Cylinder => "Cyl",
            Self::Cone => "Cone",
            Self::Sphere => "Sphere",
            Self::Torus => "Torus",
            Self::Freeform => "Free",
        }
    }

    /// 0-based icon slot matching the left-to-right Face Type strip.
    pub const fn index(self) -> usize {
        match self {
            Self::Automatic => 0,
            Self::Plane => 1,
            Self::Cylinder => 2,
            Self::Cone => 3,
            Self::Sphere => 4,
            Self::Torus => 5,
            Self::Freeform => 6,
        }
    }

    /// Map a 0-based icon slot to its face type; example: `FitMeshFaceType::from_index(1)`.
    pub const fn from_index(index: usize) -> Option<Self> {
        match index {
            0 => Some(Self::Automatic),
            1 => Some(Self::Plane),
            2 => Some(Self::Cylinder),
            3 => Some(Self::Cone),
            4 => Some(Self::Sphere),
            5 => Some(Self::Torus),
            6 => Some(Self::Freeform),
            _ => None,
        }
    }
}

impl fmt::Display for FitMeshFaceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

/// Persisted Part Surface Fit Mesh Face recipe (Part program version 78, source version 68).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FitMeshFaceRecipe {
    pub version: u32,
    pub target_body: Vec<u8>,
    pub facets: Vec<Vec<u8>>,
    #[serde(default)]
    pub face_type: FitMeshFaceType,
    pub brush_size: u32,
    /// Fit deviation tolerance in internal model units (cm).
    pub tolerance_cm: f64,
}

/// Validated authored Fit Mesh Face definition.
#[derive(Clone, Debug, PartialEq)]
pub struct FitMeshFaceDefinition {
    recipe: FitMeshFaceRecipe,
    body_source: FeatureId,
}

/// Resolved Fit Mesh Face inputs ready for Martensite B-rep surface fitting.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedFitMeshFace {
    pub facets: Vec<Vec<u8>>,
    pub face_type: FitMeshFaceType,
    pub brush_size: u32,
    pub tolerance_cm: f64,
}

fn validate_one_fit_facet<'a>(
    facet: &'a [u8],
    document: oblikovati_foundation::DocumentGuid,
    seen: &mut BTreeSet<&'a [u8]>,
) -> Result<(), String> {
    let (facet_doc, _) = reference_identity(facet, 1, "fit mesh face facet")?;
    if facet_doc != document {
        return Err(format!(
            "fit mesh face facet document {facet_doc:?}: expected body document {document:?}"
        ));
    }
    if !seen.insert(facet) {
        return Err(format!(
            "fit mesh face facet {facet:?}: expected distinct selected facets"
        ));
    }
    Ok(())
}

fn validate_fit_facets(
    facets: &[Vec<u8>],
    document: oblikovati_foundation::DocumentGuid,
) -> Result<(), String> {
    if facets.is_empty() {
        return Err("fit mesh face facets []: expected at least one selected mesh facet".into());
    }
    let mut seen = BTreeSet::new();
    facets
        .iter()
        .try_for_each(|f| validate_one_fit_facet(f, document, &mut seen))
}

fn validate_fit_params(brush_size: u32, tolerance_cm: f64) -> Result<(), String> {
    if brush_size == 0 {
        return Err(format!(
            "fit mesh face brush_size {brush_size}: expected a strictly positive integer brush size"
        ));
    }
    if !tolerance_cm.is_finite() || tolerance_cm <= 0.0 {
        return Err(format!(
            "fit mesh face tolerance_cm {tolerance_cm}: expected a strictly positive finite tolerance"
        ));
    }
    Ok(())
}

impl FitMeshFaceDefinition {
    /// Validate and construct a Fit Mesh Face definition from its serialized recipe.
    /// Example: `FitMeshFaceDefinition::from_recipe(recipe)?`.
    pub fn from_recipe(recipe: FitMeshFaceRecipe) -> Result<Self, String> {
        if recipe.version != 1 {
            return Err(format!(
                "fit mesh face recipe version {}: expected 1",
                recipe.version
            ));
        }
        let (document, body_source) =
            reference_identity(&recipe.target_body, 4, "fit mesh face body")?;
        validate_fit_facets(&recipe.facets, document)?;
        validate_fit_params(recipe.brush_size, recipe.tolerance_cm)?;
        Ok(Self {
            recipe,
            body_source,
        })
    }

    /// Copy the serializable recipe; example: `definition.recipe()`.
    pub fn recipe(&self) -> FitMeshFaceRecipe {
        self.recipe.clone()
    }

    /// Borrow the authored target mesh body key; example: `definition.target_body()`.
    pub fn target_body(&self) -> &[u8] {
        &self.recipe.target_body
    }

    /// Producer feature of the target mesh body; example: `definition.body_source()`.
    pub fn body_source(&self) -> FeatureId {
        self.body_source
    }

    /// Selected mesh facets in authored order; example: `definition.facets()`.
    pub fn facets(&self) -> &[Vec<u8>] {
        &self.recipe.facets
    }

    /// Authored target surface type; example: `definition.face_type()`.
    pub fn face_type(&self) -> FitMeshFaceType {
        self.recipe.face_type
    }

    /// Authored brush size (>= 1); example: `definition.brush_size()`.
    pub fn brush_size(&self) -> u32 {
        self.recipe.brush_size
    }

    /// Authored tolerance in cm (> 0); example: `definition.tolerance_cm()`.
    pub fn tolerance_cm(&self) -> f64 {
        self.recipe.tolerance_cm
    }

    /// Attribute all read dependencies; example: `definition.reads()`.
    pub fn reads(&self) -> FeatureReadFootprint {
        FeatureReadFootprint::new([FeatureReadKey::Feature(self.body_source)], false)
    }

    /// Build resolved inputs for Martensite evaluation; example: `definition.resolve()`.
    pub fn resolve(&self) -> ResolvedFitMeshFace {
        ResolvedFitMeshFace {
            facets: self.recipe.facets.clone(),
            face_type: self.recipe.face_type,
            brush_size: self.recipe.brush_size,
            tolerance_cm: self.recipe.tolerance_cm,
        }
    }
}

/// Restore a serialized Fit Mesh Face recipe into the shared Part feature enum.
pub(crate) fn restore_definition(
    recipe: FitMeshFaceRecipe,
) -> Result<WorkPlaneDefinition, WorkPlaneError> {
    FitMeshFaceDefinition::from_recipe(recipe)
        .map(|definition| WorkPlaneDefinition::FitMeshFace(Box::new(definition)))
        .map_err(WorkPlaneError::BodyReference)
}

#[cfg(test)]
#[path = "fit_mesh_face_tests.rs"]
mod tests;
