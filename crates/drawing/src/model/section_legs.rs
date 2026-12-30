// SPDX-License-Identifier: GPL-2.0-only
//! The legs of a cutting line: where a stepped section or a half section cuts the model.

use super::DrawingSectionSpec;
use crate::tolerances::GEOM_EPS;

/// The API name of a section that ends at the last point of its line.
pub(crate) const HALF_SECTION: &str = "half";

/// One part of the cutting line, but not a step in the view direction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SectionLeg {
    /// The start and the end: the position along the line, and the distance from the centre of
    /// the parent in the view direction. The two distances of an oblique leg are different.
    pub ends_mm: [[f64; 2]; 2],
    /// The ends that go on in the direction of the leg through all the model.
    pub open: [bool; 2],
}

impl DrawingSectionSpec {
    /// The legs in the order of the line, from the centre of the parent view. The line can have
    /// steps in the view direction and oblique legs, but it cannot turn back.
    pub(crate) fn legs(&self, section_type: Option<&str>) -> Result<Vec<SectionLeg>, String> {
        let is_half = is_half_section(section_type)?;
        let mut legs = Vec::new();
        for ends in self.line_points_mm.windows(2) {
            legs.extend(self.leg([ends[0], ends[1]])?);
        }
        let Some(end) = self.line_points_mm.last() else {
            return Err("section line has 0 points: expected at least 2".into());
        };
        let [_, last_offset] = self.on_line(*end);
        if let Some(first) = legs.first_mut() {
            first.open[0] = true;
        }
        if let Some(last) = legs.last_mut() {
            // A line that ends with a step goes out of the model there.
            let ends_with_step = (last.ends_mm[1][1] - last_offset).abs() > GEOM_EPS;
            last.open[1] = !is_half && !ends_with_step;
        }
        Ok(legs)
    }

    /// The first leg through all the model, for a line that the view cannot follow.
    pub(crate) fn first_leg(&self) -> SectionLeg {
        let [along, offset] = self.on_line(self.line_points_mm[0]);
        SectionLeg {
            ends_mm: [[along, offset], [along + 1.0, offset]],
            open: [true; 2],
        }
    }

    /// A step has no leg of its own.
    fn leg(&self, ends: [[f64; 2]; 2]) -> Result<Option<SectionLeg>, String> {
        let [start, mut end] = ends.map(|point| self.on_line(point));
        let [along, across] = [end[0] - start[0], end[1] - start[1]];
        let limit = GEOM_EPS * along.hypot(across).max(1.0);
        if along.abs() <= limit {
            return Ok(None);
        }
        if along < 0.0 {
            return Err(turned_back_error(ends));
        }
        // Rounding must not make a flat leg oblique.
        if across.abs() <= limit {
            end[1] = start[1];
        }
        let open = [false; 2];
        Ok(Some(SectionLeg {
            ends_mm: [start, end],
            open,
        }))
    }

    /// The position along the line, and the distance in the view direction.
    fn on_line(&self, [x, y]: [f64; 2]) -> [f64; 2] {
        [self.line_direction(), self.arrow_direction()].map(|[dx, dy]| x * dx + y * dy)
    }
}

fn turned_back_error(ends: [[f64; 2]; 2]) -> String {
    format!(
        "a cutting line that turns back from {:?} to {:?}",
        ends[0], ends[1]
    )
}

fn is_half_section(section_type: Option<&str>) -> Result<bool, String> {
    match section_type {
        None | Some("" | "none") => Ok(false),
        Some(HALF_SECTION) => Ok(true),
        Some(other) => Err(format!("section type {other:?}, which needs two lines")),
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
