// SPDX-License-Identifier: GPL-2.0-only
//! Typed Part Simplify creation and editing through the certified part replay owner (#3918).
use oblikovati_api::Error;
use oblikovati_model::{
    feature::{
        FeatureId,
        simplify::{
            SimplifyBodyMode, SimplifyDefinition, SimplifyEnvelopeMode, SimplifyEnvelopeType,
            SimplifyFeatureRemoval, SimplifyPreset, SimplifyRecipe, SimplifyRemovalMode,
        },
    },
    history::{DocumentSnapshot, RecipeReservations},
};

/// Typed desktop/automation inputs for creating or editing a Part Simplify feature.
#[derive(Clone, Debug, PartialEq)]
pub struct SimplifyInputs {
    pub preset: SimplifyPreset,
    pub body_mode: SimplifyBodyMode,
    pub selected_bodies: Vec<Vec<u8>>,
    pub exclude_by_size: bool,
    pub max_diagonal_cm: f64,
    pub envelope_mode: SimplifyEnvelopeMode,
    pub envelope_type: SimplifyEnvelopeType,
    pub envelope_bodies: Vec<Vec<u8>>,
    pub remove_holes: SimplifyFeatureRemoval,
    pub remove_fillets: SimplifyFeatureRemoval,
    pub remove_chamfers: SimplifyFeatureRemoval,
    pub remove_pockets: SimplifyFeatureRemoval,
    pub remove_embosses: SimplifyFeatureRemoval,
    pub remove_tunnels: SimplifyRemovalMode,
    pub fill_internal_voids: bool,
    pub remove_internal_bodies: bool,
}

/// A validated Simplify recipe shared by preview and commit.
#[derive(Clone)]
pub struct PreparedSimplify {
    name: String,
    definition: SimplifyDefinition,
}

impl PreparedSimplify {
    /// Inspect the generated feature name (`Simplify1`, `Simplify2`, ...).
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Inspect the validated Simplify definition; example: `prepared.definition()`.
    pub fn definition(&self) -> &SimplifyDefinition {
        &self.definition
    }

    /// Add the prepared Simplify recipe to a private candidate or transaction.
    pub fn create(
        self,
        snapshot: &mut DocumentSnapshot,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, Error> {
        snapshot
            .create_simplify(&self.name, self.definition, ids)
            .map_err(|cause| Error(cause.to_string()))
    }
}

/// Build a validated Simplify definition from desktop/automation inputs.
/// Example: `build_simplify_definition(&inputs)?`.
pub fn build_simplify_definition(inputs: &SimplifyInputs) -> Result<SimplifyDefinition, Error> {
    let recipe = SimplifyRecipe {
        version: 1,
        preset: inputs.preset,
        body_mode: inputs.body_mode,
        selected_bodies: inputs.selected_bodies.clone(),
        exclude_by_size: inputs.exclude_by_size,
        max_diagonal_cm: inputs.max_diagonal_cm,
        envelope_mode: inputs.envelope_mode,
        envelope_type: inputs.envelope_type,
        envelope_bodies: inputs.envelope_bodies.clone(),
        remove_holes: inputs.remove_holes,
        remove_fillets: inputs.remove_fillets,
        remove_chamfers: inputs.remove_chamfers,
        remove_pockets: inputs.remove_pockets,
        remove_embosses: inputs.remove_embosses,
        remove_tunnels: inputs.remove_tunnels,
        fill_internal_voids: inputs.fill_internal_voids,
        remove_internal_bodies: inputs.remove_internal_bodies,
    };
    SimplifyDefinition::from_recipe(recipe).map_err(Error)
}

/// Prepare a new Simplify feature (`Simplify1`, `Simplify2`, ...) without mutating the document.
/// Example: `prepare_simplify_definition(snapshot, &inputs)?`.
pub fn prepare_simplify_definition(
    snapshot: &DocumentSnapshot,
    inputs: &SimplifyInputs,
) -> Result<PreparedSimplify, Error> {
    let definition = build_simplify_definition(inputs)?;
    Ok(PreparedSimplify {
        name: crate::fillet::next_name(snapshot, "Simplify")?,
        definition,
    })
}

/// Replace an existing Simplify feature's definition inside a transaction/preview candidate.
/// Example: `replace_simplify(candidate, id, definition)?`.
pub fn replace_simplify(
    snapshot: &mut DocumentSnapshot,
    id: FeatureId,
    definition: SimplifyDefinition,
) -> Result<(), Error> {
    snapshot
        .edit_simplify(id, definition)
        .map_err(|cause| Error(cause.to_string()))
}
