// SPDX-License-Identifier: GPL-2.0-only
//! Associative and nonassociative planar circular sketch patterns.
#[path = "circular_pattern_boundary.rs"]
mod boundary;
pub use boundary::SketchPatternBoundary;
pub(crate) use boundary::rotate_point;
pub use boundary::{SketchPatternBoundaryMode, SketchPatternBoundaryRegion};

use super::{
    Sketch2D, SketchCopyError, SketchEntityId, SketchError, SketchRecipe, SketchSelectionTransform,
    geometry::require_position, selection_copy::SketchCopyReport,
};
use crate::identity::RecipeIdError;
use std::collections::BTreeSet;

/// The version that added the patterns; a later version can always read them.
const CIRCULAR_PATTERN_RECIPE_VERSION: u32 = 24;

fn default_fitted() -> bool {
    true
}

/// Authored settings for a planar circular sketch pattern.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchCircularPatternDefinition {
    pub seed: Vec<SketchEntityId>,
    pub center: [f64; 2],
    pub count: u32,
    pub sweep_radians: f64,
    pub suppressed: BTreeSet<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count_value: Option<f64>,
    #[serde(default = "default_fitted")]
    pub fitted: bool,
    #[serde(default)]
    pub reverse: bool,
    #[serde(default)]
    pub symmetric: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boundary: Option<SketchPatternBoundary>,
}

impl SketchCircularPatternDefinition {
    /// Effective integer occurrence count (including the seed at index 0).
    pub fn effective_count(&self) -> u32 {
        match self.count_value {
            Some(v) if v.is_finite() && v >= 1.0 => v.floor() as u32,
            _ => self.count,
        }
    }

    /// Display count value (retaining fractional authoring input such as `2.5`).
    pub fn display_count(&self) -> f64 {
        self.count_value.unwrap_or_else(|| f64::from(self.count))
    }

    /// Compute `(index, theta_radians)` for each generated occurrence `1..effective_count()`.
    pub fn occurrence_angles(&self) -> Vec<(u32, f64)> {
        let n = self.effective_count();
        if n <= 1 {
            return Vec::new();
        }
        let sign = self.sweep_sign();
        let step = self.occurrence_step(n);
        (1..n)
            .map(|index| (index, self.occurrence_theta(index, sign, step)))
            .collect()
    }

    fn sweep_sign(&self) -> f64 {
        let base = if self.sweep_radians < 0.0 { -1.0 } else { 1.0 };
        if self.reverse { -base } else { base }
    }

    fn occurrence_step(&self, n: u32) -> f64 {
        let sweep = self.sweep_radians.abs();
        if !self.fitted {
            return sweep;
        }
        let full_circle =
            (sweep - std::f64::consts::TAU).abs() < crate::tolerances::GEOMETRIC_COINCIDENCE_TOL;
        let divisor = if full_circle && !self.symmetric {
            n
        } else {
            n - 1
        };
        sweep / f64::from(divisor)
    }

    fn occurrence_theta(&self, index: u32, sign: f64, step: f64) -> f64 {
        if !self.symmetric {
            return sign * step * f64::from(index);
        }
        let k = f64::from(index.div_ceil(2));
        let side = if index % 2 == 1 { sign } else { -sign };
        side * step * k
    }

    /// The middle of the geometry that the pattern copies.
    pub(crate) fn seed_center(&self, sketch: &Sketch2D) -> Option<[f64; 2]> {
        boundary::seed_centroid(sketch, &self.seed)
    }

    /// Return whether an occurrence at `(index, theta)` is excluded by the boundary rule.
    pub fn is_boundary_excluded(&self, sketch: &Sketch2D, theta: f64) -> bool {
        let Some(boundary) = &self.boundary else {
            return false;
        };
        !boundary.includes_occurrence(sketch, &self.seed, self.center, theta)
    }

    /// Return whether occurrence `index` at `theta` is skipped (suppressed or boundary-excluded).
    pub fn is_skipped(&self, sketch: &Sketch2D, index: u32, theta: f64) -> bool {
        self.suppressed.contains(&index) || self.is_boundary_excluded(sketch, theta)
    }

