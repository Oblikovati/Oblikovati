// SPDX-License-Identifier: GPL-2.0-only
//! The widths of the columns: as wide as their contents until the user moves an edge.

/// A smaller difference comes from the pixel grid and not from the user.
const SAME: f32 = 1.5;

#[derive(Default)]
pub(super) struct ColumnWidths {
    /// ImGui keeps the widths of a table with its ID, thus new widths need a new ID.
    pub epoch: usize,
    /// The first widths of this ID.
    pub start: Vec<f32>,
    fit: Vec<f32>,
    /// The widths of the last frame.
    pub seen: Vec<f32>,
}

impl ColumnWidths {
    /// ImGui still knows the widths of the last ID, thus the next table gets a different one.
    pub(super) fn start_again(&self) -> Self {
        Self {
            epoch: self.epoch,
            ..Self::default()
        }
    }

    /// The contents changed; columns that the user moved keep their widths.
    pub(super) fn follow(&mut self, fit: Vec<f32>) {
        let keeps = !self.are_fit() && fit.len() == self.fit.len();
        self.fit = fit;
        if !keeps {
            self.fit_all();
        }
    }

    pub(super) fn are_fit(&self) -> bool {
        self.seen.len() != self.fit.len() || (0..self.fit.len()).all(|index| self.is_fit(index))
    }

    fn is_fit(&self, index: usize) -> bool {
        (self.seen[index] - self.fit[index]).abs() < SAME
    }

    pub(super) fn can_fit(&self, index: usize) -> bool {
        index < self.fit.len() && !self.are_fit() && !self.is_fit(index)
    }

    pub(super) fn fit_all(&mut self) {
        self.restart(self.fit.clone());
    }

    pub(super) fn fit_one(&mut self, index: usize) {
        let mut widths = self.seen.clone();
        widths[index] = self.fit[index];
        self.restart(widths);
    }

    fn restart(&mut self, widths: Vec<f32>) {
        self.epoch += 1;
        self.start = widths;
        self.seen.clear();
    }
}

#[cfg(test)]
#[path = "widths_tests.rs"]
mod tests;
