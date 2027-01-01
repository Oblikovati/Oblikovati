// SPDX-License-Identifier: GPL-2.0-only
//! Authored feature grid whose occurrence identities survive replay (v1 + v2 #3918).
pub mod options;
pub use options::{
    IrregularPatternDistance, PatternBoundaryInclusion, PatternBoundaryOptions,
    PatternCreationMethod, PatternDirectionRef, PatternPointRef, PatternTargetMode,
    RectangularDistribution, RectangularPatternOptions,
};

use super::extrusion_pattern::ExtrusionPatternOccurrence;
use super::{FeatureId, FeatureReadFootprint, FeatureReadKey, move_body::ResolvedBodyMotion};
use crate::tolerances::GEOMETRIC_COINCIDENCE_TOL;
use std::collections::BTreeSet;

fn default_version() -> u32 {
    1
}

fn is_v1(version: &u32) -> bool {
    *version <= 1
}

/// Authored grid and source feature identities stored in the part.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RectangularPatternRecipe {
    #[serde(default = "default_version", skip_serializing_if = "is_v1")]
    pub version: u32,
    pub sources: Vec<FeatureId>,
    pub counts: [u32; 2],
    pub steps: [[f64; 3]; 2],
    pub mid_plane: [bool; 2],
    pub fitted: bool,
    pub suppressed: BTreeSet<u64>,
    #[serde(default, skip_serializing_if = "RectangularPatternOptions::is_default")]
    pub options: RectangularPatternOptions,
}

/// Validated grid recipe.
#[derive(Clone, Debug, PartialEq)]
pub struct RectangularPatternDefinition(RectangularPatternRecipe);

impl RectangularPatternDefinition {
    /// Validate a saved grid. Example: `RectangularPatternDefinition::new(recipe)?`.
    pub fn new(recipe: RectangularPatternRecipe) -> Result<Self, String> {
        validate_recipe(&recipe)?;
        Ok(Self(recipe))
    }

    /// Construct a validated v1/v2 definition, automatically promoting to v2 when options are set.
    /// Example: `RectangularPatternDefinition::from_parts(recipe)?`.
    pub fn from_parts(mut recipe: RectangularPatternRecipe) -> Result<Self, String> {
        recipe.version = if recipe.options.is_default() { 1 } else { 2 };
        Self::new(recipe)
    }

    /// Capture authored inputs. Example: `definition.recipe()`.
    pub fn recipe(&self) -> &RectangularPatternRecipe {
        &self.0
    }

    /// Compare authored identity including signed coordinate zero. Example: `left.same_recipe(right)`.
    pub fn same_recipe(&self, other: &Self) -> bool {
        self == other
            && self.0.steps.map(|step| step.map(f64::to_bits))
                == other.0.steps.map(|step| step.map(f64::to_bits))
    }

    /// Check dependencies on the source features and any work axes. Example: `definition.reads()`.
    pub fn reads(&self) -> FeatureReadFootprint {
        let mut keys: Vec<FeatureReadKey> = self
            .0
            .sources
            .iter()
            .copied()
            .map(FeatureReadKey::Feature)
            .collect();
        for axis in self.0.options.direction_axes.into_iter().flatten() {
            if let PatternDirectionRef::WorkAxis(id) = axis {
                keys.push(FeatureReadKey::Feature(id));
            }
        }
        FeatureReadFootprint::new(keys, false)
    }

