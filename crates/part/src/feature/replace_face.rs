// SPDX-License-Identifier: GPL-2.0-only
//! Authored Part Surface Replace Face feature recipe, validation, and resolution (#3918).
use super::{FeatureId, FeatureReadFootprint, FeatureReadKey, fillet::reference_identity};
use std::collections::BTreeSet;

/// One replacement face reference paired with its owning body reference key.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReplaceFaceTarget {
    pub body: Vec<u8>,
    pub face: Vec<u8>,
}

/// Persisted Part Surface Replace Face recipe (Part program version 72, source version 62).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReplaceFaceRecipe {
    pub version: u32,
    pub body: Vec<u8>,
    pub existing_faces: Vec<Vec<u8>>,
    pub new_faces: Vec<ReplaceFaceTarget>,
    #[serde(default)]
    pub automatic_face_chain: bool,
}

/// Validated authored Replace Face definition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplaceFaceDefinition {
    recipe: ReplaceFaceRecipe,
    body_source: FeatureId,
    existing_face_sources: Vec<FeatureId>,
    new_face_body_sources: Vec<FeatureId>,
    new_face_sources: Vec<FeatureId>,
}

/// Resolved Replace Face inputs ready for Martensite evaluation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedReplaceFace {
    pub existing_faces: Vec<Vec<u8>>,
    pub new_faces: Vec<Vec<u8>>,
    pub automatic_face_chain: bool,
}

impl ReplaceFaceDefinition {
    /// Validate and construct a Replace Face definition from its serialized recipe.
    /// Example: `ReplaceFaceDefinition::from_recipe(recipe)?`.
    pub fn from_recipe(recipe: ReplaceFaceRecipe) -> Result<Self, String> {
        if recipe.version != 1 {
            return Err(format!(
                "replace face recipe version {}: expected 1",
                recipe.version
            ));
        }
        let (document, body_source) = reference_identity(&recipe.body, 4, "replace face body")?;
        let (unique_existing, existing_face_sources) =
            validate_existing_faces(&recipe.existing_faces, document)?;
        let (new_face_body_sources, new_face_sources) =
            validate_new_faces(&recipe.new_faces, &unique_existing, document)?;
        Ok(Self {
            recipe,
            body_source,
            existing_face_sources,
            new_face_body_sources,
            new_face_sources,
        })
    }

    /// Return a copy of the serialized Replace Face recipe; example: `definition.recipe()`.
    pub fn recipe(&self) -> ReplaceFaceRecipe {
        self.recipe.clone()
    }

    /// Return the encoded target body reference key; example: `definition.body()`.
    pub fn body(&self) -> &[u8] {
        &self.recipe.body
    }

    /// Return the encoded existing face reference keys; example: `definition.existing_faces()`.
    pub fn existing_faces(&self) -> &[Vec<u8>] {
        &self.recipe.existing_faces
    }

    /// Return the replacement face targets; example: `definition.new_faces()`.
    pub fn new_faces(&self) -> &[ReplaceFaceTarget] {
        &self.recipe.new_faces
    }

    /// Whether Automatic Face Chain is enabled; example: `definition.automatic_face_chain()`.
    pub fn automatic_face_chain(&self) -> bool {
        self.recipe.automatic_face_chain
    }

    /// Return the producer feature id for the target body; example: `definition.body_source()`.
    pub fn body_source(&self) -> FeatureId {
        self.body_source
    }

    /// Return producer feature ids aligned with `new_faces()`; example: `definition.new_face_body_sources()`.
    pub fn new_face_body_sources(&self) -> &[FeatureId] {
        &self.new_face_body_sources
    }

    /// Report every upstream feature read by this Replace Face definition; example: `definition.reads()`.
    pub fn reads(&self) -> FeatureReadFootprint {
        let mut keys = BTreeSet::new();
        keys.insert(FeatureReadKey::Feature(self.body_source));
        for &source in &self.existing_face_sources {
            keys.insert(FeatureReadKey::Feature(source));
        }
        for &source in &self.new_face_body_sources {
            keys.insert(FeatureReadKey::Feature(source));
        }
        for &source in &self.new_face_sources {
            keys.insert(FeatureReadKey::Feature(source));
        }
        FeatureReadFootprint::new(keys, false)
    }

