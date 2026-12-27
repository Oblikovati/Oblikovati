// SPDX-License-Identifier: GPL-2.0-only
//! The leader option of a length: the text can leave the dimension line, and the line stays (#4434).
use super::{DrawingDimensionDefinition, DrawingDimensionKind};

impl DrawingDimensionDefinition {
    /// A point of the dimension line. Without a leader the text is on the line.
    pub(crate) fn line_point_mm(&self) -> [f64; 2] {
        self.line_through_mm.unwrap_or(self.text_position_mm)
    }

    /// Hold the line where it is, or put the text back on it.
    pub(crate) fn set_leader(&mut self, on: bool) {
        self.leader = on;
        // The text of a radius always has a line to its arrow.
        if self.kind == DrawingDimensionKind::Radius {
            return;
        }
        if on {
            self.line_through_mm = Some(self.line_point_mm());
        } else if let Some(line) = self.line_through_mm.take() {
            self.text_position_mm = line;
        }
    }
}

#[cfg(test)]
#[path = "dimension_leader_tests.rs"]
mod tests;