    /// The copies that the pattern makes, or the ones that it leaves out, each with its turn.
    fn occurrences(
        &self,
        sketch: &Sketch2D,
        skipped: bool,
    ) -> Vec<(u32, SketchSelectionTransform)> {
        let angles = self.occurrence_angles().into_iter();
        let wanted =
            angles.filter(|(index, turn)| self.is_skipped(sketch, *index, *turn) == skipped);
        let center = self.center;
        wanted
            .map(|(index, radians)| (index, SketchSelectionTransform::Rotate { center, radians }))
            .collect()
    }

    fn validate(&self) -> Result<(), SketchCopyError> {
        require_position(self.center).map_err(SketchCopyError::Sketch)?;
        if self.seed.is_empty() {
            return Err(SketchCopyError::Sketch(SketchError::Definition(
                "circular pattern seed []: expected at least one entity".into(),
            )));
        }
        self.validate_count_and_sweep()
    }

    fn validate_count_and_sweep(&self) -> Result<(), SketchCopyError> {
        let count_f = self.display_count();
        if !count_f.is_finite() || count_f < 1.0 || self.effective_count() < 1 {
            return Err(SketchCopyError::Sketch(SketchError::Definition(format!(
                "circular pattern count {count_f}: expected at least 1 instance"
            ))));
        }
        if !self.sweep_radians.is_finite() {
            return Err(SketchCopyError::Sketch(SketchError::Definition(format!(
                "circular pattern sweep {}: expected a finite angle",
                self.sweep_radians
            ))));
        }
        Ok(())
    }
}

/// One occurrence of a circular sketch pattern and its copied entities.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchCircularPatternMember {
    pub index: u32,
    pub entities: Vec<SketchEntityId>,
}

/// A stable owner for a circular sketch pattern and its generated members.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchCircularPattern {
    pub id: SketchEntityId,
    pub definition: SketchCircularPatternDefinition,
    pub members: Vec<SketchCircularPatternMember>,
}

impl Sketch2D {
    /// Inspect recorded circular patterns in authored order; example: `sketch.circular_patterns()`.
    pub fn circular_patterns(&self) -> &[SketchCircularPattern] {
        &self.circular_patterns
    }