    /// Resolve validated Replace Face parameters for kernel evaluation; example: `definition.resolve()?`.
    pub fn resolve(&self) -> Result<ResolvedReplaceFace, String> {
        if self.recipe.existing_faces.is_empty() {
            return Err(ERR_EMPTY_EXISTING.into());
        }
        if self.recipe.new_faces.is_empty() {
            return Err(ERR_EMPTY_NEW.into());
        }
        let new_faces = self
            .recipe
            .new_faces
            .iter()
            .map(|t| t.face.clone())
            .collect();
        Ok(ResolvedReplaceFace {
            existing_faces: self.recipe.existing_faces.clone(),
            new_faces,
            automatic_face_chain: self.recipe.automatic_face_chain,
        })
    }
}

const ERR_EMPTY_EXISTING: &str =
    "replace face existing_faces: expected at least one existing face to replace";
const ERR_EMPTY_NEW: &str =
    "replace face new_faces: expected at least one replacement face or surface";

fn validate_one_existing_face<'a>(
    face: &'a [u8],
    document: oblikovati_foundation::DocumentGuid,
    unique: &mut BTreeSet<&'a [u8]>,
) -> Result<FeatureId, String> {
    if !unique.insert(face) {
        return Err("replace face existing_faces: expected unique existing face references".into());
    }
    let (doc, source) = reference_identity(face, 1, "replace face existing")?;
    if doc != document {
        return Err(format!(
            "replace face existing face document {doc:?}: expected body document {document:?}"
        ));
    }
    Ok(source)
}

fn validate_existing_faces(
    faces: &[Vec<u8>],
    document: oblikovati_foundation::DocumentGuid,
) -> Result<(BTreeSet<&[u8]>, Vec<FeatureId>), String> {
    if faces.is_empty() {
        return Err(
            "replace face existing_faces: expected at least one existing face to replace".into(),
        );
    }
    let mut unique = BTreeSet::new();
    let sources = faces
        .iter()
        .map(|f| validate_one_existing_face(f, document, &mut unique))
        .collect::<Result<Vec<_>, _>>()?;
    Ok((unique, sources))
}

fn check_same_doc(
    key: &[u8],
    kind: u32,
    ctx: &str,
    document: oblikovati_foundation::DocumentGuid,
) -> Result<FeatureId, String> {
    let (doc, src) = reference_identity(key, kind, ctx)?;
    if doc != document {
        return Err(format!(
            "{ctx} document {doc:?}: expected body document {document:?}"
        ));
    }
    Ok(src)
}

fn validate_one_new_face<'a>(
    target: &'a ReplaceFaceTarget,
    unique_existing: &BTreeSet<&[u8]>,
    unique_new: &mut BTreeSet<&'a [u8]>,
    document: oblikovati_foundation::DocumentGuid,
) -> Result<(FeatureId, FeatureId), String> {
    if !unique_new.insert(target.face.as_slice()) {
        return Err("replace face new_faces: expected unique replacement face references".into());
    }
    if unique_existing.contains(target.face.as_slice()) {
        return Err(
            "replace face new_faces: replacement face must differ from existing faces".into(),
        );
    }
    let bsrc = check_same_doc(&target.body, 4, "replace face new body", document)?;
    let fsrc = check_same_doc(&target.face, 1, "replace face new", document)?;
    Ok((bsrc, fsrc))
}

fn validate_new_faces(
    targets: &[ReplaceFaceTarget],
    unique_existing: &BTreeSet<&[u8]>,
    doc: oblikovati_foundation::DocumentGuid,
) -> Result<(Vec<FeatureId>, Vec<FeatureId>), String> {
    if targets.is_empty() {
        return Err(ERR_EMPTY_NEW.into());
    }
    let mut unique_new = BTreeSet::new();
    let pairs: Vec<_> = targets
        .iter()
        .map(|t| validate_one_new_face(t, unique_existing, &mut unique_new, doc))
        .collect::<Result<_, _>>()?;
    Ok(pairs.into_iter().unzip())
}

#[cfg(test)]
#[path = "replace_face_tests.rs"]
mod tests;
