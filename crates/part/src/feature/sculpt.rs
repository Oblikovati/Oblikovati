// SPDX-License-Identifier: GPL-2.0-only
//! Authored Part Surface Sculpt feature recipe, validation, and resolution (#3918).
use super::{FeatureId, FeatureReadFootprint, FeatureReadKey, fillet::reference_identity};
use std::{collections::BTreeSet, fmt};

/// Operation mode offered in the Sculpt task dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SculptOperation {
    /// Fill / join enclosed material with the target solid (first operation icon).
    #[default]
    Fill,
    /// Remove material bounded by selected surfaces from the target solid (second operation icon).
    Remove,
    /// Create a new solid body from the region enclosed by selected surfaces (third operation icon).
    NewSolid,
}

impl SculptOperation {
    /// True when the operation requires an existing target solid body.
    pub fn requires_solid(self) -> bool {
        !matches!(self, Self::NewSolid)
    }
}

impl fmt::Display for SculptOperation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Fill => f.write_str("Fill"),
            Self::Remove => f.write_str("Remove"),
            Self::NewSolid => f.write_str("New Solid"),
        }
    }
}

/// Side choice offered per surface in Sculpt's Side Selection list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SculptSurfaceSide {
    /// First surface-side choice (primary normal direction).
    #[default]
    Direction1,
    /// Second surface-side choice (opposite normal direction).
    Direction2,
    /// Third surface-side choice (both sides of the surface).
    Both,
}

impl SculptSurfaceSide {
    /// All three side choices in dialog display order.
    pub const ALL: [Self; 3] = [Self::Direction1, Self::Direction2, Self::Both];
}

impl fmt::Display for SculptSurfaceSide {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Direction1 => f.write_str("Direction 1"),
            Self::Direction2 => f.write_str("Direction 2"),
            Self::Both => f.write_str("Both"),
        }
    }
}

/// One selected bounding surface body and its chosen side direction.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SculptSurfaceSelection {
    pub body: Vec<u8>,
    #[serde(default)]
    pub side: SculptSurfaceSide,
}

/// Persisted Sculpt recipe (Part program version 73, source version 63).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SculptRecipe {
    pub version: u32,
    #[serde(default)]
    pub operation: SculptOperation,
    pub surfaces: Vec<SculptSurfaceSelection>,
    #[serde(default)]
    pub target_solid: Option<Vec<u8>>,
}

/// Validated authored Sculpt definition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SculptDefinition {
    recipe: SculptRecipe,
    surface_sources: Vec<FeatureId>,
    target_solid_source: Option<FeatureId>,
}

/// Resolved Sculpt inputs ready for Martensite B-rep evaluation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedSculpt {
    pub operation: SculptOperation,
    pub sides: Vec<SculptSurfaceSide>,
}

type SculptSurfaceCheck = (
    Option<oblikovati_foundation::DocumentGuid>,
    BTreeSet<Vec<u8>>,
    Vec<FeatureId>,
);

fn check_one_sculpt_surface(
    entry: &SculptSurfaceSelection,
    expected_doc: &mut Option<oblikovati_foundation::DocumentGuid>,
    seen: &mut BTreeSet<Vec<u8>>,
) -> Result<FeatureId, String> {
    let (doc, source) = reference_identity(&entry.body, 4, "sculpt surface body")?;
    if let Some(first_doc) = expected_doc.replace(doc)
        && doc != first_doc
    {
        return Err(format!(
            "sculpt surface document {doc:?}: expected document {first_doc:?}"
        ));
    }
    if !seen.insert(entry.body.clone()) {
        return Err("sculpt surfaces: expected distinct surface bodies".into());
    }
    Ok(source)
}

fn validate_sculpt_surfaces(
    surfaces: &[SculptSurfaceSelection],
) -> Result<SculptSurfaceCheck, String> {
    if surfaces.is_empty() {
        return Err("sculpt surfaces []: expected at least one bounding surface".into());
    }
    let (mut expected_doc, mut seen) = (None, BTreeSet::new());
    let sources = surfaces
        .iter()
        .map(|e| check_one_sculpt_surface(e, &mut expected_doc, &mut seen))
        .collect::<Result<Vec<_>, _>>()?;
    Ok((expected_doc, seen, sources))
}

