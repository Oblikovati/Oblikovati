// SPDX-License-Identifier: GPL-2.0-only
//! Rectangular sketch patterns (#4430): the copies are on the lines of a grid.

use super::{
    PatternDefinition, PatternPlace, Sketch2D, SketchEntityId, SketchError, SketchPattern,
    SketchPatternBoundary, SketchRecipe, geometry::require_position,
};
use crate::parameter::ParameterCollection;
use std::collections::BTreeSet;

/// The version that added these patterns and the boundaries with more than one region. The codec
/// changes the records of the versions 16 to 26, see `earlier_pattern`.
const RECTANGULAR_PATTERN_RECIPE_VERSION: u32 = 27;

/// One direction of the grid.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchPatternDirection {
    /// The unit vector of the selected line.
    pub vector: [f64; 2],
    /// The number of the user, which can have a fraction.
    pub count: f64,
    /// The distance between two copies, or the full distance when the pattern is fitted.
    pub spacing: f64,
    #[serde(default)]
    pub reverse: bool,
    #[serde(default)]
    pub symmetric: bool,
    /// The parameter that gives `spacing` in a pattern of a file from before version 27.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parameter: Option<u64>,
}

impl SketchPatternDirection {
    /// The number of columns or rows with the seed. A part of a copy is one more copy.
    pub(crate) fn whole_count(&self) -> u32 {
        self.count.ceil() as u32
    }

    /// The vector from the seed to the column or row `index`.
    pub(crate) fn offset(&self, index: u32, fitted: bool) -> [f64; 2] {
        let count = self.whole_count();
        let parts = if fitted { count.max(2) - 1 } else { 1 };
        let side = if self.reverse { -1.0 } else { 1.0 };
        let step = side * axis_step(index, count, self.symmetric);
        let distance = step * self.spacing / f64::from(parts);
        self.vector.map(|part| part * distance)
    }

    fn validate(&self) -> Result<(), SketchError> {
        let length = self.vector[0].hypot(self.vector[1]);
        let is_unit = (length - 1.0).abs() <= crate::tolerances::PARAMETRIC_TOL;
        let has_copies = self.count.is_finite() && self.count >= 1.0;
        if is_unit && has_copies && self.spacing.is_finite() && self.spacing != 0.0 {
            return require_position(self.offset(self.whole_count(), false));
        }
        Err(SketchError::Definition(format!(
            "pattern direction {self:?}: expected a unit vector, a count of 1 or more and a spacing that is not 0"
        )))
    }
}

/// The signed number of steps from the seed. A symmetric direction has the seed in its middle; an
/// even count has one more copy on the first side.
fn axis_step(index: u32, count: u32, symmetric: bool) -> f64 {
    let half = count / 2;
    if !symmetric || index <= half {
        return f64::from(index);
    }
    -f64::from(index - half)
}

/// Authored settings for a rectangular sketch pattern.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchRectangularPatternDefinition {
    pub seed: Vec<SketchEntityId>,
    /// One direction or two.
    pub directions: Vec<SketchPatternDirection>,
    pub fitted: bool,
    /// The column and the row of each copy that the user left out.
    pub suppressed: BTreeSet<[u32; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boundary: Option<SketchPatternBoundary>,
}

impl SketchRectangularPatternDefinition {
    /// What the preview shows. A fitted preview uses the fraction of the count, and the accepted
    /// pattern has a whole number of steps in the distance.
    /// Example: 3 copies for the count 2.5 on 100 mm are 66.7 mm apart in the preview.
    pub(crate) fn as_preview(&self) -> Self {
        let mut shown = self.clone();
        for direction in &mut shown.directions {
            if self.fitted && direction.count > 1.0 {
                let steps = f64::from(direction.whole_count() - 1);
                direction.spacing *= steps / (direction.count - 1.0);
            }
        }
        shown
    }

    fn row_count(&self) -> u32 {
        let second = self.directions.get(1);
        second.map_or(1, SketchPatternDirection::whole_count)
    }

    fn place(&self, index: [u32; 2]) -> PatternPlace {
        let offsets = self.directions.iter().zip(index);
        let offsets = offsets.map(|(direction, index)| direction.offset(index, self.fitted));
        PatternPlace::Shift(offsets.fold([0.0; 2], |[x, y], [dx, dy]| [x + dx, y + dy]))
    }
}

/// A stable owner for a rectangular pattern and its copies.
pub type SketchRectangularPattern = SketchPattern<SketchRectangularPatternDefinition, [u32; 2]>;

impl PatternDefinition<[u32; 2]> for SketchRectangularPatternDefinition {
    const NAME: &'static str = "rectangular pattern";

