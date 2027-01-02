// SPDX-License-Identifier: GPL-2.0-only
//! The present position of bodies becomes their zero position (#4405).
use super::{
    FeatureId, FeatureReadFootprint, FeatureReadKey,
    fillet::reference_identity,
    work_plane::{WorkPlaneDefinition, WorkPlaneError},
};
use std::collections::BTreeSet;

/// The saved input: the reference keys of the bodies (Part program version 102, source version 91).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ZeroTransformsRecipe {
    pub version: u32,
    pub bodies: Vec<Vec<u8>>,
}

/// The bodies whose stored motion becomes the identity. Their geometry and names stay.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZeroTransformsDefinition {
    bodies: Vec<(FeatureId, Vec<u8>)>,
}

impl ZeroTransformsDefinition {
    /// Examine a saved recipe. Example: `ZeroTransformsDefinition::from_recipe(recipe)?`.
    pub fn from_recipe(recipe: ZeroTransformsRecipe) -> Result<Self, String> {
        if recipe.version != 1 {
            return Err(format!(
                "zero transforms recipe version {}: expected 1",
                recipe.version
            ));
        }
        Self::new(recipe.bodies)
    }

    /// Name the bodies. Example: `ZeroTransformsDefinition::new(vec![body_key])?`.
    pub fn new(bodies: Vec<Vec<u8>>) -> Result<Self, String> {
        let distinct: BTreeSet<_> = bodies.iter().collect();
        if bodies.is_empty() || distinct.len() != bodies.len() {
            return Err(format!(
                "zero transforms, {} bodies of which {} are distinct: expected one or more \
                 distinct bodies",
                bodies.len(),
                distinct.len()
            ));
        }
        let named = bodies.into_iter().map(|key| {
            let (_, source) = reference_identity(&key, 4, "zero transforms body")?;
            Ok((source, key))
        });
        let bodies = named.collect::<Result<_, String>>()?;
        Ok(Self { bodies })
    }

    /// The input to save. Example: `definition.recipe()`.
    pub fn recipe(&self) -> ZeroTransformsRecipe {
        ZeroTransformsRecipe {
            version: 1,
            bodies: self.keys().map(<[u8]>::to_vec).collect(),
        }
    }

    /// Each body as its first producer and its reference key.
    /// Example: `for (feature, key) in definition.bodies() {}`.
    pub fn bodies(&self) -> impl Iterator<Item = (FeatureId, &[u8])> {
        let bodies = self.bodies.iter();
        bodies.map(|(source, key)| (*source, key.as_slice()))
    }

    /// The reference keys of the bodies. Example: `definition.keys().count()`.
    pub fn keys(&self) -> impl Iterator<Item = &[u8]> {
        self.bodies().map(|(_, key)| key)
    }

    /// The features that this one reads. Example: `definition.reads()`.
    pub fn reads(&self) -> FeatureReadFootprint {
        let sources = self.bodies().map(|(source, _)| source);
        FeatureReadFootprint::new(sources.map(FeatureReadKey::Feature), false)
    }
}

/// Make the shared feature definition of a saved recipe.
pub(crate) fn restore_definition(
    recipe: ZeroTransformsRecipe,
) -> Result<WorkPlaneDefinition, WorkPlaneError> {
    ZeroTransformsDefinition::from_recipe(recipe)
        .map(|definition| WorkPlaneDefinition::ZeroTransforms(Box::new(definition)))
        .map_err(WorkPlaneError::BodyReference)
}

#[cfg(test)]
#[path = "zero_transforms_tests.rs"]
mod tests;
