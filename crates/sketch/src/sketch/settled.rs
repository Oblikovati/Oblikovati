// SPDX-License-Identifier: GPL-2.0-only
//! A sketch exactly at its relations, for an operation with a small tolerance (#4430).

use super::{Sketch2D, SketchPoint2D};
use crate::tolerances::PARAMETRIC_TOL;
use oblikovati_parameters::ParameterCollection;
use oblikovati_solve::nonlinear::SolveOptions;

impl Sketch2D {
    /// The geometry after one more solution of its relations; the same geometry when the solver
    /// refuses it. The solver accepts a residual that is larger than the one that a certified move
    /// accepts, thus a level line with the heights 8.938276930 and 8.938276931 could not move
    /// (stretch-43).
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::UnitsOfMeasure;
    /// use oblikovati_parameters::ParameterCollection;
    /// let parameters = ParameterCollection::new(UnitsOfMeasure::default());
    /// let sketch = oblikovati_sketch::Sketch2D::default();
    /// assert!(sketch.settled(&parameters, &[]).entity_points(&[1]).is_empty());
    /// ```
    #[must_use]
    pub fn settled(
        &self,
        parameters: &ParameterCollection<u64>,
        anchors: &[SketchPoint2D],
    ) -> Self {
        let options = SolveOptions {
            relative_tolerance: PARAMETRIC_TOL, // Below the 1e-10 cm of a certified move.
            ..SolveOptions::default()
        };
        self.solve_with_grounded_points(parameters, anchors, options, || false)
            .map_or_else(|_| self.clone(), |solved| solved.candidate().clone())
    }
}

#[cfg(test)]
#[path = "settled_tests.rs"]
mod tests;