fn validate_sculpt_target(
    operation: SculptOperation,
    target_solid: Option<&Vec<u8>>,
    expected_doc: Option<oblikovati_foundation::DocumentGuid>,
    seen: &BTreeSet<Vec<u8>>,
) -> Result<Option<FeatureId>, String> {
    match (operation, target_solid) {
        (SculptOperation::NewSolid, Some(_)) => {
            Err("sculpt NewSolid target_solid Some: expected no target solid for NewSolid".into())
        }
        (SculptOperation::NewSolid, None) => Ok(None),
        (SculptOperation::Fill | SculptOperation::Remove, None) => Err(format!(
            "sculpt {operation} target_solid None: expected a target solid body"
        )),
        (SculptOperation::Fill | SculptOperation::Remove, Some(solid_key)) => {
            validate_sculpt_solid_key(solid_key, expected_doc, seen).map(Some)
        }
    }
}

fn validate_sculpt_solid_key(
    solid_key: &Vec<u8>,
    expected_doc: Option<oblikovati_foundation::DocumentGuid>,
    seen: &BTreeSet<Vec<u8>>,
) -> Result<FeatureId, String> {
    let (doc, source) = reference_identity(solid_key, 4, "sculpt target solid")?;
    if let Some(first_doc) = expected_doc
        && doc != first_doc
    {
        return Err(format!(
            "sculpt target solid document {doc:?}: expected document {first_doc:?}"
        ));
    }
    if seen.contains(solid_key) {
        return Err("sculpt target solid: expected a solid distinct from selected surfaces".into());
    }
    Ok(source)
}

impl SculptDefinition {
    /// Validate and construct a Sculpt definition from its serialized recipe.
    /// Example: `SculptDefinition::from_recipe(recipe)?`.
    pub fn from_recipe(recipe: SculptRecipe) -> Result<Self, String> {
        if recipe.version != 1 {
            return Err(format!(
                "sculpt recipe version {}: expected 1",
                recipe.version
            ));
        }
        let (expected_doc, seen, surface_sources) = validate_sculpt_surfaces(&recipe.surfaces)?;
        let target_solid_source = validate_sculpt_target(
            recipe.operation,
            recipe.target_solid.as_ref(),
            expected_doc,
            &seen,
        )?;
        Ok(Self {
            recipe,
            surface_sources,
            target_solid_source,
        })
    }

    /// Capture the persisted recipe; example: `definition.recipe()`.
    pub fn recipe(&self) -> SculptRecipe {
        self.recipe.clone()
    }

    /// Inspect the Sculpt operation mode; example: `definition.operation()`.
    pub fn operation(&self) -> SculptOperation {
        self.recipe.operation
    }

    /// Inspect the selected surfaces and their sides; example: `definition.surfaces()`.
    pub fn surfaces(&self) -> &[SculptSurfaceSelection] {
        &self.recipe.surfaces
    }

    /// Inspect the producing feature ids for each selected surface.
    pub fn surface_sources(&self) -> &[FeatureId] {
        &self.surface_sources
    }

    /// Inspect the optional target solid body reference key.
    pub fn target_solid(&self) -> Option<&[u8]> {
        self.recipe.target_solid.as_deref()
    }

    /// Inspect the producing feature id for the target solid, if any.
    pub fn target_solid_source(&self) -> Option<FeatureId> {
        self.target_solid_source
    }

    /// Resolve Sculpt options for Martensite evaluation; example: `definition.resolve()`.
    pub fn resolve(&self) -> ResolvedSculpt {
        ResolvedSculpt {
            operation: self.recipe.operation,
            sides: self.recipe.surfaces.iter().map(|s| s.side).collect(),
        }
    }

    /// Attribute every authored dependency read by this Sculpt feature.
    pub fn reads(&self) -> FeatureReadFootprint {
        let mut keys = BTreeSet::new();
        for &source in &self.surface_sources {
            keys.insert(FeatureReadKey::Feature(source));
        }
        if let Some(solid) = self.target_solid_source {
            keys.insert(FeatureReadKey::Feature(solid));
        }
        FeatureReadFootprint::new(keys, false)
    }
}

#[cfg(test)]
#[path = "sculpt_tests.rs"]
mod tests;
