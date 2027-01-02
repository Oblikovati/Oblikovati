// SPDX-License-Identifier: GPL-2.0-only
//! Authored Part Modify Thread feature recipe, validation, and parameter resolution (#3918).
use super::{
    FeatureId, FeatureReadFootprint, FeatureReadKey, fillet::reference_identity,
    work_geometry::DatumLength,
};
use crate::parameter::ParameterCollection;
use std::collections::BTreeSet;

/// Helical direction of a standard thread.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ThreadHandedness {
    #[default]
    RightHand,
    LeftHand,
}

/// Authored thread standard, nominal size, designation, class, and hand.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThreadSpecification {
    pub thread_type: String,
    pub size: String,
    pub designation: String,
    pub class: String,
    #[serde(default)]
    pub handedness: ThreadHandedness,
}

fn default_display_in_model() -> bool {
    true
}

/// Persisted Part Modify Thread recipe (Part program version 58).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThreadRecipe {
    pub version: u32,
    pub body: Vec<u8>,
    pub face: Vec<u8>,
    pub full_depth: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub depth: Option<DatumLength>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset: Option<DatumLength>,
    #[serde(default = "default_display_in_model")]
    pub display_in_model: bool,
    pub spec: ThreadSpecification,
}

/// Validated authored Thread definition.
#[derive(Clone, Debug, PartialEq)]
pub struct ThreadDefinition {
    recipe: ThreadRecipe,
    body_source: FeatureId,
    face_source: FeatureId,
}

/// Resolved numeric Thread inputs ready for Martensite evaluation (model units: cm).
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedThread {
    pub body: Vec<u8>,
    pub face: Vec<u8>,
    pub full_depth: bool,
    pub depth_cm: Option<f64>,
    pub offset_cm: f64,
    pub display_in_model: bool,
    pub spec: ThreadSpecification,
}

fn validate_thread_depths(recipe: &ThreadRecipe) -> Result<(), String> {
    if !recipe.full_depth {
        let depth = recipe
            .depth
            .ok_or_else(|| "thread depth None: expected a positive depth".to_owned())?;
        validate_positive_source(depth, "thread depth")?;
    } else if let Some(depth) = recipe.depth {
        validate_positive_source(depth, "thread depth")?;
    }
    if let Some(offset) = recipe.offset {
        validate_nonnegative_source(offset, "thread offset")?;
    }
    Ok(())
}

fn validate_thread_refs(body: &[u8], face: &[u8]) -> Result<(FeatureId, FeatureId), String> {
    let (doc, body_source) = reference_identity(body, 4, "thread body")?;
    let (face_doc, face_source) = reference_identity(face, 1, "thread face")?;
    if doc != face_doc {
        return Err(format!(
            "thread face document {face_doc:?}: expected body document {doc:?}"
        ));
    }
    Ok((body_source, face_source))
}

impl ThreadDefinition {
    /// Validate and construct a Thread definition from its serialized recipe.
    /// Example: `ThreadDefinition::from_recipe(recipe)?`.
    pub fn from_recipe(recipe: ThreadRecipe) -> Result<Self, String> {
        if recipe.version != 1 {
            return Err(format!(
                "thread recipe version {}: expected 1",
                recipe.version
            ));
        }
        let (body_source, face_source) = validate_thread_refs(&recipe.body, &recipe.face)?;
        validate_spec(&recipe.spec)?;
        validate_thread_depths(&recipe)?;
        Ok(Self {
            recipe,
            body_source,
            face_source,
        })
    }

    /// Copy authored inputs for persistence; example: `thread.recipe()`.
    pub fn recipe(&self) -> ThreadRecipe {
        self.recipe.clone()
    }

    /// Inspect the target body reference key; example: `thread.body()`.
    pub fn body(&self) -> &[u8] {
        &self.recipe.body
    }

    /// Inspect the target cylindrical or conical face key; example: `thread.face()`.
    pub fn face(&self) -> &[u8] {
        &self.recipe.face
    }

