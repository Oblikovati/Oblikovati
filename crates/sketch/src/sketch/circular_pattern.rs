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
        let sign = if self.sweep_radians < 0.0 {
            if self.reverse { 1.0 } else { -1.0 }
        } else if self.reverse {
            -1.0
        } else {
            1.0
        };
        let sweep = self.sweep_radians.abs();
        let full_circle =
            (sweep - std::f64::consts::TAU).abs() < crate::tolerances::GEOMETRIC_COINCIDENCE_TOL;
        let step = if self.fitted {
            if full_circle && !self.symmetric {
                sweep / f64::from(n)
            } else {
                sweep / f64::from(n - 1)
            }
        } else {
            sweep
        };
        let mut angles = Vec::with_capacity((n - 1) as usize);
        for index in 1..n {
            let theta = if self.symmetric {
                let k = f64::from(index.div_ceil(2));
                let side = if index % 2 == 1 { sign } else { -sign };
                side * step * k
            } else {
                sign * step * f64::from(index)
            };
            angles.push((index, theta));
        }
        angles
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
        let position = self
            .circular_patterns
            .iter()
            .position(|pattern| pattern.id == id)
            .ok_or_else(|| {
                SketchCopyError::Sketch(SketchError::Definition(format!(
                    "circular pattern {id:?}: expected an existing pattern"
                )))
            })?;
        definition.validate()?;
        let old = self.circular_patterns[position].clone();
        let mut candidate = self.clone();
        candidate.circular_patterns.remove(position);
        let old_entities: Vec<_> = old
            .members
            .iter()
            .flat_map(|member| member.entities.iter().copied())
            .collect();
        candidate
            .delete_entities(&old_entities)
            .map_err(SketchCopyError::Sketch)?;
        let members = candidate.generate_circular_members(&definition, reserve_id)?;
        let result = if associative {
            let pattern = SketchCircularPattern {
                id,
                definition,
                members,
            };
            candidate
                .circular_patterns
                .insert(position, pattern.clone());
            Some(pattern)
        } else {
            None
        };
        *self = candidate;
        Ok(result)
    }

    fn generate_circular_members(
        &mut self,
        definition: &SketchCircularPatternDefinition,
        reserve_id: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<Vec<SketchCircularPatternMember>, SketchCopyError> {
        let snapshot = self.clone();
        let mut members = Vec::new();
        for (index, theta) in definition.occurrence_angles() {
            if definition.is_skipped(&snapshot, index, theta) {
                continue;
            }
            let mut entities = Vec::with_capacity(definition.seed.len());
            for &seed_id in &definition.seed {
                let copied =
                    self.copy_entity_rotated(seed_id, definition.center, theta, reserve_id)?;
                entities.push(copied);
            }
            members.push(SketchCircularPatternMember { index, entities });
        }
        Ok(members)
    }

    fn copy_entity_rotated(
        &mut self,
        seed: SketchEntityId,
        center: [f64; 2],
        theta: f64,
        reserve_id: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<SketchEntityId, SketchCopyError> {
        let is_construction = self.is_explicit_construction(seed).is_ok_and(|flag| flag);
        let copied = if let Ok(line) = self.line(seed) {
            let p0 = rotate_point(
                self.point(line.endpoints[0])
                    .map_err(SketchCopyError::Sketch)?
                    .position,
                center,
                theta,
            );
            let p1 = rotate_point(
                self.point(line.endpoints[1])
                    .map_err(SketchCopyError::Sketch)?
                    .position,
                center,
                theta,
            );
            let id0 = reserve_id().map_err(SketchCopyError::Identity)?;
            let id1 = reserve_id().map_err(SketchCopyError::Identity)?;
            let line_id = reserve_id().map_err(SketchCopyError::Identity)?;
            self.add_point(id0, p0).map_err(SketchCopyError::Sketch)?;
            self.add_point(id1, p1).map_err(SketchCopyError::Sketch)?;
            self.add_line(line_id, [id0, id1])
                .map_err(SketchCopyError::Sketch)?;
            line_id
        } else if let Ok(circle) = self.circle(seed) {
            let radius = circle.radius;
            let c = rotate_point(
                self.point(circle.center)
                    .map_err(SketchCopyError::Sketch)?
                    .position,
                center,
                theta,
            );
            let cid = reserve_id().map_err(SketchCopyError::Identity)?;
            let circle_id = reserve_id().map_err(SketchCopyError::Identity)?;
            self.add_point(cid, c).map_err(SketchCopyError::Sketch)?;
            self.add_circle(circle_id, cid, radius)
                .map_err(SketchCopyError::Sketch)?;
            circle_id
        } else if let Ok(arc) = self.arc(seed) {
            let ccw = arc.counter_clockwise;
            let c = rotate_point(
                self.point(arc.center)
                    .map_err(SketchCopyError::Sketch)?
                    .position,
                center,
                theta,
            );
            let s = rotate_point(
                self.point(arc.start)
                    .map_err(SketchCopyError::Sketch)?
                    .position,
                center,
                theta,
            );
            let e = rotate_point(
                self.point(arc.end)
                    .map_err(SketchCopyError::Sketch)?
                    .position,
                center,
                theta,
            );
            let cid = reserve_id().map_err(SketchCopyError::Identity)?;
            let sid = reserve_id().map_err(SketchCopyError::Identity)?;
            let eid = reserve_id().map_err(SketchCopyError::Identity)?;
            let arc_id = reserve_id().map_err(SketchCopyError::Identity)?;
            self.add_point(cid, c).map_err(SketchCopyError::Sketch)?;
            self.add_point(sid, s).map_err(SketchCopyError::Sketch)?;
            self.add_point(eid, e).map_err(SketchCopyError::Sketch)?;
            self.add_arc(arc_id, cid, [sid, eid], ccw)
                .map_err(SketchCopyError::Sketch)?;
            arc_id
        } else if let Ok(ellipse) = self.ellipse(seed) {
            let radii = ellipse.radii();
            let axis = rotate_vector(ellipse.major_axis(), theta);
            let c = rotate_point(
                self.point(ellipse.center())
                    .map_err(SketchCopyError::Sketch)?
                    .position,
                center,
                theta,
            );
            let cid = reserve_id().map_err(SketchCopyError::Identity)?;
            let ellipse_id = reserve_id().map_err(SketchCopyError::Identity)?;
            self.add_point(cid, c).map_err(SketchCopyError::Sketch)?;
            self.add_ellipse(
                SketchEllipse2D::new(ellipse_id, cid, axis, radii)
                    .map_err(SketchCopyError::Sketch)?,
            )
            .map_err(SketchCopyError::Sketch)?;
            ellipse_id
        } else if let Ok(point) = self.point(seed) {
            let p = rotate_point(point.position, center, theta);
            let pid = reserve_id().map_err(SketchCopyError::Identity)?;
            self.add_point(pid, p).map_err(SketchCopyError::Sketch)?;
            return Ok(pid);
        } else {
            return Err(SketchCopyError::Sketch(SketchError::Definition(format!(
                "circular pattern seed {seed:?}: expected a point, line, circle, arc, or ellipse"
            ))));
        };
        if is_construction {
            self.set_curve_construction(&[copied], true)
                .map_err(SketchCopyError::Sketch)?;
        }
        Ok(copied)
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
            (_, Some(patterns)) => {
                for pattern in patterns {
                    self.require_new_entity(pattern.id)?;
                    require_position(pattern.definition.center)?;
                    self.circular_patterns.push(pattern.clone());
                }
                Ok(())
            }
        }
    }
}
