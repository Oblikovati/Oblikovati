// SPDX-License-Identifier: GPL-2.0-only
use crate::sketch::{Sketch2D, SketchEntityId, SketchError, SketchOffsetSpline2D};
impl Sketch2D {
    pub(in crate::sketch) fn offset_spline_column(
        &self,
        id: SketchEntityId,
    ) -> Result<usize, SketchError> {
        self.offset_splines
            .iter()
            .position(|offset| offset.id() == id)
            .map(|index| self.offset_spline_start() + index)
            .ok_or_else(|| {
                SketchError::Definition(format!(
                    "offset spline variable {id:?}: expected an owned signed distance"
                ))
            })
    }
    pub(in crate::sketch) fn offset_spline_start(&self) -> usize {
        self.points.len() * 2 + self.circles.len() + self.ellipses.len() * 3
    }
    pub(in crate::sketch) fn apply_offset_values(
        &mut self,
        values: &[f64],
    ) -> Result<(), SketchError> {
        for (offset, distance) in self.offset_splines.iter_mut().zip(values) {
            *offset = SketchOffsetSpline2D::new(offset.id(), offset.parent(), *distance)?;
        }
        Ok(())
    }
    pub(in crate::sketch) fn same_spline_recipes(&self, other: &Self) -> bool {
        self.splines == other.splines
            && self.spline_handles == other.spline_handles
            && self.offset_splines.len() == other.offset_splines.len()
            && self
                .offset_splines
                .iter()
                .zip(&other.offset_splines)
                .all(|(first, second)| {
                    first.id() == second.id()
                        && first.parent() == second.parent()
                        && first.distance().to_bits() == second.distance().to_bits()
                })
    }
}

#[cfg(test)]
#[path = "variables_tests.rs"]
mod tests;