    /// Compute the current translations in authored grid order. Example: `definition.occurrences()?`.
    pub fn occurrences(&self) -> Result<Vec<ExtrusionPatternOccurrence>, String> {
        let [columns, rows] = self.0.counts.map(i64::from);
        let [sx, sy] = self.seed_cell();
        let seed = sy as u64 * columns as u64 + sx as u64;
        let count = (columns as u64) * (rows as u64);
        let mut out = Vec::new();
        out.try_reserve_exact(usize::try_from(count - 1).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        for y in 0..rows {
            for x in 0..columns {
                if !self.is_skipped_cell(y as u64 * columns as u64 + x as u64, seed) {
                    out.push(self.occurrence([x - sx, y - sy])?);
                }
            }
        }
        Ok(out)
    }

    fn seed_cell(&self) -> [i64; 2] {
        std::array::from_fn(|axis| {
            if self.0.mid_plane[axis] {
                i64::from(self.0.counts[axis] - 1) / 2
            } else {
                0
            }
        })
    }

    fn is_skipped_cell(&self, index: u64, seed: u64) -> bool {
        index == seed
            || self
                .0
                .suppressed
                .contains(&(index + u64::from(index < seed)))
    }

    /// The distance (cm) of a cell from the seed along one direction. Example: `definition.distance_along(0, [1, 0])`.
    pub(crate) fn distance_along(&self, axis: usize, cell: [i64; 2]) -> f64 {
        crate::vec3::norm(self.axis_displacement(axis, cell))
    }

    fn axis_displacement(&self, axis: usize, offset: [i64; 2]) -> [f64; 3] {
        let step = self.0.steps[axis];
        if let Some(disp) = self.irregular_axis_displacement(axis, offset, step) {
            return disp;
        }
        let fitted = self.0.fitted
            || matches!(
                self.0.options.distribution[axis],
                RectangularDistribution::Distance | RectangularDistribution::CurveLength
            );
        let scale = if fitted && self.0.counts[axis] > 1 {
            offset[axis] as f64 / f64::from(self.0.counts[axis] - 1)
        } else {
            offset[axis] as f64
        };
        std::array::from_fn(|i| step[i] * scale)
    }

    fn irregular_axis_displacement(
        &self,
        axis: usize,
        offset: [i64; 2],
        step: [f64; 3],
    ) -> Option<[f64; 3]> {
        let row = self.0.options.irregular_distances[axis]
            .iter()
            .rev()
            .find(|r| r.members.contains(&offset))?;
        let unit = options::normalize(step)?;
        let sign = if offset[axis] < 0 { -1.0 } else { 1.0 };
        Some(std::array::from_fn(|i| unit[i] * sign * row.distance_cm))
    }

    fn occurrence(&self, offset: [i64; 2]) -> Result<ExtrusionPatternOccurrence, String> {
        let d0 = self.axis_displacement(0, offset);
        let d1 = self.axis_displacement(1, offset);
        let translation = std::array::from_fn(|i| d0[i] + d1[i]);
        if translation.iter().any(|value| !value.is_finite()) {
            return Err(format!(
                "rectangular pattern cell {offset:?}: expected a finite translation"
            ));
        }
        Ok(ExtrusionPatternOccurrence {
            offset,
            motion: ResolvedBodyMotion::Translation(translation),
        })
    }
}

fn validate_recipe(recipe: &RectangularPatternRecipe) -> Result<(), String> {
    validate_recipe_version(recipe)?;
    super::extrusion_pattern::validate_sources(&recipe.sources)?;
    if recipe.counts.contains(&0) || recipe.suppressed.contains(&0) {
        return Err(
            "rectangular pattern: expected positive counts and suppression outside the seed".into(),
        );
    }
    validate_steps(recipe)
}

/// The user can type a distance of zero, and only OK refuses it (rectangular-pattern-08).
fn validate_steps(recipe: &RectangularPatternRecipe) -> Result<(), String> {
    for (axis, (count, step)) in recipe.counts.into_iter().zip(recipe.steps).enumerate() {
        if step.iter().any(|v| !v.is_finite()) {
            return Err(format!(
                "rectangular pattern step {step:?}: expected finite numbers"
            ));
        }
        let length = crate::vec3::norm(step);
        if count > 1 && length < GEOMETRIC_COINCIDENCE_TOL {
            return Err(format!(
                "a distance between the occurrences. Edit rectangular pattern failed: spacing{} \
                 {length} cm",
                axis + 1
            ));
        }
    }
    Ok(())
}

fn validate_recipe_version(recipe: &RectangularPatternRecipe) -> Result<(), String> {
    match recipe.version {
        1 if !recipe.options.is_default() => {
            Err("rectangular pattern recipe version 1: unexpected v2 options".into())
        }
        1 => Ok(()),
        2 => recipe.options.validate(),
        other => Err(format!(
            "rectangular pattern recipe version {other}: expected version 1 or 2"
        )),
    }
}

#[cfg(test)]
#[path = "rectangular_pattern_tests.rs"]
mod tests;
