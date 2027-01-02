// SPDX-License-Identifier: GPL-2.0-only
use crate::feature::work_geometry::WorkPlaneDisplaySettings;

use super::{PartFeatureProgramRecipe, PartFeatureProgramRecipeError, WorkPlaneFeatureRecipe};

pub(super) const MAX_PROGRAM_VERSION: u32 = 103;
/// The first version with the name of a datum in the view (#4430).
const SHOWN_NAME_VERSION: u32 = 103;

pub(super) fn program_recipe_version(features: &[WorkPlaneFeatureRecipe]) -> u32 {
    let definitions = features
        .iter()
        .map(|feature| feature.definition.definition.minimum_program_version())
        .max()
        .unwrap_or(1);
    definitions
        .max(metadata_program_version(features))
        .max(shown_name_version(features))
}

fn shown_name_version(features: &[WorkPlaneFeatureRecipe]) -> u32 {
    match features.iter().any(|feature| feature.shows_name) {
        true => SHOWN_NAME_VERSION,
        false => 1,
    }
}

pub(super) fn validate_program_version(
    recipe: &PartFeatureProgramRecipe,
) -> Result<(), PartFeatureProgramRecipeError> {
    if !matches!(recipe.version, 1..=MAX_PROGRAM_VERSION) {
        return Err(PartFeatureProgramRecipeError::Version(recipe.version));
    }
    validate_definition_versions(recipe)?;
    validate_visibility_version(recipe)?;
    validate_shown_name_version(recipe)?;
    validate_ownership_version(recipe)?;
    validate_orientation_version(recipe)?;
    validate_display_version(recipe)?;
    validate_construction_version(recipe)
}

fn validate_construction_version(
    recipe: &PartFeatureProgramRecipe,
) -> Result<(), PartFeatureProgramRecipeError> {
    let marked = recipe.features.iter().find(|feature| feature.construction);
    match marked.filter(|_| recipe.version == 1) {
        Some(feature) => Err(PartFeatureProgramRecipeError::LegacyConstruction(
            feature.id,
        )),
        None => Ok(()),
    }
}

fn validate_definition_versions(
    recipe: &PartFeatureProgramRecipe,
) -> Result<(), PartFeatureProgramRecipeError> {
    for feature in &recipe.features {
        let minimum = feature.definition.definition.minimum_program_version();
        if recipe.version < minimum {
            return Err(PartFeatureProgramRecipeError::LegacyDefinition {
                feature: feature.id,
                minimum,
            });
        }
    }
    Ok(())
}

fn metadata_program_version(features: &[WorkPlaneFeatureRecipe]) -> u32 {
    let plane_version = plane_metadata_version(features);
    if plane_version > 1 {
        return plane_version;
    }
    if features
        .iter()
        .any(|feature| !feature.owned_scalars.is_empty())
    {
        return 7;
    }
    if features.iter().any(|feature| !feature.visible) {
        return 5;
    }
    if features.iter().any(|feature| feature.construction) {
        return 2;
    }
    1
}
fn validate_orientation_version(
    recipe: &PartFeatureProgramRecipe,
) -> Result<(), PartFeatureProgramRecipeError> {
    if recipe.version < 8
        && let Some(feature) = recipe
            .features
            .iter()
            .find(|feature| feature.normal_flipped)
    {
        return Err(PartFeatureProgramRecipeError::LegacyDefinition {
            feature: feature.id,
            minimum: 8,
        });
    }
    Ok(())
}
fn validate_visibility_version(
    recipe: &PartFeatureProgramRecipe,
) -> Result<(), PartFeatureProgramRecipeError> {
    if recipe.version < 5
        && let Some(feature) = recipe.features.iter().find(|feature| !feature.visible)
    {
        return Err(PartFeatureProgramRecipeError::LegacyVisibility(feature.id));
    }
    Ok(())
}

fn validate_shown_name_version(
    recipe: &PartFeatureProgramRecipe,
) -> Result<(), PartFeatureProgramRecipeError> {
    let mut features = recipe.features.iter();
    let named = features.find(|feature| feature.shows_name);
    let too_old = named.filter(|_| recipe.version < SHOWN_NAME_VERSION);
    too_old.map_or(Ok(()), |feature| {
        Err(PartFeatureProgramRecipeError::LegacyDefinition {
            feature: feature.id,
            minimum: SHOWN_NAME_VERSION,
        })
    })
}

fn validate_ownership_version(
    recipe: &PartFeatureProgramRecipe,
) -> Result<(), PartFeatureProgramRecipeError> {
    if recipe.version < 7
        && let Some(feature) = recipe
            .features
            .iter()
            .find(|feature| !feature.owned_scalars.is_empty())
    {
        return Err(PartFeatureProgramRecipeError::LegacyDefinition {
            feature: feature.id,
            minimum: 7,
        });
    }
    Ok(())
}

fn validate_display_version(
    recipe: &PartFeatureProgramRecipe,
) -> Result<(), PartFeatureProgramRecipeError> {
    let minimum = |feature: &WorkPlaneFeatureRecipe| display_version(&feature.plane_display);
    let mut features = recipe.features.iter();
    let newer = features.find(|feature| recipe.version < minimum(feature));
    newer.map_or(Ok(()), |feature| {
        Err(PartFeatureProgramRecipeError::LegacyDefinition {
            feature: feature.id,
            minimum: minimum(feature),
        })
    })
}

/// The first version that can have these settings; a grounded plane has a place since 101.
fn display_version(settings: &WorkPlaneDisplaySettings) -> u32 {
    if settings.holds_frame() {
        return 101;
    }
    if settings.is_default() { 1 } else { 9 }
}

fn plane_metadata_version(features: &[WorkPlaneFeatureRecipe]) -> u32 {
    let display = features.iter().map(|it| display_version(&it.plane_display));
    let display = display.max().unwrap_or(1);
    if display > 1 {
        return display;
    }
    if features.iter().any(|feature| feature.normal_flipped) {
        return 8;
    }
    1
}
