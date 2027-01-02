// SPDX-License-Identifier: GPL-2.0-only
//! Authored Part Modify Finish feature recipe, validation, and resolution (#3918).
use super::{FeatureId, FeatureReadFootprint, FeatureReadKey, fillet::reference_identity};
use std::collections::BTreeSet;

/// The five finish categories exposed by the Part Modify Finish command (#3918).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum FinishType {
    /// Type 1: Appearance / general coating.
    Appearance,
    /// Type 2: Material coating / plating (e.g., `Zn12/Cn/T2`).
    MaterialCoating,
    /// Type 3: Heat treatment (exposes `Hardness` and `Depth`).
    HeatTreatment,
    /// Type 4: Surface texture (e.g., `Barrel Finishing`).
    SurfaceTexture,
    /// Type 5: Paint (defaults to `Prime/Paint RAL 3018`, `Red`, `50 micron`).
    #[default]
    Paint,
}

impl FinishType {
    /// All five finish types in UI button order (1st..5th); example: `FinishType::ALL`.
    pub const ALL: [Self; 5] = [
        Self::Appearance,
        Self::MaterialCoating,
        Self::HeatTreatment,
        Self::SurfaceTexture,
        Self::Paint,
    ];

    /// Return the 1-based ordinal for this finish type; example: `FinishType::Paint.ordinal() == 5`.
    pub const fn ordinal(self) -> u8 {
        match self {
            Self::Appearance => 1,
            Self::MaterialCoating => 2,
            Self::HeatTreatment => 3,
            Self::SurfaceTexture => 4,
            Self::Paint => 5,
        }
    }

    /// Return the user-facing category name; example: `FinishType::Paint.label() == "Paint"`.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Appearance => "Appearance",
            Self::MaterialCoating => "Material Coating",
            Self::HeatTreatment => "Heat Treatment",
            Self::SurfaceTexture => "Surface Texture",
            Self::Paint => "Paint",
        }
    }
}

/// Persisted Part Modify Finish recipe (Part program version 65, source version 55).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FinishRecipe {
    pub version: u32,
    pub body: Vec<u8>,
    pub included_faces: Vec<Vec<u8>>,
    #[serde(default)]
    pub excluded_faces: Vec<Vec<u8>>,
    pub finish_type: FinishType,
    pub process: String,
    pub appearance: String,
    #[serde(default)]
    pub thickness: String,
    #[serde(default)]
    pub hardness: String,
    #[serde(default)]
    pub depth: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub short_description: String,
    #[serde(default)]
    pub comment: String,
    #[serde(default)]
    pub export_all_parameters: bool,
}

/// Validated authored Finish definition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FinishDefinition {
    recipe: FinishRecipe,
    body_source: FeatureId,
    face_sources: Vec<FeatureId>,
}

/// Resolved Finish inputs ready for Martensite evaluation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedFinish {
    pub included_faces: Vec<Vec<u8>>,
    pub excluded_faces: Vec<Vec<u8>>,
    pub finish_type: FinishType,
    pub process: String,
    pub appearance: String,
    pub thickness: String,
    pub hardness: String,
    pub depth: String,
    pub description: String,
    pub short_description: String,
    pub comment: String,
    pub export_all_parameters: bool,
}

impl ResolvedFinish {
    /// Return effective faces after subtracting excluded faces from included faces.
    /// Example: `resolved.effective_faces()` preserves authored order.
    pub fn effective_faces(&self) -> Vec<&[u8]> {
        self.included_faces
            .iter()
            .filter(|face| !self.excluded_faces.iter().any(|ex| ex == *face))
            .map(Vec::as_slice)
            .collect()
    }
}

fn validate_one_finish_face<'a>(
    face: &'a Vec<u8>,
    document: oblikovati_foundation::DocumentGuid,
    label: &str,
    unique: &mut BTreeSet<&'a Vec<u8>>,
) -> Result<FeatureId, String> {
    if !unique.insert(face) {
        return Err(format!(
            "finish {label} faces: expected unique face references"
        ));
    }
    let (face_doc, source) = reference_identity(face, 1, &format!("finish {label} face"))?;
    if face_doc != document {
        return Err(format!(
            "finish {label} face document {face_doc:?}: expected body document {document:?}"
        ));
    }
    Ok(source)
}