    /// Create an associative circular sketch pattern around `definition.center` and record its members.
    pub fn add_circular_pattern(
        &mut self,
        id: SketchEntityId,
        definition: SketchCircularPatternDefinition,
        reserve_id: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<SketchCircularPattern, SketchCopyError> {
        self.require_new_entity(id)
            .map_err(SketchCopyError::Sketch)?;
        definition.validate()?;
        let mut candidate = self.clone();
        let members = candidate.generate_circular_members(&definition, reserve_id)?;
        let pattern = SketchCircularPattern {
            id,
            definition,
            members,
        };
        candidate.circular_patterns.push(pattern.clone());
        *self = candidate;
        Ok(pattern)
    }

    /// Create independent rotated copies without recording an associative circular pattern entry.
    pub fn add_circular_pattern_nonassociative(
        &mut self,
        definition: &SketchCircularPatternDefinition,
        reserve_id: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<Vec<SketchCircularPatternMember>, SketchCopyError> {
        definition.validate()?;
        let mut candidate = self.clone();
        let members = candidate.generate_circular_members(definition, reserve_id)?;
        *self = candidate;
        Ok(members)
    }

    /// Edit an existing associative circular pattern (or convert it to nonassociative copies).
    pub fn edit_circular_pattern(
        &mut self,
        id: SketchEntityId,
        definition: SketchCircularPatternDefinition,
        associative: bool,
        reserve_id: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<Option<SketchCircularPattern>, SketchCopyError> {
        let position = self.find_circular_pattern_index(id)?;
        definition.validate()?;
        let mut candidate = self.clone();
        candidate.remove_circular_pattern_members(position)?;
        let members = candidate.generate_circular_members(&definition, reserve_id)?;
        let result = associative
            .then(|| candidate.insert_circular_pattern(position, id, definition, members));
        *self = candidate;
        Ok(result)
    }

    fn insert_circular_pattern(
        &mut self,
        position: usize,
        id: SketchEntityId,
        definition: SketchCircularPatternDefinition,
        members: Vec<SketchCircularPatternMember>,
    ) -> SketchCircularPattern {
        let pattern = SketchCircularPattern {
            id,
            definition,
            members,
        };
        self.circular_patterns.insert(position, pattern.clone());
        pattern
    }

    fn find_circular_pattern_index(&self, id: SketchEntityId) -> Result<usize, SketchCopyError> {
        self.circular_patterns
            .iter()
            .position(|pattern| pattern.id == id)
            .ok_or_else(|| {
                SketchCopyError::Sketch(SketchError::Definition(format!(
                    "circular pattern {id:?}: expected an existing pattern"
                )))
            })
    }

    fn remove_circular_pattern_members(&mut self, position: usize) -> Result<(), SketchCopyError> {
        let old = self.circular_patterns.remove(position);
        let old_entities: Vec<_> = old
            .members
            .iter()
            .flat_map(|member| member.entities.iter().copied())
            .collect();
        self.delete_entities(&old_entities)
            .map_err(SketchCopyError::Sketch)?;
        Ok(())
    }

    fn generate_circular_members(
        &mut self,
        definition: &SketchCircularPatternDefinition,
        reserve_id: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<Vec<SketchCircularPatternMember>, SketchCopyError> {
        let snapshot = self.clone();
        let placed = definition.occurrences(&snapshot, false);
        let turns: Vec<_> = placed.iter().map(|(_, turn)| *turn).collect();
        let copies =
            self.copy_transformed_selections(&snapshot, &definition.seed, &turns, reserve_id)?;
        let member =
            |((index, _), copy): (&(u32, _), SketchCopyReport)| SketchCircularPatternMember {
                index: *index,
                entities: copy.copies,
            };
        Ok(placed.iter().zip(copies).map(member).collect())
    }

    /// The copies that `definition` makes, alone in a new sketch, or the ones that it leaves out.
    /// Example: `let (copies, ids) = sketch.circular_occurrences(&definition, false)?;`.
    pub(crate) fn circular_occurrences(
        &self,
        definition: &SketchCircularPatternDefinition,
        skipped: bool,
    ) -> Result<(Sketch2D, Vec<SketchEntityId>), SketchCopyError> {
        definition.validate()?;
        let placed = definition.occurrences(self, skipped);
        let turns: Vec<_> = placed.into_iter().map(|(_, turn)| turn).collect();
        let (mut copies, mut last) = (Sketch2D::default(), 0);
        let mut reserve = || {
            last += 1;
            Ok(SketchEntityId(last))
        };
        let made =
            copies.copy_transformed_selections(self, &definition.seed, &turns, &mut reserve)?;
        let ids = made.into_iter().flat_map(|report| report.copies).collect();
        Ok((copies, ids))
    }

    /// The sketch before the pattern `id` was made.
    pub(crate) fn without_circular_pattern(
        &self,
        id: SketchEntityId,
    ) -> Result<Sketch2D, SketchCopyError> {
        let mut seeds = self.clone();
        let position = seeds.find_circular_pattern_index(id)?;
        seeds.remove_circular_pattern_members(position)?;
        Ok(seeds)
    }

    pub(super) fn capture_circular_patterns(&self, recipe: &mut SketchRecipe) {
        if self.circular_patterns.is_empty() {
            return;
        }
        self.capture_point_ownership_metadata(recipe);
        recipe.version = CIRCULAR_PATTERN_RECIPE_VERSION;
        recipe.circular_patterns = Some(self.circular_patterns.clone());
    }

    pub(super) fn restore_circular_patterns(
        &mut self,
        recipe: &SketchRecipe,
    ) -> Result<(), SketchError> {
        match (recipe.version, &recipe.circular_patterns) {
            (_, None) => Ok(()),
            (version, Some(_)) if version < CIRCULAR_PATTERN_RECIPE_VERSION => {
                Err(SketchError::Definition(format!(
                    "circular pattern recipe version {version}: expected version {CIRCULAR_PATTERN_RECIPE_VERSION}"
                )))
            }
            (_, Some(patterns)) => self.adopt_restored_circular_patterns(patterns),
        }
    }

    fn adopt_restored_circular_patterns(
        &mut self,
        patterns: &[SketchCircularPattern],
    ) -> Result<(), SketchError> {
        for pattern in patterns {
            self.require_new_entity(pattern.id)?;
            require_position(pattern.definition.center)?;
            self.circular_patterns.push(pattern.clone());
        }
        Ok(())
    }
}
