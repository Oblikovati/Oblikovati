// SPDX-License-Identifier: GPL-2.0-only
//! Authored Part Modify Copy Object feature recipe, validation, and resolution (#3918).
use super::{
    FeatureId, FeatureReadFootprint, FeatureReadKey,
    fillet::reference_identity,
    work_plane::{WorkPlaneDefinition, WorkPlaneError},
};
use std::{collections::BTreeSet, fmt};

/// Output method for Part Modify Copy Object.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum CopyObjectMethod {
    /// Create a new surface, composite, or repaired body from the selected inputs.
    #[default]
    CreateObject,
    /// Join copied faces into an existing surface or composite target body.
    JoinExisting,
}

impl CopyObjectMethod {
    /// Display caption in the Copy Object panel.
    pub const fn label(self) -> &'static str {
        match self {
            Self::CreateObject => "Create Object",
            Self::JoinExisting => "Join Existing",
        }
    }
}

impl fmt::Display for CopyObjectMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

/// Output object kind for `CopyObjectMethod::CreateObject`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum CopyObjectOutput {
    /// First Object option: copy into a standalone surface body (`SrfN`).
    #[default]
    Surface,
    /// Second Object option: copy into a composite feature (`CompositeN`) with one surface body.
    Composite,
    /// Third Object option: copy into a repaired surface body (`Repaired Geometry`).
    RepairedGeometry,
}

impl CopyObjectOutput {
    /// Ordered Object choices shown left-to-right in Copy Object.
    pub const ALL: [Self; 3] = [Self::Surface, Self::Composite, Self::RepairedGeometry];

    /// Display tooltip/caption for each output option.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Surface => "Surface",
            Self::Composite => "Composite",
            Self::RepairedGeometry => "Repaired Geometry",
        }
    }

    /// Browser feature prefix for this output option.
    pub const fn feature_prefix(self) -> &'static str {
        match self {
            Self::Surface => "CopyObject",
            Self::Composite => "Composite",
            Self::RepairedGeometry => "Repair",
        }
    }
}

impl fmt::Display for CopyObjectOutput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

/// Persisted Part Modify Copy Object recipe (Part program version 84, source version 74).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CopyObjectRecipe {
    pub version: u32,
    pub source_bodies: Vec<Vec<u8>>,
    #[serde(default)]
    pub method: CopyObjectMethod,
    #[serde(default)]
    pub output: CopyObjectOutput,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub existing_target: Option<Vec<u8>>,
    #[serde(default)]
    pub delete_original: bool,
}

/// Validated authored Part Modify Copy Object definition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CopyObjectDefinition {
    recipe: CopyObjectRecipe,
    source_body_ids: Vec<FeatureId>,
    existing_target_source: Option<FeatureId>,
}

/// Resolved Copy Object inputs ready for Martensite B-rep surface/composite assembly.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedCopyObject {
    pub method: CopyObjectMethod,
    pub output: CopyObjectOutput,
    pub existing_target: Option<Vec<u8>>,
    pub delete_original: bool,
}

fn check_doc_match(
    doc: oblikovati_foundation::DocumentGuid,
    expected: Option<oblikovati_foundation::DocumentGuid>,
    label: &str,
) -> Result<(), String> {
    if let Some(exp) = expected
        && doc != exp
    {
        return Err(format!(
            "copy object {label} document {doc:?}: expected {exp:?}"
        ));
    }
    Ok(())
}

type CopySources<'a> = (
    Option<oblikovati_foundation::DocumentGuid>,
    Vec<FeatureId>,
    BTreeSet<&'a [u8]>,
);

fn validate_copy_sources(bodies: &[Vec<u8>]) -> Result<CopySources<'_>, String> {
    let mut seen = BTreeSet::new();
    let mut ids = Vec::with_capacity(bodies.len());
    let mut document = None;
    for body in bodies {
        let (doc, producer) = reference_identity(body, 4, "copy object source body")?;
        check_doc_match(doc, document, "source body")?;
        document.get_or_insert(doc);
        if !seen.insert(body.as_slice()) {
            return Err(format!(
                "copy object source body {body:?}: expected distinct selected bodies"
            ));
        }
        ids.push(producer);
    }
    Ok((document, ids, seen))
}

fn validate_join_target(
    target: &[u8],
    document: Option<oblikovati_foundation::DocumentGuid>,
    seen: &BTreeSet<&[u8]>,
) -> Result<FeatureId, String> {
    let (doc, producer) = reference_identity(target, 4, "copy object existing target")?;
    check_doc_match(doc, document, "existing target")?;
    if seen.contains(target) {
        let msg = format!(
            "copy object existing target {target:?}: expected a target body distinct from source bodies"
        );
        return Err(msg);
    }
    Ok(producer)
}

