// SPDX-License-Identifier: GPL-2.0-only
//! Typed Part Modify Bend Part creation and editing through the certified part replay owner (#3918).
use oblikovati_api::Error;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    feature::{
        FeatureId,
        bend_part::{BendDirection, BendMethod, BendPartDefinition, BendPartRecipe, BendSide},
    },
    history::{DocumentSnapshot, RecipeReservations},
    sketch::SketchEntityId,
};

/// Typed desktop/automation inputs for creating or editing a Part Modify Bend Part feature.
#[derive(Clone, Debug, PartialEq)]
pub struct BendPartInputs {
    pub body: Vec<u8>,
    pub sketch: DocumentSketchId,
    pub line_entity: SketchEntityId,
    pub method: BendMethod,
    pub radius_cm: f64,
    pub angle_rad: f64,
    pub arc_length_cm: f64,
    pub side: BendSide,
    pub direction: BendDirection,
    pub bend_minimum: bool,
}

/// A validated Bend Part recipe shared by preview and commit.
#[derive(Clone)]
pub struct PreparedBendPart {
    name: String,
    definition: BendPartDefinition,
}

impl PreparedBendPart {
    /// Inspect the generated feature name (`Bend Part1`, `Bend Part2`, ...).
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Inspect the validated Bend Part definition; example: `prepared.definition()`.
    pub fn definition(&self) -> &BendPartDefinition {
        &self.definition
    }

    /// Add the prepared Bend Part recipe to a private candidate or transaction.
    pub fn create(
        self,
        snapshot: &mut DocumentSnapshot,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, Error> {
        snapshot
            .create_bend_part(&self.name, self.definition, ids)
            .map_err(|cause| Error(cause.to_string()))
    }
}

/// Build a validated Bend Part definition from desktop/automation inputs.
/// Example: `build_bend_part_definition(&inputs)?`.
pub fn build_bend_part_definition(inputs: &BendPartInputs) -> Result<BendPartDefinition, Error> {
    let recipe = BendPartRecipe {
        version: 1,
        body: inputs.body.clone(),
        sketch: inputs.sketch,
        line_entity: inputs.line_entity,
        method: inputs.method,
        radius_cm: inputs.radius_cm,
        angle_rad: inputs.angle_rad,
        arc_length_cm: inputs.arc_length_cm,
        side: inputs.side,
        direction: inputs.direction,
        bend_minimum: inputs.bend_minimum,
    };
    BendPartDefinition::from_recipe(recipe).map_err(Error)
}

/// Prepare a new Bend Part feature (`Bend Part1`, `Bend Part2`, ...) without mutating the document.
/// Example: `prepare_bend_part_definition(snapshot, &inputs)?`.
pub fn prepare_bend_part_definition(
    snapshot: &DocumentSnapshot,
    inputs: &BendPartInputs,
) -> Result<PreparedBendPart, Error> {
    let definition = build_bend_part_definition(inputs)?;
    Ok(PreparedBendPart {
        name: crate::fillet::next_name(snapshot, "Bend Part")?,
        definition,
    })
}

/// Replace an existing Bend Part feature's definition inside a transaction/preview candidate.
/// Example: `replace_bend_part(candidate, id, definition)?`.
pub fn replace_bend_part(
    snapshot: &mut DocumentSnapshot,
    id: FeatureId,
    definition: BendPartDefinition,
) -> Result<(), Error> {
    snapshot
        .edit_bend_part(id, definition)
        .map_err(|cause| Error(cause.to_string()))
}
