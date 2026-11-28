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
        if recipe.facets.is_empty() {
            return Err(
                "fit mesh face facets []: expected at least one selected mesh facet".into(),
            );
        }
        let mut seen = BTreeSet::new();
        for facet in &recipe.facets {
            let (facet_doc, _) = reference_identity(facet, 1, "fit mesh face facet")?;
            if facet_doc != document {
                return Err(format!(
                    "fit mesh face facet document {facet_doc:?}: expected body document {document:?}"
                ));
            }
            if !seen.insert(facet.as_slice()) {
                return Err(format!(
                    "fit mesh face facet {facet:?}: expected distinct selected facets"
                ));
            }
        }
        if recipe.brush_size == 0 {
            return Err(format!(
                "fit mesh face brush_size {}: expected a strictly positive integer brush size",
                recipe.brush_size
            ));
        }
        if !recipe.tolerance_cm.is_finite() || recipe.tolerance_cm <= 0.0 {
            return Err(format!(
                "fit mesh face tolerance_cm {}: expected a strictly positive finite tolerance",
                recipe.tolerance_cm
            ));
        }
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
mod tests {
    use super::*;
    use crate::feature::part::PartFeatureDefinition;
    use crate::feature::work_plane::{WorkPlaneDefinition, WorkPlaneRecipe};
    use crate::identity::{DocumentGuid, SemanticReferenceName};

    fn key(doc: DocumentGuid, kind: u32, idx: u64) -> Vec<u8> {
        SemanticReferenceName::new(doc, 1, kind, "derived-part", "face", &[idx])
            .unwrap()
            .encode()
            .unwrap()
    }

    #[test]
    fn fit_mesh_face_validates_and_roundtrips_v68_v78() {
        let doc: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
        let body = key(doc, 4, 1);
        let f1 = key(doc, 1, 1);
        let f2 = key(doc, 1, 2);
        let base = FitMeshFaceRecipe {
            version: 1,
            target_body: body.clone(),
            facets: vec![f1.clone()],
            face_type: FitMeshFaceType::Plane,
            brush_size: 6,
            tolerance_cm: 0.001,
        };
        let def = FitMeshFaceDefinition::from_recipe(base.clone()).unwrap();
        assert_eq!(def.face_type(), FitMeshFaceType::Plane);
        assert_eq!(def.brush_size(), 6);
        assert!((def.tolerance_cm() - 0.001).abs() < 1e-12);
        assert!(
            def.reads()
                .keys()
                .contains(&FeatureReadKey::Feature(FeatureId(1)))
        );

        // Reject zero brush size, zero/negative tolerance, empty facets, duplicates, and bad version.
        for bad in [
            FitMeshFaceRecipe {
                version: 2,
                ..base.clone()
            },
            FitMeshFaceRecipe {
                brush_size: 0,
                ..base.clone()
            },
            FitMeshFaceRecipe {
                tolerance_cm: 0.0,
                ..base.clone()
            },
            FitMeshFaceRecipe {
                tolerance_cm: -0.01,
                ..base.clone()
            },
            FitMeshFaceRecipe {
                facets: Vec::new(),
                ..base.clone()
            },
            FitMeshFaceRecipe {
                facets: vec![f1.clone(), f1],
                ..base.clone()
            },
        ] {
            assert!(FitMeshFaceDefinition::from_recipe(bad).is_err());
        }

        // Round-trip through WorkPlaneRecipe v68 / program v78.
        let freeform = FitMeshFaceDefinition::from_recipe(FitMeshFaceRecipe {
            facets: vec![f2],
            face_type: FitMeshFaceType::Freeform,
            brush_size: 25,
            tolerance_cm: 0.00484,
            ..base
        })
        .unwrap();
        let wrapped = PartFeatureDefinition::FitMeshFace(Box::new(freeform));
        assert_eq!(wrapped.kind(), "fit-mesh-face");
        let recipe: WorkPlaneRecipe = wrapped.recipe();
        assert_eq!(recipe.version, 68);
        let restored = WorkPlaneDefinition::from_recipe(recipe).unwrap();
        assert_eq!(restored, wrapped);
    }
}
