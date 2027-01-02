// SPDX-License-Identifier: GPL-2.0-only
//! Authored Part Modify Delete Face feature recipe, validation, and resolution (#3918).
use super::{FeatureId, FeatureReadFootprint, FeatureReadKey, fillet::reference_identity};
use std::collections::BTreeSet;

/// Persisted Part Modify Delete Face recipe (Part program version 63, source version 53).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeleteFaceRecipe {
    pub version: u32,
    pub body: Vec<u8>,
    pub faces: Vec<Vec<u8>>,
    #[serde(default)]
    pub heal_remaining_faces: bool,
    #[serde(default)]
    pub select_lump_or_void: bool,
}

/// Validated authored Delete Face definition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeleteFaceDefinition {
    recipe: DeleteFaceRecipe,
    body_source: FeatureId,
    face_sources: Vec<FeatureId>,
}

/// Resolved Delete Face inputs ready for Martensite evaluation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedDeleteFace {
    pub faces: Vec<Vec<u8>>,
    pub heal_remaining_faces: bool,
    pub select_lump_or_void: bool,
}

fn validate_delete_faces(
    faces: &[Vec<u8>],
    document: oblikovati_foundation::DocumentGuid,
) -> Result<Vec<FeatureId>, String> {
    let mut unique = BTreeSet::new();
    let mut sources = Vec::with_capacity(faces.len());
    for face in faces {
        if !unique.insert(face) {
            return Err("delete face faces: expected unique face references".into());
        }
        let (face_doc, source) = reference_identity(face, 1, "delete face")?;
        if face_doc != document {
            return Err(format!(
                "delete face document {face_doc:?}: expected body document {document:?}"
            ));
        }
        sources.push(source);
    }
    Ok(sources)
}

impl DeleteFaceDefinition {
    /// Validate and construct a Delete Face definition from its serialized recipe.
    /// Example: `DeleteFaceDefinition::from_recipe(recipe)?`.
    pub fn from_recipe(recipe: DeleteFaceRecipe) -> Result<Self, String> {
        if recipe.version != 1 {
            return Err(format!(
                "delete face recipe version {}: expected 1",
                recipe.version
            ));
        }
        let (document, body_source) = reference_identity(&recipe.body, 4, "delete face body")?;
        if recipe.faces.is_empty() {
            return Err("delete face faces: expected at least one face to delete".into());
        }
        let face_sources = validate_delete_faces(&recipe.faces, document)?;
        Ok(Self {
            recipe,
            body_source,
            face_sources,
        })
    }

    /// Return a copy of the serialized Delete Face recipe; example: `definition.recipe()`.
    pub fn recipe(&self) -> DeleteFaceRecipe {
        self.recipe.clone()
    }

    /// Return the encoded target body reference key; example: `definition.body()`.
    pub fn body(&self) -> &[u8] {
        &self.recipe.body
    }

    /// Return the encoded face reference keys selected for removal; example: `definition.faces()`.
    pub fn faces(&self) -> &[Vec<u8>] {
        &self.recipe.faces
    }

    /// Whether healing of remaining adjacent faces is requested; example: `definition.heal_remaining_faces()`.
    pub fn heal_remaining_faces(&self) -> bool {
        self.recipe.heal_remaining_faces
    }

    /// Whether lump/void selection mode is enabled; example: `definition.select_lump_or_void()`.
    pub fn select_lump_or_void(&self) -> bool {
        self.recipe.select_lump_or_void
    }

    /// Return the producer feature id for the target body; example: `definition.body_source()`.
    pub fn body_source(&self) -> FeatureId {
        self.body_source
    }

    /// Report every upstream feature read by this Delete Face definition; example: `definition.reads()`.
    pub fn reads(&self) -> FeatureReadFootprint {
        let mut keys = BTreeSet::new();
        keys.insert(FeatureReadKey::Feature(self.body_source));
        for source in &self.face_sources {
            keys.insert(FeatureReadKey::Feature(*source));
        }
        FeatureReadFootprint::new(keys, false)
    }

    /// Resolve validated Delete Face parameters for kernel evaluation; example: `definition.resolve()?`.
    pub fn resolve(&self) -> Result<ResolvedDeleteFace, String> {
        if self.recipe.faces.is_empty() {
            return Err("delete face faces: expected at least one face to delete".into());
        }
        Ok(ResolvedDeleteFace {
            faces: self.recipe.faces.clone(),
            heal_remaining_faces: self.recipe.heal_remaining_faces,
            select_lump_or_void: self.recipe.select_lump_or_void,
        })
    }
}

#[cfg(test)]
#[path = "delete_face_tests.rs"]
mod tests;
