// SPDX-License-Identifier: GPL-2.0-only
//! Typed Part Pattern Circular Pattern creation and editing through the certified part replay owner (#3918).
use oblikovati_api::Error;
use oblikovati_model::{
    feature::{
        FeatureId,
        circular_pattern::{
            CircularPatternAxisRef, CircularPatternComputeMethod, CircularPatternDefinition,
            CircularPatternExtents, CircularPatternIrregularMember, CircularPatternOrientation,
            CircularPatternPointRef, CircularPatternRecipe, CircularPatternSpacing,
        },
        work_geometry::DatumAngle,
    },
    history::{DocumentSnapshot, RecipeReservations},
};
use std::collections::BTreeSet;

/// Typed desktop/automation inputs for creating or editing a Part Pattern Circular Pattern feature.
#[derive(Clone, Debug, PartialEq)]
pub struct CircularPatternInputs {
    pub sources: Vec<FeatureId>,
    pub count: u32,
    pub angle_radians: f64,
    pub origin: [f64; 3],
    pub direction: [f64; 3],
    pub axis_ref: Option<CircularPatternAxisRef>,
    pub mid_plane: bool,
    pub spacing: CircularPatternSpacing,
    pub suppressed: BTreeSet<u64>,
    pub orientation: CircularPatternOrientation,
    pub base_point: Option<CircularPatternPointRef>,
    pub irregular_members: Vec<CircularPatternIrregularMember>,
    pub compute_method: CircularPatternComputeMethod,
    pub extents: Option<CircularPatternExtents>,
}

/// A validated Circular Pattern recipe shared by preview and commit.
#[derive(Clone)]
pub struct PreparedCircularPattern {
    name: String,
    definition: CircularPatternDefinition,
}

impl PreparedCircularPattern {
    /// Inspect the generated feature name (`Circular Pattern1`, `Circular Pattern2`, ...).
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Inspect the validated Circular Pattern definition; example: `prepared.definition()`.
    pub fn definition(&self) -> &CircularPatternDefinition {
        &self.definition
    }

    /// Add the prepared Circular Pattern recipe to a private candidate; example: `prepared.create(candidate, ids)?`.
    pub fn create(
        self,
        snapshot: &mut DocumentSnapshot,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, Error> {
        snapshot
            .create_circular_feature_pattern(&self.name, self.definition, ids)
            .map_err(|cause| Error(cause.to_string()))
    }
}

/// Build a validated v2 Circular Pattern definition from desktop/automation inputs.
pub fn build_circular_pattern_definition(
    inputs: &CircularPatternInputs,
) -> Result<CircularPatternDefinition, Error> {
    let angle =
        DatumAngle::constant(inputs.angle_radians).map_err(|cause| Error(cause.to_string()))?;
    let recipe = CircularPatternRecipe {
        version: 2,
        sources: inputs.sources.clone(),
        count: inputs.count,
        angle,
        origin: inputs.origin,
        direction: inputs.direction,
        mid_plane: inputs.mid_plane,
        spacing: inputs.spacing,
        suppressed: inputs.suppressed.clone(),
        axis_ref: inputs.axis_ref,
        orientation: inputs.orientation,
        base_point: inputs.base_point,
        irregular_members: inputs.irregular_members.clone(),
        compute_method: inputs.compute_method,
        extents: inputs.extents.clone(),
    };
    CircularPatternDefinition::new(recipe).map_err(Error)
}

/// Prepare a new Circular Pattern feature (`Circular Pattern1`, ...) without mutating the document.
pub fn prepare_circular_pattern_definition(
    snapshot: &DocumentSnapshot,
    inputs: &CircularPatternInputs,
) -> Result<PreparedCircularPattern, Error> {
    let definition = build_circular_pattern_definition(inputs)?;
    Ok(PreparedCircularPattern {
        name: crate::fillet::next_name(snapshot, "Circular Pattern")?,
        definition,
    })
}

/// Replace an existing Circular Pattern feature's definition inside a transaction/preview candidate.
pub fn replace_circular_pattern(
    snapshot: &mut DocumentSnapshot,
    id: FeatureId,
    definition: CircularPatternDefinition,
) -> Result<(), Error> {
    snapshot
        .replace_circular_pattern(id, definition)
        .map_err(|cause| Error(cause.to_string()))
}
