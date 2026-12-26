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

/// The places of the commands in an open window.
pub(crate) struct TextRows {
    columns: Columns,
    origin: [f32; 2],
    gap: [f32; 2],
    /// The width and the height of one command.
    pub cell: [f32; 2],
}

impl TextRows {
    /// Example: `TextRows::of(ui, 14).place(5)` is the top of the second column.
    pub(crate) fn of(ui: &imgui::Ui, commands: usize) -> Self {
        let columns = Columns::of(commands);
        let gap = ui.clone_style().item_spacing;
        let width = columns.cell_width(ui.content_region_avail()[0], gap[0]);
        Self {
            columns,
            origin: ui.cursor_pos(),
            gap,
            cell: [width, crate::icons::FLYOUT_ROW_HEIGHT],
        }
    }

    pub(crate) fn place(&self, index: usize) -> [f32; 2] {
        self.at(self.columns.place(index))
    }

    /// The place below all commands.
    pub(crate) fn end(&self, commands: usize) -> [f32; 2] {
        self.at([0, Columns::rows(commands)])
    }

    fn at(&self, cell: [usize; 2]) -> [f32; 2] {
        let step = |axis: usize| self.cell[axis] + self.gap[axis];
        [0, 1].map(|axis| self.origin[axis] + cell[axis] as f32 * step(axis))
    }
}

#[cfg(test)]
mod tests {
    use super::{Columns, TextRows};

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

    #[test]
    fn each_command_has_its_place_and_the_cursor_ends_below_them() {
        let rows = TextRows {
            columns: Columns::of(7),
            origin: [10., 20.],
            gap: [4., 2.],
            cell: [100., 28.],
        };
        assert_eq!(rows.place(0), [10., 20.]);
        assert_eq!(rows.place(6), [114., 50.]);
        assert_eq!(rows.end(7), [10., 170.]);
    }
}
