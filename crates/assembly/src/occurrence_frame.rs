// SPDX-License-Identifier: GPL-2.0-only
//! Positions and view lines between the assembly and the frame of one placed component (#4308).

use crate::eval::{EvaluatedOccurrence, transform_point};

impl EvaluatedOccurrence {
    /// A line of the assembly (point, unit direction) in the frame of the component, and the
    /// length in that frame of one unit along the line. The direction stays a unit vector.
    ///
    /// # Example
    /// ```no_run
    /// # fn show(placed: &oblikovati_assembly::EvaluatedOccurrence) {
    /// let (line, stretch) = placed.line_in_component([[0.0, 0.0, 10.0], [0.0, 0.0, -1.0]]);
    /// assert!(stretch > 0.0 && line[1][2].abs() <= 1.0);
    /// # }
    /// ```
    pub fn line_in_component(&self, [start, along]: [[f64; 3]; 2]) -> ([[f64; 3]; 2], f64) {
        let m = &self.world_transform;
        let shifted = [start[0] - m[3], start[1] - m[7], start[2] - m[11]];
        let along = solve(m, along);
        let stretch = along[0].hypot(along[1]).hypot(along[2]);
        let line = [solve(m, shifted), along.map(|value| value / stretch)];
        (line, stretch)
    }

    /// A position of the component in the assembly.
    ///
    /// # Example
    /// ```no_run
    /// # fn show(placed: &oblikovati_assembly::EvaluatedOccurrence) {
    /// let origin = placed.point_in_assembly([0.0; 3]);
    /// # }
    /// ```
    pub fn point_in_assembly(&self, at: [f64; 3]) -> [f64; 3] {
        transform_point(&self.world_transform, at)
    }

    /// The unit normal in the assembly of a plane of the component. A scale changes a normal
    /// other than a direction, thus this uses the inverse of the placement.
    ///
    /// # Example
    /// ```no_run
    /// # fn show(placed: &oblikovati_assembly::EvaluatedOccurrence) {
    /// let up = placed.normal_in_assembly([0.0, 0.0, 1.0]);
    /// # }
    /// ```
    pub fn normal_in_assembly(&self, normal: [f64; 3]) -> [f64; 3] {
        let m = &self.world_transform;
        let transposed = [
            m[0], m[4], m[8], 0.0, m[1], m[5], m[9], 0.0, m[2], m[6], m[10], 0.0,
        ];
        let turned = solve(&transposed, normal);
        let length = turned[0].hypot(turned[1]).hypot(turned[2]);
        turned.map(|value| value / length)
    }
}

/// The vector that the 3 by 3 part of the matrix changes into `right`, by the rule of Cramer.
/// The evaluation refuses a placement without an inverse, thus the divisor is not zero.
pub(crate) fn solve(m: &[f64], right: [f64; 3]) -> [f64; 3] {
    let column = |i: usize| [m[i], m[4 + i], m[8 + i]];
    let columns = [column(0), column(1), column(2)];
    let whole = triple(columns);
    std::array::from_fn(|i| {
        let mut replaced = columns;
        replaced[i] = right;
        triple(replaced) / whole
    })
}

fn triple([a, b, c]: [[f64; 3]; 3]) -> f64 {
    a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0])
        + a[2] * (b[0] * c[1] - b[1] * c[0])
}
