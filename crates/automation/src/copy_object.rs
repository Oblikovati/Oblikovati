// SPDX-License-Identifier: GPL-2.0-only
//! Typed Part Modify Copy Object creation and editing through the certified part replay owner (#3918).
use oblikovati_api::Error;
use oblikovati_model::{
    feature::{
        FeatureId,
        copy_object::{CopyObjectDefinition, CopyObjectMethod, CopyObjectOutput, CopyObjectRecipe},
    },
    history::{DocumentSnapshot, RecipeReservations},
};

/// Typed desktop/automation inputs for creating or redefining a Part Modify Copy Object feature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CopyObjectInputs {
    pub source_bodies: Vec<Vec<u8>>,
    pub method: CopyObjectMethod,
    pub output: CopyObjectOutput,
    pub existing_target: Option<Vec<u8>>,
    pub delete_original: bool,
}

/// A validated Copy Object recipe shared by preview and commit.
#[derive(Clone)]
pub struct PreparedCopyObject {
    name: String,
    definition: CopyObjectDefinition,
}

impl PreparedCopyObject {
    /// Inspect the generated feature name (`CopyObject1`, `Composite1`, ...).
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Inspect the validated Copy Object definition; example: `prepared.definition()`.
    pub fn definition(&self) -> &CopyObjectDefinition {
        &self.definition
    }

    /// Add the prepared Copy Object recipe to a private candidate or transaction.
    pub fn create(
        self,
        snapshot: &mut DocumentSnapshot,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, Error> {
        snapshot
            .create_copy_object(&self.name, self.definition, ids)
            .map_err(|cause| Error(cause.to_string()))
    }
}

/// Build a validated Copy Object definition from desktop/automation inputs.
/// Example: `build_copy_object_definition(&inputs)?`.
pub fn build_copy_object_definition(
    inputs: &CopyObjectInputs,
) -> Result<CopyObjectDefinition, Error> {
    let recipe = CopyObjectRecipe {
        version: 1,
        source_bodies: inputs.source_bodies.clone(),
        method: inputs.method,
        output: inputs.output,
        existing_target: inputs.existing_target.clone(),
        delete_original: inputs.delete_original,
    };
    CopyObjectDefinition::from_recipe(recipe).map_err(Error)
}

/// Prepare a new Copy Object feature (`Composite1`, `CopyObject1`, ...) without mutating the document.
/// Example: `prepare_copy_object_definition(snapshot, &inputs)?`.
pub fn prepare_copy_object_definition(
    snapshot: &DocumentSnapshot,
    inputs: &CopyObjectInputs,
) -> Result<PreparedCopyObject, Error> {
    let definition = build_copy_object_definition(inputs)?;
    let prefix = match inputs.method {
        CopyObjectMethod::CreateObject => inputs.output.feature_prefix(),
        CopyObjectMethod::JoinExisting => "CopyObject",
    };
    Ok(PreparedCopyObject {
        name: crate::fillet::next_name(snapshot, prefix)?,
        definition,
    })
}

/// Replace an existing Copy Object feature's definition inside a transaction/preview candidate.
/// Example: `replace_copy_object(candidate, id, definition)?`.
pub fn replace_copy_object(
    snapshot: &mut DocumentSnapshot,
    id: FeatureId,
    definition: CopyObjectDefinition,
) -> Result<(), Error> {
    snapshot
        .edit_copy_object(id, definition)
        .map_err(|cause| Error(cause.to_string()))
}
