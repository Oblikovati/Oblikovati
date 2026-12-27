// SPDX-License-Identifier: GPL-2.0-only
use super::{SketchError, axis_factor, require_position};
use std::collections::BTreeSet;

/// Grid counts include the seed. Vectors are signed spacing or fitted spans.
#[derive(Clone, Debug, PartialEq)]
pub struct SketchRectangularPatternLayout {
    pub counts: [u32; 2],
    pub vectors: [[f64; 2]; 2],
    pub fitted: bool,
    pub symmetric: [bool; 2],
    pub suppressed: BTreeSet<[u32; 2]>,
    pub boundary_excluded: BTreeSet<[u32; 2]>,
    pub preview_counts: Option<[f64; 2]>,
}
/// A non-seed grid occurrence of the grid.
#[derive(Clone, Copy, Debug)]
pub struct SketchRectangularOccurrence {
    pub index: [u32; 2],
}
impl SketchRectangularPatternLayout {
    /// Calculate visible copies in Go's column-first order, excluding the original seed.
    /// Example: `let occurrences = layout.occurrences()?;`.
    pub fn occurrences(&self) -> Result<Vec<SketchRectangularOccurrence>, SketchError> {
        self.validate()?;
        let mut result = self.allocate_occurrences()?;
        for column in 0..self.counts[0] {
            for row in 0..self.counts[1] {
                if self.is_active_occurrence([column, row]) {
                    result.push(self.occurrence([column, row])?);
                }
            }
        }
        Ok(result)
    }

    fn allocate_occurrences(&self) -> Result<Vec<SketchRectangularOccurrence>, SketchError> {
        let omitted = self.suppressed.union(&self.boundary_excluded).count();
        let count = (self.counts[0] as usize)
            .checked_mul(self.counts[1] as usize)
            .and_then(|total| total.checked_sub(1 + omitted))
            .ok_or_else(|| self.invalid("representable occurrence count"))?;
        let mut result = Vec::new();
        result
            .try_reserve_exact(count)
            .map_err(|_| self.invalid("allocatable occurrence count"))?;
        Ok(result)
    }

    fn is_active_occurrence(&self, index: [u32; 2]) -> bool {
        index != [0, 0]
            && !self.suppressed.contains(&index)
            && !self.boundary_excluded.contains(&index)
    }

    fn validate(&self) -> Result<(), SketchError> {
        if self.counts.contains(&0) {
            return Err(self.invalid("positive counts in both directions"));
        }
        for vector in self.vectors {
            require_position(vector)?;
        }
        if self.suppressed.iter().any(|index| {
            *index == [0, 0] || index[0] >= self.counts[0] || index[1] >= self.counts[1]
        }) {
            return Err(self.invalid("suppressed indices within the grid, excluding the seed"));
        }
        if self.boundary_excluded.iter().any(|index| {
            *index == [0, 0] || index[0] >= self.counts[0] || index[1] >= self.counts[1]
        }) {
            return Err(self.invalid("excluded indices within the grid, excluding the seed"));
        }
        Ok(())
    }
    /// Compute the 2D translation offset for the rectangular pattern occurrence at `index`.
    pub fn offset_for(&self, index: [u32; 2]) -> Result<[f64; 2], SketchError> {
        let factors = std::array::from_fn::<_, 2, _>(|axis| {
            axis_factor(
                index[axis],
                self.counts[axis],
                self.fitted,
                self.symmetric[axis],
                self.preview_counts.map(|c| c[axis]),
            )
        });
        let offset = std::array::from_fn(|axis| {
            self.vectors[0][axis] * factors[0] + self.vectors[1][axis] * factors[1]
        });
        require_position(offset)?;
        Ok(offset)
    }
    fn occurrence(&self, index: [u32; 2]) -> Result<SketchRectangularOccurrence, SketchError> {
        // An offset that is not finite must refuse the full pattern.
        self.offset_for(index)?;
        Ok(SketchRectangularOccurrence { index })
    }
    fn invalid(&self, expected: &str) -> SketchError {
        SketchError::Definition(format!("rectangular pattern {self:?}: expected {expected}"))
    }
}
