// SPDX-License-Identifier: GPL-2.0-only
//! Associative and nonassociative planar circular sketch patterns.
#[path = "circular_pattern_boundary.rs"]
mod boundary;
pub use boundary::SketchPatternBoundary;
#[cfg(test)]
pub(crate) use boundary::{SketchPatternBoundaryMode, SketchPatternBoundaryRegion};
use boundary::{rotate_point, rotate_vector};

use super::{
    Sketch2D, SketchCopyError, SketchEllipse2D, SketchEntityId, SketchError, SketchRecipe,
    geometry::require_position,
};
use crate::identity::RecipeIdError;
use std::collections::BTreeSet;

/// The version that added the patterns; a later version can always read them.
const CIRCULAR_PATTERN_RECIPE_VERSION: u32 = 24;

fn default_fitted() -> bool {
    true
}

fn invalid_circular_seed(seed: SketchEntityId) -> SketchCopyError {
    SketchCopyError::Sketch(SketchError::Definition(format!(
        "circular pattern seed {seed:?}: expected a point, line, circle, arc, or ellipse"
    )))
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
        let mut members = Vec::new();
        for (index, theta) in definition.occurrence_angles() {
            if !definition.is_skipped(&snapshot, index, theta) {
                let entities = self.copy_circular_occurrence(definition, theta, reserve_id)?;
                members.push(SketchCircularPatternMember { index, entities });
            }
        }
        Ok(members)
    }

    fn copy_circular_occurrence(
        &mut self,
        definition: &SketchCircularPatternDefinition,
        theta: f64,
        reserve_id: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<Vec<SketchEntityId>, SketchCopyError> {
        definition
            .seed
            .iter()
            .map(|&seed_id| self.copy_entity_rotated(seed_id, definition.center, theta, reserve_id))
            .collect()
    }

    fn copy_entity_rotated(
        &mut self,
        seed: SketchEntityId,
        center: [f64; 2],
        theta: f64,
        reserve_id: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<SketchEntityId, SketchCopyError> {
        if self.point(seed).is_ok() {
            return self.add_rotated_point(seed, center, theta, reserve_id);
        }
        let is_construction = self.is_explicit_construction(seed).is_ok_and(|flag| flag);
        let copied = self.copy_curve_rotated(seed, center, theta, reserve_id)?;
        if is_construction {
            self.set_curve_construction(&[copied], true)
                .map_err(SketchCopyError::Sketch)?;
        }
        Ok(copied)
    }

    fn copy_curve_rotated(
        &mut self,
        seed: SketchEntityId,
        center: [f64; 2],
        theta: f64,
        reserve_id: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<SketchEntityId, SketchCopyError> {
        if self.line(seed).is_ok() {
            return self.copy_line_rotated(seed, center, theta, reserve_id);
        }
        if self.circle(seed).is_ok() {
            return self.copy_circle_rotated(seed, center, theta, reserve_id);
        }
        self.copy_arc_or_ellipse_rotated(seed, center, theta, reserve_id)
    }

    fn copy_arc_or_ellipse_rotated(
        &mut self,
        seed: SketchEntityId,
        center: [f64; 2],
        theta: f64,
        reserve_id: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<SketchEntityId, SketchCopyError> {
        if self.arc(seed).is_ok() {
            return self.copy_arc_rotated(seed, center, theta, reserve_id);
        }
        if self.ellipse(seed).is_ok() {
            return self.copy_ellipse_rotated(seed, center, theta, reserve_id);
        }
        Err(invalid_circular_seed(seed))
    }

    fn add_rotated_point(
        &mut self,
        source: SketchEntityId,
        center: [f64; 2],
        theta: f64,
        reserve_id: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<SketchEntityId, SketchCopyError> {
        let pos = self
            .point(source)
            .map_err(SketchCopyError::Sketch)?
            .position;
        let id = reserve_id().map_err(SketchCopyError::Identity)?;
        self.add_point(id, rotate_point(pos, center, theta))
            .map_err(SketchCopyError::Sketch)?;
        Ok(id)
    }

    fn copy_line_rotated(
        &mut self,
        seed: SketchEntityId,
        center: [f64; 2],
        theta: f64,
        reserve_id: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<SketchEntityId, SketchCopyError> {
        let [e0, e1] = self.line(seed).map_err(SketchCopyError::Sketch)?.endpoints;
        let id0 = self.add_rotated_point(e0, center, theta, reserve_id)?;
        let id1 = self.add_rotated_point(e1, center, theta, reserve_id)?;
        let line_id = reserve_id().map_err(SketchCopyError::Identity)?;
        self.add_line(line_id, [id0, id1])
            .map_err(SketchCopyError::Sketch)?;
        Ok(line_id)
    }

    fn copy_circle_rotated(
        &mut self,
        seed: SketchEntityId,
        center: [f64; 2],
        theta: f64,
        reserve_id: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<SketchEntityId, SketchCopyError> {
        let circle = *self.circle(seed).map_err(SketchCopyError::Sketch)?;
        let cid = self.add_rotated_point(circle.center, center, theta, reserve_id)?;
        let circle_id = reserve_id().map_err(SketchCopyError::Identity)?;
        self.add_circle(circle_id, cid, circle.radius)
            .map_err(SketchCopyError::Sketch)?;
        Ok(circle_id)
    }

    fn copy_arc_rotated(
        &mut self,
        seed: SketchEntityId,
        center: [f64; 2],
        theta: f64,
        reserve_id: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<SketchEntityId, SketchCopyError> {
        let arc = *self.arc(seed).map_err(SketchCopyError::Sketch)?;
        let cid = self.add_rotated_point(arc.center, center, theta, reserve_id)?;
        let sid = self.add_rotated_point(arc.start, center, theta, reserve_id)?;
        let eid = self.add_rotated_point(arc.end, center, theta, reserve_id)?;
        let arc_id = reserve_id().map_err(SketchCopyError::Identity)?;
        self.add_arc(arc_id, cid, [sid, eid], arc.counter_clockwise)
            .map_err(SketchCopyError::Sketch)?;
        Ok(arc_id)
    }

    fn copy_ellipse_rotated(
        &mut self,
        seed: SketchEntityId,
        center: [f64; 2],
        theta: f64,
        reserve_id: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<SketchEntityId, SketchCopyError> {
        let e = self.ellipse(seed).map_err(SketchCopyError::Sketch)?;
        let (radii, axis, src) = (e.radii(), rotate_vector(e.major_axis(), theta), e.center());
        let cid = self.add_rotated_point(src, center, theta, reserve_id)?;
        let eid = reserve_id().map_err(SketchCopyError::Identity)?;
        let copy = SketchEllipse2D::new(eid, cid, axis, radii).map_err(SketchCopyError::Sketch)?;
        self.add_ellipse(copy).map_err(SketchCopyError::Sketch)?;
        Ok(eid)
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