    /// Inspect the source feature that produced the target body; example: `thread.body_source()`.
    pub fn body_source(&self) -> FeatureId {
        self.body_source
    }

    /// Collect the feature and parameter dependencies; example: `thread.reads()`.
    pub fn reads(&self) -> FeatureReadFootprint {
        let mut keys = BTreeSet::new();
        keys.insert(FeatureReadKey::Feature(self.body_source));
        keys.insert(FeatureReadKey::Feature(self.face_source));
        if let Some(DatumLength::Parameter(id)) = self.recipe.depth {
            keys.insert(FeatureReadKey::Parameter(id));
        }
        if let Some(DatumLength::Parameter(id)) = self.recipe.offset {
            keys.insert(FeatureReadKey::Parameter(id));
        }
        FeatureReadFootprint::new(keys, false)
    }

    fn resolve_depth_offset(
        &self,
        parameters: &ParameterCollection<u64>,
    ) -> Result<(Option<f64>, f64), String> {
        if self.recipe.full_depth {
            return Ok((None, 0.0));
        }
        let depth = self
            .recipe
            .depth
            .ok_or_else(|| "thread depth None: expected a positive depth".to_owned())?;
        let depth_cm = resolve_positive(depth, parameters, "depth")?;
        let offset_cm = match self.recipe.offset {
            Some(offset) => resolve_nonnegative(offset, parameters, "offset")?,
            None => 0.0,
        };
        Ok((Some(depth_cm), offset_cm))
    }

    /// Resolve current dimensions in working units (cm); example: `thread.resolve(&parameters)?`.
    pub fn resolve(&self, parameters: &ParameterCollection<u64>) -> Result<ResolvedThread, String> {
        let (depth_cm, offset_cm) = self.resolve_depth_offset(parameters)?;
        Ok(ResolvedThread {
            body: self.recipe.body.clone(),
            face: self.recipe.face.clone(),
            full_depth: self.recipe.full_depth,
            depth_cm,
            offset_cm,
            display_in_model: self.recipe.display_in_model,
            spec: self.recipe.spec.clone(),
        })
    }
}

fn validate_spec(spec: &ThreadSpecification) -> Result<(), String> {
    for (label, value) in [
        ("thread type", spec.thread_type.as_str()),
        ("thread size", spec.size.as_str()),
        ("thread designation", spec.designation.as_str()),
        ("thread class", spec.class.as_str()),
    ] {
        if value.trim().is_empty() || value.contains('\0') {
            return Err(format!(
                "{label} {value:?}: expected non-empty text without NUL"
            ));
        }
    }
    Ok(())
}

fn validate_positive_source(length: DatumLength, label: &str) -> Result<(), String> {
    super::slot::validate_length_source_with_zero(length, label, false)
}

fn validate_nonnegative_source(length: DatumLength, label: &str) -> Result<(), String> {
    super::slot::validate_length_source_with_zero(length, label, true)
}

fn resolve_positive(
    length: DatumLength,
    parameters: &ParameterCollection<u64>,
    label: &str,
) -> Result<f64, String> {
    let value = length
        .resolve(parameters)
        .map_err(|cause| format!("thread {label} {length:?}: {cause}"))?;
    if !value.is_finite() || value <= 0.0 {
        return Err(format!(
            "thread {label} {value}: expected finite positive length"
        ));
    }
    Ok(value)
}

fn resolve_nonnegative(
    length: DatumLength,
    parameters: &ParameterCollection<u64>,
    label: &str,
) -> Result<f64, String> {
    let value = length
        .resolve(parameters)
        .map_err(|cause| format!("thread {label} {length:?}: {cause}"))?;
    if !value.is_finite() || value < 0.0 {
        return Err(format!(
            "thread {label} {value}: expected finite nonnegative length"
        ));
    }
    Ok(value)
}

#[cfg(test)]
#[path = "thread_tests.rs"]
mod tests;
