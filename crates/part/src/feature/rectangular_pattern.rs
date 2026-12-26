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
        let [sx, sy] = std::array::from_fn(|axis| {
            if self.0.mid_plane[axis] {
                i64::from(self.0.counts[axis] - 1) / 2
            } else {
                0
            }
        });
        let seed = sy as u64 * columns as u64 + sx as u64;
        let count = (columns as u64) * (rows as u64);
        let mut occurrences = Vec::new();
        occurrences
            .try_reserve_exact(usize::try_from(count - 1).map_err(|error| error.to_string())?)
            .map_err(|error| error.to_string())?;
        for y in 0..rows {
            for x in 0..columns {
                let index = y as u64 * columns as u64 + x as u64;
                if index == seed
                    || self
                        .0
                        .suppressed
                        .contains(&(index + u64::from(index < seed)))
                {
                    continue;
                }
                occurrences.push(self.occurrence([x - sx, y - sy])?);
            }
        }
        Ok(occurrences)
    }

    /// The distance (cm) of a cell from the seed along one direction. Example: `definition.distance_along(0, [1, 0])`.
    pub(crate) fn distance_along(&self, axis: usize, cell: [i64; 2]) -> f64 {
        crate::vec3::norm(self.axis_displacement(axis, cell))
    }

    fn axis_displacement(&self, axis: usize, offset: [i64; 2]) -> [f64; 3] {
        let step = self.0.steps[axis];
        if let Some(irregular) = self.0.options.irregular_distances[axis]
            .iter()
            .rev()
            .find(|row| row.members.contains(&offset))
            && let Some(unit) = options::normalize(step)
        {
            let sign = if offset[axis] < 0 { -1.0 } else { 1.0 };
            return std::array::from_fn(|i| unit[i] * sign * irregular.distance_cm);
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
    match recipe.version {
        1 => {
            if !recipe.options.is_default() {
                return Err("rectangular pattern recipe version 1: unexpected v2 options".into());
            }
        }
        2 => recipe.options.validate()?,
        other => {
            return Err(format!(
                "rectangular pattern recipe version {other}: expected version 1 or 2"
            ));
        }
    }
    super::extrusion_pattern::validate_sources(&recipe.sources)?;
    if recipe.counts.contains(&0) || recipe.suppressed.contains(&0) {
        return Err(
            "rectangular pattern: expected positive counts and suppression outside the seed".into(),
        );
    }
    for (count, step) in recipe.counts.into_iter().zip(recipe.steps) {
        if step.iter().any(|value| !value.is_finite()) || (count > 1 && step == [0.; 3]) {
            return Err(format!(
                "rectangular pattern count {count}, step {step:?}: expected a finite step and spacing for multiple occurrences"
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "rectangular_pattern_tests.rs"]
mod tests;
