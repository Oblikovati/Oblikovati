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
        if recipe.surfaces.is_empty() {
            return Err("sculpt surfaces []: expected at least one bounding surface".into());
        }
        let mut expected_doc = None;
        let mut seen = BTreeSet::new();
        let mut surface_sources = Vec::with_capacity(recipe.surfaces.len());
        for entry in &recipe.surfaces {
            let (doc, source) = reference_identity(&entry.body, 4, "sculpt surface body")?;
            if let Some(first_doc) = expected_doc {
                if doc != first_doc {
                    return Err(format!(
                        "sculpt surface document {doc:?}: expected document {first_doc:?}"
                    ));
                }
            } else {
                expected_doc = Some(doc);
            }
            if !seen.insert(entry.body.clone()) {
                return Err("sculpt surfaces: expected distinct surface bodies".into());
            }
            surface_sources.push(source);
        }
        let target_solid_source = match (recipe.operation, &recipe.target_solid) {
            (SculptOperation::NewSolid, Some(_)) => {
                return Err(
                    "sculpt NewSolid target_solid Some: expected no target solid for NewSolid"
                        .into(),
                );
            }
            (SculptOperation::NewSolid, None) => None,
            (SculptOperation::Fill | SculptOperation::Remove, None) => {
                return Err(format!(
                    "sculpt {} target_solid None: expected a target solid body",
                    recipe.operation
                ));
            }
            (SculptOperation::Fill | SculptOperation::Remove, Some(solid_key)) => {
                let (doc, source) = reference_identity(solid_key, 4, "sculpt target solid")?;
                if let Some(first_doc) = expected_doc
                    && doc != first_doc
                {
                    return Err(format!(
                        "sculpt target solid document {doc:?}: expected document {first_doc:?}"
                    ));
                }
                if seen.contains(solid_key) {
                    return Err(
                        "sculpt target solid: expected a solid distinct from selected surfaces"
                            .into(),
                    );
                }
                Some(source)
            }
        };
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
    pub(crate) fn reads(&self) -> FeatureReadFootprint {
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
mod tests {
    use super::*;
    use crate::{
        feature::{AuthoredFeature, FeatureSequence, part::PartFeatureDefinition},
        identity::{DocumentGuid, SemanticReferenceName},
    };

    fn body_key(doc: DocumentGuid, context: u64) -> Vec<u8> {
        SemanticReferenceName::new(doc, context, 4, "sculpt", "body", &[1])
            .unwrap()
            .encode()
            .unwrap()
    }

    #[test]
    fn sculpt_recipe_roundtrip_and_versions() {
        let doc: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
        let surf = body_key(doc, 3);
        let solid = body_key(doc, 2);
        let recipe = SculptRecipe {
            version: 1,
            operation: SculptOperation::Remove,
            surfaces: vec![SculptSurfaceSelection {
                body: surf.clone(),
                side: SculptSurfaceSide::Direction1,
            }],
            target_solid: Some(solid.clone()),
        };
        let def = SculptDefinition::from_recipe(recipe.clone()).unwrap();
        assert_eq!(def.recipe(), recipe);
        assert_eq!(def.operation(), SculptOperation::Remove);
        assert_eq!(def.surface_sources(), &[FeatureId(3)]);
        assert_eq!(def.target_solid_source(), Some(FeatureId(2)));

        let mut seq = FeatureSequence::default();
        for id in [FeatureId(2), FeatureId(3)] {
            seq.append(AuthoredFeature::new(
                id,
                &format!("Stub{}", id.0),
                PartFeatureDefinition::Fixed(crate::sketch::SketchPlane::xy()),
                FeatureReadFootprint::default(),
            ))
            .unwrap();
        }
        seq.append(AuthoredFeature::new(
            FeatureId(4),
            "Sculpt1",
            PartFeatureDefinition::Sculpt(Box::new(def.clone())),
            def.reads(),
        ))
        .unwrap();
        let program = seq.part_recipe().unwrap();
        assert_eq!(program.version, 73);
        assert_eq!(program.features[2].definition.version, 63);
        let restored = FeatureSequence::from_part_recipe(&program).unwrap();
        assert_eq!(
            restored.get(FeatureId(4)).unwrap().definition(),
            &PartFeatureDefinition::Sculpt(Box::new(def))
        );
    }

    #[test]
    fn sculpt_validation_rejects_invalid_configurations() {
        let doc: DocumentGuid = "22222222-2222-3333-4444-555555555555".parse().unwrap();
        let surf = body_key(doc, 3);
        let solid = body_key(doc, 2);
        assert!(
            SculptDefinition::from_recipe(SculptRecipe {
                version: 2,
                operation: SculptOperation::Remove,
                surfaces: vec![SculptSurfaceSelection {
                    body: surf.clone(),
                    side: SculptSurfaceSide::Direction1,
                }],
                target_solid: Some(solid.clone()),
            })
            .is_err()
        );
        assert!(
            SculptDefinition::from_recipe(SculptRecipe {
                version: 1,
                operation: SculptOperation::Remove,
                surfaces: Vec::new(),
                target_solid: Some(solid.clone()),
            })
            .is_err()
        );
        assert!(
            SculptDefinition::from_recipe(SculptRecipe {
                version: 1,
                operation: SculptOperation::Remove,
                surfaces: vec![SculptSurfaceSelection {
                    body: surf.clone(),
                    side: SculptSurfaceSide::Direction1,
                }],
                target_solid: None,
            })
            .is_err()
        );
        assert!(
            SculptDefinition::from_recipe(SculptRecipe {
                version: 1,
                operation: SculptOperation::NewSolid,
                surfaces: vec![SculptSurfaceSelection {
                    body: surf.clone(),
                    side: SculptSurfaceSide::Direction1,
                }],
                target_solid: Some(solid),
            })
            .is_err()
        );
        assert!(
            SculptDefinition::from_recipe(SculptRecipe {
                version: 1,
                operation: SculptOperation::NewSolid,
                surfaces: vec![SculptSurfaceSelection {
                    body: surf,
                    side: SculptSurfaceSide::Both,
                }],
                target_solid: None,
            })
            .is_ok()
        );
    }
}
