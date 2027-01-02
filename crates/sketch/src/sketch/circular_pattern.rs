// SPDX-License-Identifier: GPL-2.0-only
//! Associative and nonassociative planar circular sketch patterns.
use super::{
    PatternDefinition, PatternPlace, Sketch2D, SketchEntityId, SketchError, SketchPattern,
    SketchPatternBoundary, SketchRecipe, geometry::require_position,
};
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

    fn validate_count_and_sweep(&self) -> Result<(), SketchError> {
        let count = self.display_count();
        if !count.is_finite() || count < 1.0 || self.effective_count() < 1 {
            return Err(SketchError::Definition(format!(
                "circular pattern count {count}: expected at least 1 instance"
            )));
        }
        if !self.sweep_radians.is_finite() {
            return Err(SketchError::Definition(format!(
                "circular pattern sweep {}: expected a finite angle",
                self.sweep_radians
            )));
        }
        Ok(())
    }
}

/// A stable owner for a circular sketch pattern and its generated members.
pub type SketchCircularPattern = SketchPattern<SketchCircularPatternDefinition, u32>;

impl PatternDefinition<u32> for SketchCircularPatternDefinition {
    const NAME: &'static str = "circular pattern";

    fn seed(&self) -> &[SketchEntityId] {
        &self.seed
    }

    fn suppressed(&self) -> &BTreeSet<u32> {
        &self.suppressed
    }

    fn boundary(&self) -> Option<&SketchPatternBoundary> {
        self.boundary.as_ref()
    }

    fn validate(&self) -> Result<(), SketchError> {
        require_position(self.center)?;
        if self.seed.is_empty() {
            return Err(SketchError::Definition(
                "circular pattern seed []: expected at least one entity".into(),
            ));
        }
        self.validate_count_and_sweep()
    }

    fn places(&self) -> Vec<(u32, PatternPlace)> {
        let center = self.center;
        let turns = self.occurrence_angles().into_iter();
        turns
            .map(|(index, radians)| (index, PatternPlace::Turn { center, radians }))
            .collect()
    }

    fn records(sketch: &Sketch2D) -> &[SketchCircularPattern] {
        &sketch.circular_patterns
    }

    fn records_mut(sketch: &mut Sketch2D) -> &mut Vec<SketchCircularPattern> {
        &mut sketch.circular_patterns
    }
}

impl Sketch2D {
    /// Inspect recorded circular patterns in authored order; example: `sketch.circular_patterns()`.
    pub fn circular_patterns(&self) -> &[SketchCircularPattern] {
        &self.circular_patterns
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
            (_, Some(patterns)) => self.adopt_patterns(patterns),
        }
    }
}
