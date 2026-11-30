// SPDX-License-Identifier: GPL-2.0-only
//! Typed Sculpt creation and editing through the certified part replay owner (#3918).
use oblikovati_api::Error;
use oblikovati_model::{
    feature::{
        FeatureId,
        sculpt::{SculptDefinition, SculptOperation, SculptRecipe, SculptSurfaceSelection},
    },
    history::{DocumentSnapshot, RecipeReservations},
};

/// Typed desktop/automation inputs for creating or editing a Sculpt feature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SculptFeatureInputs {
    pub operation: SculptOperation,
    pub surfaces: Vec<SculptSurfaceSelection>,
    pub target_solid: Option<Vec<u8>>,
}

/// A validated Sculpt recipe shared by preview and commit.
#[derive(Clone)]
pub struct PreparedSculpt {
    name: String,
    definition: SculptDefinition,
}

impl PreparedSculpt {
    /// Inspect the validated Sculpt definition; example: `prepared.definition()`.
    pub fn definition(&self) -> &SculptDefinition {
        &self.definition
    }

    /// Add the prepared Sculpt recipe to a private candidate; example: `prepared.create(candidate, ids)?`.
    pub fn create(
        self,
        snapshot: &mut DocumentSnapshot,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, Error> {
        snapshot
            .create_sculpt(&self.name, self.definition, ids)
            .map_err(|cause| Error(cause.to_string()))
    }
}

/// Build a validated Sculpt definition from desktop/automation inputs.
/// Example: `build_sculpt_definition(&inputs)?`.
pub fn build_sculpt_definition(inputs: &SculptFeatureInputs) -> Result<SculptDefinition, Error> {
    let recipe = SculptRecipe {
        version: 1,
        operation: inputs.operation,
        surfaces: inputs.surfaces.clone(),
        target_solid: if inputs.operation.requires_solid() {
            inputs.target_solid.clone()
        } else {
            None
        },
    };
    SculptDefinition::from_recipe(recipe).map_err(Error)
}

/// Prepare a new Sculpt feature (`Sculpt1`, `Sculpt2`, ...) without mutating the document.
/// Example: `prepare_sculpt_definition(snapshot, &inputs)?`.
pub fn prepare_sculpt_definition(
    snapshot: &DocumentSnapshot,
    inputs: &SculptFeatureInputs,
) -> Result<PreparedSculpt, Error> {
    let definition = build_sculpt_definition(inputs)?;
    Ok(PreparedSculpt {
        name: crate::fillet::next_name(snapshot, "Sculpt")?,
        definition,
    })
}

/// Replace an existing Sculpt feature's definition inside a transaction/preview candidate.
/// Example: `replace_sculpt(candidate, id, definition)?`.
pub fn replace_sculpt(
    snapshot: &mut DocumentSnapshot,
    id: FeatureId,
    definition: SculptDefinition,
) -> Result<(), Error> {
    snapshot
        .edit_sculpt(id, definition)
        .map_err(|cause| Error(cause.to_string()))
}
