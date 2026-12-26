// SPDX-License-Identifier: GPL-2.0-only
//! The additional commands with text stand in columns, thus their window stays low and does not
//! cover the model: a click on a face behind a high window started a command (#4429).

/// More rows than this start a new column.
const ROWS: usize = 5;
/// The width of one column when there is only one, and when there are more.
const ONE_WIDTH: f32 = 230.;
const EACH_WIDTH: f32 = 170.;

/// The cells of one window of additional commands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Columns {
    count: usize,
}

impl Columns {
    /// Example: `Columns::of(14).width()` is the width of three columns.
    pub(crate) fn of(commands: usize) -> Self {
        let count = commands.div_ceil(ROWS).max(1);
        Self { count }
    }

    pub(crate) fn width(self) -> f32 {
        if self.count == 1 {
            return ONE_WIDTH;
        }
        EACH_WIDTH * self.count as f32
    }

    /// The width of one cell in a window with this free width.
    pub(crate) fn cell_width(self, free: f32, gap: f32) -> f32 {
        let gaps = gap * (self.count - 1) as f32;
        ((free - gaps) / self.count as f32).max(1.)
    }

    /// The column and the row of a command; a column is full before the next one starts.
    pub(crate) fn place(self, index: usize) -> [usize; 2] {
        [index / ROWS, index % ROWS]
    }

    /// The rows of the highest column.
    pub(crate) fn rows(commands: usize) -> usize {
        commands.min(ROWS)
    }
}

#[cfg(test)]
mod tests {
    use super::Columns;

    #[test]
    fn many_commands_get_more_columns_and_not_more_rows() {
        assert_eq!(Columns::of(3).width(), 230.);
        assert_eq!(Columns::of(5).width(), 230.);
        assert_eq!(Columns::of(14).width(), 510.);
        assert_eq!(Columns::rows(14), 5);
        assert_eq!(Columns::rows(2), 2);
        assert_eq!(Columns::of(14).place(4), [0, 4]);
        assert_eq!(Columns::of(14).place(13), [2, 3]);
        assert_eq!(Columns::of(14).cell_width(510., 5.), 500. / 3.);
    }
}
