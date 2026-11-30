// SPDX-License-Identifier: GPL-2.0-only
//! Typed Rectangular Pattern creation and editing through the certified part replay owner (#3918).
use oblikovati_api::Error;
use oblikovati_model::{
    feature::{
        FeatureId,
        rectangular_pattern::{
            IrregularPatternDistance, PatternBoundaryOptions, PatternCreationMethod,
            PatternDirectionRef, PatternOrientation, PatternTargetMode, RectangularDistribution,
            RectangularPatternDefinition, RectangularPatternOptions, RectangularPatternRecipe,
        },
    },
    history::{DocumentSnapshot, RecipeReservations},
    quantity::Dimension,
};
use std::collections::BTreeSet;

/// One authored irregular-distance row before expression resolution.
#[derive(Clone, Debug, PartialEq)]
pub struct RectangularIrregularInput {
    pub members: Vec<[i64; 2]>,
    pub distance: String,
}

/// Typed desktop/automation inputs for creating or editing a Rectangular Pattern feature.
#[derive(Clone, Debug, PartialEq)]
pub struct RectangularPatternInputs {
    pub mode: PatternTargetMode,
    pub sources: Vec<FeatureId>,
    pub direction_axes: [Option<PatternDirectionRef>; 2],
    pub direction_vectors: [Option<[f64; 3]>; 2],
    pub direction_reversed: [bool; 2],
    pub counts: [u32; 2],
    pub distances: [String; 2],
    pub distribution: [RectangularDistribution; 2],
    pub mid_plane: [bool; 2],
    pub irregular: [Vec<RectangularIrregularInput>; 2],
    pub creation_method: PatternCreationMethod,
    pub orientation: PatternOrientation,
    pub boundary: Option<PatternBoundaryOptions>,
    pub suppressed: BTreeSet<u64>,
}

/// A validated Rectangular Pattern recipe shared by preview and commit.
#[derive(Clone)]
pub struct PreparedRectangularPattern {
    name: String,
    definition: RectangularPatternDefinition,
}

impl PreparedRectangularPattern {
    /// Inspect the generated feature name (`Rectangular Pattern1`, ...).
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Inspect the validated Rectangular Pattern definition; example: `prepared.definition()`.
    pub fn definition(&self) -> &RectangularPatternDefinition {
        &self.definition
    }

    /// Add the prepared Rectangular Pattern recipe to a private candidate.
    pub fn create(
        self,
        snapshot: &mut DocumentSnapshot,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, Error> {
        snapshot
            .create_rectangular_feature_pattern(&self.name, self.definition, ids)
            .map_err(|cause| Error(cause.to_string()))
    }
}

/// Parse a length expression against document parameters, returning centimeters.
pub fn parse_pattern_length_cm(
    snapshot: &DocumentSnapshot,
    text: &str,
    label: &str,
) -> Result<f64, Error> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err(Error(format!("{label}: expected a length expression")));
    }
    let quantity = snapshot
        .parameters
        .evaluate_scalar_expression(trimmed, Dimension::Length)
        .map_err(|cause| Error(format!("{label} {trimmed:?}: {cause}")))?;
    if !quantity.value.is_finite() {
        return Err(Error(format!(
            "{label} {trimmed:?}: expected a finite length"
        )));
    }
    Ok(quantity.value)
}

