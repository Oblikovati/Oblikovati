// SPDX-License-Identifier: GPL-2.0-only
//! Typed Part Pattern Sketch Driven Pattern creation and editing through the certified part replay owner (#3918).
use oblikovati_api::Error;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    feature::{
        FeatureId,
        sketch_driven_pattern::{
            SketchDrivenPatternBasePoint, SketchDrivenPatternComputeMethod,
            SketchDrivenPatternDefinition, SketchDrivenPatternOrientation,
            SketchDrivenPatternRecipe,
        },
    },
    history::{DocumentSnapshot, RecipeReservations},
    sketch::SketchEntityId,
};

/// Typed desktop/automation inputs for creating or editing a Sketch Driven Pattern feature.
#[derive(Clone, Debug, PartialEq)]
pub struct SketchDrivenPatternInputs {
    pub sources: Vec<FeatureId>,
    pub point_sketch: DocumentSketchId,
    pub points: Vec<SketchEntityId>,
    pub orientation: SketchDrivenPatternOrientation,
    pub reference_face: Option<Vec<u8>>,
    pub base_point: Option<SketchDrivenPatternBasePoint>,
    pub target_body: Option<Vec<u8>>,
    pub compute_method: SketchDrivenPatternComputeMethod,
}

/// A validated Sketch Driven Pattern recipe shared by preview and commit.
#[derive(Clone)]
pub struct PreparedSketchDrivenPattern {
    name: String,
    definition: SketchDrivenPatternDefinition,
}

impl PreparedSketchDrivenPattern {
    /// Inspect the generated feature name (`Sketch Driven Pattern1`, ...).
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Inspect the validated definition; example: `prepared.definition()`.
    pub fn definition(&self) -> &SketchDrivenPatternDefinition {
        &self.definition
    }

    /// Add the prepared recipe to a private candidate; example: `prepared.create(candidate, ids)?`.
    pub fn create(
        self,
        snapshot: &mut DocumentSnapshot,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, Error> {
        snapshot
            .create_sketch_driven_pattern(&self.name, self.definition, ids)
            .map_err(|cause| Error(cause.to_string()))
    }
}

/// Build a validated Sketch Driven Pattern definition from desktop/automation inputs.
pub fn build_sketch_driven_pattern_definition(
    inputs: &SketchDrivenPatternInputs,
) -> Result<SketchDrivenPatternDefinition, Error> {
    let recipe = SketchDrivenPatternRecipe {
        sources: inputs.sources.clone(),
        point_sketch: inputs.point_sketch,
        points: inputs.points.clone(),
        orientation: inputs.orientation,
        reference_face: inputs.reference_face.clone(),
        base_point: inputs.base_point.clone(),
        target_body: inputs.target_body.clone(),
        compute_method: inputs.compute_method,
    };
    SketchDrivenPatternDefinition::new(recipe).map_err(Error)
}

/// Prepare a new Sketch Driven Pattern feature without mutating the document.
pub fn prepare_sketch_driven_pattern_definition(
    snapshot: &DocumentSnapshot,
    inputs: &SketchDrivenPatternInputs,
) -> Result<PreparedSketchDrivenPattern, Error> {
    let definition = build_sketch_driven_pattern_definition(inputs)?;
    Ok(PreparedSketchDrivenPattern {
        name: crate::fillet::next_name(snapshot, "Sketch Driven Pattern")?,
        definition,
    })
}

/// Replace an existing Sketch Driven Pattern feature's definition inside a transaction/preview candidate.
pub fn replace_sketch_driven_pattern(
    snapshot: &mut DocumentSnapshot,
    id: FeatureId,
    definition: SketchDrivenPatternDefinition,
) -> Result<(), Error> {
    snapshot
        .replace_sketch_driven_pattern(id, definition)
        .map_err(|cause| Error(cause.to_string()))
}
