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
#[path = "additional_columns_tests.rs"]
mod tests;