    fn seed(&self) -> &[SketchEntityId] {
        &self.seed
    }

    fn suppressed(&self) -> &BTreeSet<[u32; 2]> {
        &self.suppressed
    }

    fn boundary(&self) -> Option<&SketchPatternBoundary> {
        self.boundary.as_ref()
    }

    fn validate(&self) -> Result<(), SketchError> {
        if self.seed.is_empty() || !(1..=2).contains(&self.directions.len()) {
            return Err(SketchError::Definition(format!(
                "rectangular pattern {self:?}: expected a seed and one or two directions"
            )));
        }
        let mut directions = self.directions.iter();
        directions.try_for_each(SketchPatternDirection::validate)
    }

    fn places(&self) -> Vec<([u32; 2], PatternPlace)> {
        let columns = self.directions.first();
        let columns = columns.map_or(0, SketchPatternDirection::whole_count);
        let rows = self.row_count();
        let grid = (0..columns).flat_map(|column| (0..rows).map(move |row| [column, row]));
        let copies = grid.filter(|index| *index != [0, 0]);
        copies.map(|index| (index, self.place(index))).collect()
    }

    fn records(sketch: &Sketch2D) -> &[SketchRectangularPattern] {
        &sketch.rectangular_patterns
    }

    fn records_mut(sketch: &mut Sketch2D) -> &mut Vec<SketchRectangularPattern> {
        &mut sketch.rectangular_patterns
    }
}

impl Sketch2D {
    /// Inspect recorded patterns in authored order; example: `sketch.rectangular_patterns()`.
    pub fn rectangular_patterns(&self) -> &[SketchRectangularPattern] {
        &self.rectangular_patterns
    }

    /// The parameters that give the distances of the patterns.
    pub(super) fn pattern_spacing_parameters(&self) -> impl Iterator<Item = u64> + '_ {
        let patterns = self.rectangular_patterns.iter();
        let directions = patterns.flat_map(|pattern| &pattern.definition.directions);
        directions.filter_map(|direction| direction.parameter)
    }

    /// Give the patterns the present values of their parameters. The solver moved the copies to
    /// these distances, thus the record must have the same ones. A pattern cannot have a distance
    /// of 0, thus the record then keeps its last distance.
    pub(super) fn refresh_pattern_spacing(&mut self, parameters: &ParameterCollection<u64>) {
        let patterns = self.rectangular_patterns.iter_mut();
        for direction in patterns.flat_map(|pattern| &mut pattern.definition.directions) {
            let length = direction.parameter.and_then(|id| length_of(parameters, id));
            direction.spacing = length.unwrap_or(direction.spacing);
        }
    }

    pub(super) fn capture_rectangular_patterns(&self, recipe: &mut SketchRecipe) {
        let mut boundaries = self.circular_patterns.iter();
        let mut boundaries = boundaries
            .by_ref()
            .filter_map(|it| it.definition.boundary());
        let has_more_regions = boundaries.any(|it| !it.more_regions.is_empty());
        if self.rectangular_patterns.is_empty() && !has_more_regions {
            return;
        }
        self.capture_point_ownership_metadata(recipe);
        recipe.version = RECTANGULAR_PATTERN_RECIPE_VERSION;
        let patterns = self.rectangular_patterns.clone();
        recipe.rectangular_patterns = (!patterns.is_empty()).then_some(patterns);
    }

    pub(super) fn restore_rectangular_patterns(
        &mut self,
        recipe: &SketchRecipe,
    ) -> Result<(), SketchError> {
        match (recipe.version, &recipe.rectangular_patterns) {
            (_, None) => Ok(()),
            (version, Some(_)) if version < RECTANGULAR_PATTERN_RECIPE_VERSION => {
                Err(SketchError::Definition(format!(
                    "rectangular pattern recipe version {version}: expected version {RECTANGULAR_PATTERN_RECIPE_VERSION}"
                )))
            }
            (_, Some(patterns)) => self.adopt_patterns(patterns),
        }
    }
}

/// The value of a length parameter in centimeters when a pattern can use it.
/// The evaluated size of a tolerance does not move the copies.
/// Example: `length_of(&parameters, 4)` is 1.0 for "10 mm".
pub(crate) fn length_of(parameters: &ParameterCollection<u64>, id: u64) -> Option<f64> {
    let value = super::nominal_size(parameters, id).ok()?;
    let is_length = value.dimension == crate::quantity::Dimension::Length;
    (is_length && value.value.is_finite() && value.value > 0.0).then_some(value.value)
}
