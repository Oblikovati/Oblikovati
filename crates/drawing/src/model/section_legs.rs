// SPDX-License-Identifier: GPL-2.0-only
//! The legs of a cutting line: where a stepped section or a half section cuts the model.

use super::DrawingSectionSpec;
use crate::tolerances::GEOM_EPS;

/// The API name of a section that ends at the last point of its line.
pub(crate) const HALF_SECTION: &str = "half";

/// One part of the cutting line that is at a right angle to the view direction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SectionLeg {
    /// The start and the end along the line; infinite where the cut goes through the model.
    pub range_mm: [f64; 2],
    /// The distance from the centre of the parent, in the view direction.
    pub offset_mm: f64,
}

impl DrawingSectionSpec {
    /// The legs in the order of the line, from the centre of the parent view. The line can have
    /// steps in the view direction, but no other directions: the view cannot show them flat.
    pub(crate) fn legs(&self, section_type: Option<&str>) -> Result<Vec<SectionLeg>, String> {
        let is_half = match section_type {
            None | Some("" | "none") => false,
            Some(HALF_SECTION) => true,
            Some(other) => return Err(format!("section type {other:?}, which needs two lines")),
        };
        let mut legs = Vec::new();
        for ends in self.line_points_mm.windows(2) {
            legs.extend(self.leg([ends[0], ends[1]])?);
        }
        let last_point = self.line_points_mm[self.line_points_mm.len() - 1];
        let [last_place, last_offset] = self.on_line(last_point);
        if let Some(first) = legs.first_mut() {
            first.range_mm[0] = f64::NEG_INFINITY;
        }
        if let Some(last) = legs.last_mut() {
            // A line that ends with a step goes out of the model there.
            let ends_with_step = (last.offset_mm - last_offset).abs() > GEOM_EPS;
            if !is_half && !ends_with_step {
                last.range_mm[1] = f64::INFINITY;
            } else {
                last.range_mm[1] = last_place;
            }
        }
        Ok(legs)
    }

    /// The first leg through all the model, for a line that the view cannot follow.
    pub(crate) fn first_leg(&self) -> SectionLeg {
        SectionLeg {
            range_mm: [f64::NEG_INFINITY, f64::INFINITY],
            offset_mm: self.on_line(self.line_points_mm[0])[1],
        }
    }

    /// A step has no leg of its own.
    fn leg(&self, ends: [[f64; 2]; 2]) -> Result<Option<SectionLeg>, String> {
        let [start, end] = ends.map(|point| self.on_line(point));
        let [along, across] = [end[0] - start[0], end[1] - start[1]];
        let limit = GEOM_EPS * along.hypot(across).max(1.0);
        if along.abs() <= limit {
            return Ok(None);
        }
        if across.abs() > limit || along < 0.0 {
            return Err(format!(
                "a cutting line from {:?} to {:?}",
                ends[0], ends[1]
            ));
        }
        Ok(Some(SectionLeg {
            range_mm: [start[0], end[0]],
            offset_mm: start[1],
        }))
    }

    /// The position along the line, and the distance in the view direction.
    fn on_line(&self, [x, y]: [f64; 2]) -> [f64; 2] {
        [self.line_direction(), self.arrow_direction()].map(|[dx, dy]| x * dx + y * dy)
    }
}

/// A line from `start` to `end` with one step in the middle. The legs are horizontal or vertical,
/// as the longer side of the line is.
pub(crate) fn stepped_line(start: [f64; 2], end: [f64; 2]) -> Vec<[f64; 2]> {
    let middle = [0, 1].map(|k| 0.5 * (start[k] + end[k]));
    if (end[0] - start[0]).abs() >= (end[1] - start[1]).abs() {
        vec![start, [middle[0], start[1]], [middle[0], end[1]], end]
    } else {
        vec![start, [start[0], middle[1]], [end[0], middle[1]], end]
    }
}