fn validate_existing_target(
    method: CopyObjectMethod,
    target: Option<&Vec<u8>>,
    document: Option<oblikovati_foundation::DocumentGuid>,
    seen: &BTreeSet<&[u8]>,
) -> Result<Option<FeatureId>, String> {
    match (method, target) {
        (CopyObjectMethod::CreateObject, None) => Ok(None),
        (CopyObjectMethod::CreateObject, Some(_)) => {
            Err("copy object existing_target: expected None when method is CreateObject".into())
        }
        (CopyObjectMethod::JoinExisting, None) => Err(
            "copy object existing_target None: expected an existing target body for JoinExisting"
                .into(),
        ),
        (CopyObjectMethod::JoinExisting, Some(t)) => {
            validate_join_target(t, document, seen).map(Some)
        }
    }
}

impl CopyObjectDefinition {
    /// Validate and construct a Copy Object definition from its serialized recipe.
    /// Example: `CopyObjectDefinition::from_recipe(recipe)?`.
    pub fn from_recipe(recipe: CopyObjectRecipe) -> Result<Self, String> {
        if recipe.version != 1 {
            return Err(format!(
                "copy object recipe version {}: expected 1",
                recipe.version
            ));
        }
        if recipe.source_bodies.is_empty() {
            return Err("copy object source_bodies []: expected at least one selected body".into());
        }
        let (doc, source_body_ids, seen) = validate_copy_sources(&recipe.source_bodies)?;
        let target = recipe.existing_target.as_ref();
        let existing_target_source = validate_existing_target(recipe.method, target, doc, &seen)?;
        Ok(Self {
            recipe,
            source_body_ids,
            existing_target_source,
        })
    }

    /// Copy the serializable recipe; example: `definition.recipe()`.
    pub fn recipe(&self) -> CopyObjectRecipe {
        self.recipe.clone()
    }

    /// Selected source body keys in authored order; example: `definition.source_bodies()`.
    pub fn source_bodies(&self) -> &[Vec<u8>] {
        &self.recipe.source_bodies
    }

    /// Producer feature IDs of selected source bodies; example: `definition.source_body_ids()`.
    pub fn source_body_ids(&self) -> &[FeatureId] {
        &self.source_body_ids
    }

    /// Authored output method; example: `definition.method()`.
    pub fn method(&self) -> CopyObjectMethod {
        self.recipe.method
    }

    /// Authored output object kind; example: `definition.output()`.
    pub fn output(&self) -> CopyObjectOutput {
        self.recipe.output
    }

    /// Existing target body key when `method == JoinExisting`; example: `definition.existing_target()`.
    pub fn existing_target(&self) -> Option<&[u8]> {
        self.recipe.existing_target.as_deref()
    }

    /// Producer feature ID of the existing target body when `method == JoinExisting`.
    pub fn existing_target_source(&self) -> Option<FeatureId> {
        self.existing_target_source
    }

    /// Whether original source bodies are deleted after copying; example: `definition.delete_original()`.
    pub fn delete_original(&self) -> bool {
        self.recipe.delete_original
    }

    /// Whether this feature replaces an existing target body slot in-place.
    pub fn replaces_target_body(&self) -> bool {
        self.recipe.method == CopyObjectMethod::JoinExisting
    }

    /// Attribute all read dependencies; example: `definition.reads()`.
    pub fn reads(&self) -> FeatureReadFootprint {
        let mut keys: Vec<_> = self
            .source_body_ids
            .iter()
            .copied()
            .map(FeatureReadKey::Feature)
            .collect();
        if let Some(target) = self.existing_target_source {
            keys.push(FeatureReadKey::Feature(target));
        }
        FeatureReadFootprint::new(keys, false)
    }

    /// Build resolved inputs for Martensite evaluation; example: `definition.resolve()`.
    pub fn resolve(&self) -> ResolvedCopyObject {
        ResolvedCopyObject {
            method: self.recipe.method,
            output: self.recipe.output,
            existing_target: self.recipe.existing_target.clone(),
            delete_original: self.recipe.delete_original,
        }
    }
}

/// Restore a serialized Copy Object recipe into the shared Part feature enum.
pub(crate) fn restore_definition(
    recipe: CopyObjectRecipe,
) -> Result<WorkPlaneDefinition, WorkPlaneError> {
    CopyObjectDefinition::from_recipe(recipe)
        .map(|definition| WorkPlaneDefinition::CopyObject(Box::new(definition)))
        .map_err(WorkPlaneError::BodyReference)
}

#[cfg(test)]
#[path = "copy_object_tests.rs"]
mod tests;