/// Build a validated Rectangular Pattern definition from desktop/automation inputs.
pub fn build_rectangular_pattern_definition(
    snapshot: &DocumentSnapshot,
    inputs: &RectangularPatternInputs,
) -> Result<RectangularPatternDefinition, Error> {
    if inputs.sources.is_empty() {
        return Err(Error(
            "rectangular pattern: select at least one feature or solid".into(),
        ));
    }
    let mut steps = [[0.0; 3]; 2];
    let mut irregular_distances = [Vec::new(), Vec::new()];
    for axis in 0..2 {
        let count = inputs.counts[axis];
        if count == 0 {
            return Err(Error(format!(
                "rectangular pattern direction {} count 0: expected at least 1",
                axis + 1
            )));
        }
        let unit = inputs.direction_vectors[axis]
            .or_else(|| inputs.direction_axes[axis].and_then(|dir| dir.unit_vector()));
        if count > 1 {
            let unit = unit.ok_or_else(|| {
                Error(format!(
                    "rectangular pattern direction {}: select a direction axis or edge",
                    axis + 1
                ))
            })?;
            let length = parse_pattern_length_cm(
                snapshot,
                &inputs.distances[axis],
                if axis == 0 {
                    "Direction A Distance"
                } else {
                    "Direction B Distance"
                },
            )?;
            if length <= 0.0 {
                return Err(Error(format!(
                    "Edit rectangular pattern failed: direction {} distance must be positive",
                    axis + 1
                )));
            }
            let sign = if inputs.direction_reversed[axis] {
                -1.0
            } else {
                1.0
            };
            steps[axis] = [
                unit[0] * sign * length,
                unit[1] * sign * length,
                unit[2] * sign * length,
            ];
        } else if let Some(unit) = unit
            && let Ok(length) =
                parse_pattern_length_cm(snapshot, &inputs.distances[axis], "Distance")
            && length > 0.0
        {
            let sign = if inputs.direction_reversed[axis] {
                -1.0
            } else {
                1.0
            };
            steps[axis] = [
                unit[0] * sign * length,
                unit[1] * sign * length,
                unit[2] * sign * length,
            ];
        }
        for row in &inputs.irregular[axis] {
            if row.members.is_empty() {
                continue;
            }
            let dist = parse_pattern_length_cm(snapshot, &row.distance, "Irregular Distance")?;
            if dist <= 0.0 {
                return Err(Error(
                    "Edit rectangular pattern failed: irregular distance must be positive".into(),
                ));
            }
            irregular_distances[axis].push(IrregularPatternDistance {
                members: row.members.clone(),
                distance_cm: dist,
            });
        }
    }
    let fitted = inputs
        .distribution
        .iter()
        .all(|dist| *dist == RectangularDistribution::Distance);
    let options = RectangularPatternOptions {
        pattern_mode: inputs.mode,
        direction_axes: inputs.direction_axes,
        direction_reversed: inputs.direction_reversed,
        distribution: inputs.distribution,
        irregular_distances,
        creation_method: inputs.creation_method,
        orientation: inputs.orientation,
        boundary: inputs.boundary.clone(),
    };
    let recipe = RectangularPatternRecipe {
        version: 2,
        sources: inputs.sources.clone(),
        counts: inputs.counts,
        steps,
        mid_plane: inputs.mid_plane,
        fitted,
        suppressed: inputs.suppressed.clone(),
        options,
    };
    RectangularPatternDefinition::from_parts(recipe).map_err(Error)
}

/// Prepare a new Rectangular Pattern feature (`Rectangular Pattern1`, ...) without mutating the document.
pub fn prepare_rectangular_pattern_definition(
    snapshot: &DocumentSnapshot,
    inputs: &RectangularPatternInputs,
) -> Result<PreparedRectangularPattern, Error> {
    let definition = build_rectangular_pattern_definition(snapshot, inputs)?;
    Ok(PreparedRectangularPattern {
        name: crate::fillet::next_name(snapshot, "Rectangular Pattern")?,
        definition,
    })
}

/// Replace an existing Rectangular Pattern feature's definition inside a transaction/preview candidate.
pub fn replace_rectangular_pattern(
    snapshot: &mut DocumentSnapshot,
    id: FeatureId,
    definition: RectangularPatternDefinition,
) -> Result<(), Error> {
    snapshot
        .edit_rectangular_feature_pattern(id, definition)
        .map_err(|cause| Error(cause.to_string()))
}
