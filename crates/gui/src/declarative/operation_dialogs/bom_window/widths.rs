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
mod tests {
    use super::ColumnWidths;

    fn measured(seen: [f32; 2]) -> ColumnWidths {
        let mut widths = ColumnWidths::default();
        widths.follow(vec![100., 50.]);
        widths.seen = seen.to_vec();
        widths
    }

    #[test]
    fn new_contents_keep_the_widths_that_the_user_made() {
        let mut moved = measured([40., 50.]);
        let epoch = moved.epoch;
        moved.follow(vec![120., 50.]);
        assert_eq!((moved.epoch, moved.are_fit()), (epoch, false));
        let mut fit = measured([100., 50.]);
        fit.follow(vec![120., 50.]);
        assert_eq!(fit.start, [120., 50.]);
    }

    #[test]
    fn a_new_window_does_not_use_the_old_widths() {
        let old = measured([40., 50.]);
        let mut new = old.start_again();
        new.follow(vec![100., 50.]);
        assert!(new.epoch > old.epoch && new.are_fit());
        assert_eq!(new.start, [100., 50.]);
    }

    #[test]
    fn one_column_can_fit_alone() {
        let mut widths = measured([40., 90.]);
        assert!(widths.can_fit(0) && widths.can_fit(1));
        widths.fit_one(0);
        assert_eq!(widths.start, [100., 90.]);
    }
}
