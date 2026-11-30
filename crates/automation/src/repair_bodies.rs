// SPDX-License-Identifier: GPL-2.0-only
//! Typed Part Surface Repair Bodies creation and editing through the certified part replay owner (#3918).
use oblikovati_api::Error;
use oblikovati_model::{
    feature::{
        FeatureId,
        repair_bodies::{RepairBodiesDefinition, RepairBodiesRecipe, RepairBodyStatus},
    },
    history::{DocumentSnapshot, RecipeReservations},
};

/// Typed desktop/automation inputs for creating a `Repaired Geometry` feature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RepairBodiesInputs {
    pub source_body: Vec<u8>,
    pub source_name: String,
}

/// A validated Repair Bodies recipe shared by preview and commit.
#[derive(Clone)]
pub struct PreparedRepairBodies {
    name: String,
    definition: RepairBodiesDefinition,
}

impl PreparedRepairBodies {
    /// Inspect the generated feature name (`Repaired Geometry1`, `Repaired Geometry2`, ...).
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Inspect the validated Repair Bodies definition; example: `prepared.definition()`.
    pub fn definition(&self) -> &RepairBodiesDefinition {
        &self.definition
    }

    /// Add the prepared Repair Bodies recipe to a private candidate or transaction.
    pub fn create(
        self,
        snapshot: &mut DocumentSnapshot,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, Error> {
        snapshot
            .create_repair_bodies(&self.name, self.definition, ids)
            .map_err(|cause| Error(cause.to_string()))
    }
}

/// Build a validated Repair Bodies definition from desktop/automation inputs.
/// Example: `build_repair_bodies_definition(&inputs)?`.
pub fn build_repair_bodies_definition(
    inputs: &RepairBodiesInputs,
) -> Result<RepairBodiesDefinition, Error> {
    let recipe = RepairBodiesRecipe {
        version: 1,
        source_body: inputs.source_body.clone(),
        source_name: inputs.source_name.clone(),
        operations: Vec::new(),
        status: RepairBodyStatus::Unchecked,
    };
    RepairBodiesDefinition::from_recipe(recipe).map_err(Error)
}

/// Prepare a new Repair Bodies feature (`Repaired Geometry1`) without mutating the document.
/// Example: `prepare_repair_bodies_definition(snapshot, &inputs)?`.
pub fn prepare_repair_bodies_definition(
    snapshot: &DocumentSnapshot,
    inputs: &RepairBodiesInputs,
) -> Result<PreparedRepairBodies, Error> {
    let definition = build_repair_bodies_definition(inputs)?;
    Ok(PreparedRepairBodies {
        name: crate::fillet::next_name(snapshot, "Repaired Geometry")?,
        definition,
    })
}

/// Replace an existing Repair Bodies feature's definition inside a transaction/preview candidate.
/// Example: `replace_repair_bodies(candidate, id, definition)?`.
pub fn replace_repair_bodies(
    snapshot: &mut DocumentSnapshot,
    id: FeatureId,
    definition: RepairBodiesDefinition,
) -> Result<(), Error> {
    snapshot
        .replace_repair_bodies(id, definition)
        .map_err(|cause| Error(cause.to_string()))
}