fn validate_finish_face_list<'a>(
    faces: &'a [Vec<u8>],
    document: oblikovati_foundation::DocumentGuid,
    label: &str,
    out_sources: &mut Vec<FeatureId>,
) -> Result<BTreeSet<&'a Vec<u8>>, String> {
    let mut unique = BTreeSet::new();
    for face in faces {
        out_sources.push(validate_one_finish_face(
            face,
            document,
            label,
            &mut unique,
        )?);
    }
    Ok(unique)
}

fn validate_finish_faces(
    recipe: &FinishRecipe,
    document: oblikovati_foundation::DocumentGuid,
) -> Result<Vec<FeatureId>, String> {
    if recipe.included_faces.is_empty() {
        return Err("finish included faces: expected at least one included face".into());
    }
    let mut sources = Vec::new();
    validate_finish_face_list(&recipe.included_faces, document, "included", &mut sources)?;
    let excluded =
        validate_finish_face_list(&recipe.excluded_faces, document, "excluded", &mut sources)?;
    if recipe.included_faces.iter().all(|f| excluded.contains(f)) {
        return Err(
            "finish faces: expected at least one included face remaining after exclusion".into(),
        );
    }
    Ok(sources)
}

impl FinishDefinition {
    /// Validate and construct a Finish definition from its serialized recipe.
    /// Example: `FinishDefinition::from_recipe(recipe)?`.
    pub fn from_recipe(recipe: FinishRecipe) -> Result<Self, String> {
        if recipe.version != 1 {
            return Err(format!(
                "finish recipe version {}: expected 1",
                recipe.version
            ));
        }
        let (document, body_source) = reference_identity(&recipe.body, 4, "finish body")?;
        let face_sources = validate_finish_faces(&recipe, document)?;
        Ok(Self {
            recipe,
            body_source,
            face_sources,
        })
    }

    /// Return a copy of the serialized Finish recipe; example: `definition.recipe()`.
    pub fn recipe(&self) -> FinishRecipe {
        self.recipe.clone()
    }

    /// Return the encoded target body reference key; example: `definition.body()`.
    pub fn body(&self) -> &[u8] {
        &self.recipe.body
    }

    /// Return the producer feature id for the target body; example: `definition.body_source()`.
    pub fn body_source(&self) -> FeatureId {
        self.body_source
    }

    /// Return the encoded included face keys; example: `definition.included_faces()`.
    pub fn included_faces(&self) -> &[Vec<u8>] {
        &self.recipe.included_faces
    }

    /// Return the encoded excluded face keys; example: `definition.excluded_faces()`.
    pub fn excluded_faces(&self) -> &[Vec<u8>] {
        &self.recipe.excluded_faces
    }

    /// Report every upstream feature read by this Finish definition; example: `definition.reads()`.
    pub fn reads(&self) -> FeatureReadFootprint {
        let mut keys = BTreeSet::new();
        keys.insert(FeatureReadKey::Feature(self.body_source));
        for source in &self.face_sources {
            keys.insert(FeatureReadKey::Feature(*source));
        }
        FeatureReadFootprint::new(keys, false)
    }

    /// Resolve validated Finish inputs for kernel evaluation; example: `definition.resolve()?`.
    pub fn resolve(&self) -> Result<ResolvedFinish, String> {
        let resolved = ResolvedFinish {
            included_faces: self.recipe.included_faces.clone(),
            excluded_faces: self.recipe.excluded_faces.clone(),
            finish_type: self.recipe.finish_type,
            process: self.recipe.process.clone(),
            appearance: self.recipe.appearance.clone(),
            thickness: self.recipe.thickness.clone(),
            hardness: self.recipe.hardness.clone(),
            depth: self.recipe.depth.clone(),
            description: self.recipe.description.clone(),
            short_description: self.recipe.short_description.clone(),
            comment: self.recipe.comment.clone(),
            export_all_parameters: self.recipe.export_all_parameters,
        };
        if resolved.effective_faces().is_empty() {
            return Err("finish faces: expected at least one effective included face".into());
        }
        Ok(resolved)
    }
}

#[cfg(test)]
#[path = "finish_tests.rs"]
mod tests;
