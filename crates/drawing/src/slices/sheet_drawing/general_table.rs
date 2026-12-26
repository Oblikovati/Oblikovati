// SPDX-License-Identifier: GPL-2.0-only
//! The layout of a general table: title, headings, rows, and the sections of a wrapped table.

use super::{SheetPen, TEXT_HEIGHT_MM, estimated_width_mm, table_values::shown_value, text_at};
use crate::model::{
    DrawingGeneralTableDefinition, TableAutoWrapMode, TableColumnDefinition, TableDirection,
    TableHeadingPlacement, TableJustification, TableRowDefinition, TableWrapDirection,
    drawing_view_bounds,
};
use oblikovati_foundation::{SheetInk, SheetScene, SheetText};

const ROW_MM: f64 = 8.0;
const CELL_MARGIN_MM: f64 = 1.5;
const INK: SheetInk = SheetInk::Annotation;

/// Draw a table with its upper left corner at the origin of the table.
pub(super) fn draw(pen: &mut dyn SheetPen, table: &DrawingGeneralTableDefinition) {
    let layout = TableLayout {
        table,
        row_mm: ROW_MM * table.line_spacing,
        width_mm: table.columns.iter().map(|column| column.width_mm).sum(),
    };
    let step = match table.wrap_direction {
        TableWrapDirection::Right => layout.width_mm,
        TableWrapDirection::Left => -layout.width_mm,
    };
    for (index, rows) in sections(table).iter().enumerate() {
        layout.section(pen, index as f64 * step, rows);
    }
}

/// The smallest rectangle around a table on its sheet; `None` for a table without a stroke.
pub(in crate::slices) fn bounds(table: &DrawingGeneralTableDefinition) -> Option<[[f64; 2]; 2]> {
    let mut drawn = SheetScene::empty("", [0.0; 2]);
    draw(&mut drawn, table);
    let points = drawn.strokes.iter().flat_map(|(_, points)| points);
    drawing_view_bounds(points.copied())
}

/// The topmost table of a sheet at a point.
pub(in crate::slices) fn table_at<'a>(
    tables: &[&'a DrawingGeneralTableDefinition],
    [x, y]: [f64; 2],
) -> Option<&'a DrawingGeneralTableDefinition> {
    let is_inside = |table: &&&DrawingGeneralTableDefinition| {
        bounds(table).is_some_and(|[low, high]| {
            (low[0]..=high[0]).contains(&x) && (low[1]..=high[1]).contains(&y)
        })
    };
    tables.iter().rev().find(is_inside).copied()
}

/// The visible rows in the order of the table, divided where the table wraps.
fn sections(table: &DrawingGeneralTableDefinition) -> Vec<Vec<&TableRowDefinition>> {
    let visible: Vec<_> = table.rows.iter().filter(|row| row.visible).collect();
    let limit = section_limit(table, visible.len());
    let mut sections = vec![Vec::new()];
    for row in visible {
        let current = sections.last().map_or(0, Vec::len);
        let full = current >= limit;
        if current > 0 && (full || row.wrap_at_row) {
            sections.push(Vec::new());
        }
        if let Some(section) = sections.last_mut() {
            section.push(row);
        }
    }
    sections
}

fn section_limit(table: &DrawingGeneralTableDefinition, visible: usize) -> usize {
    if !table.auto_wrap_enabled {
        return usize::MAX;
    }
    let count = (table.auto_wrap_count as usize).max(1);
    match table.auto_wrap_mode {
        TableAutoWrapMode::MaximumRows => count,
        TableAutoWrapMode::NumberOfSections => visible.div_ceil(count).max(1),
    }
}

/// Positions are from the origin of the table: x to the right and y up, before the rotation.
struct TableLayout<'a> {
    table: &'a DrawingGeneralTableDefinition,
    row_mm: f64,
    width_mm: f64,
}

impl TableLayout<'_> {
    /// The title and the headings belong to each section. The title is on the far side of the
    /// headings, thus it is below them when the headings are below the rows.
    fn section(&self, pen: &mut dyn SheetPen, left: f64, rows: &[&TableRowDefinition]) {
        let mut rows: Vec<_> = rows.iter().map(|row| Some(*row)).collect();
        if self.table.direction == TableDirection::BottomUp {
            rows.reverse();
        }
        match self.table.heading_placement {
            TableHeadingPlacement::Top => rows.insert(0, None),
            TableHeadingPlacement::Bottom => rows.push(None),
            TableHeadingPlacement::None => {}
        }
        let is_below = self.table.heading_placement == TableHeadingPlacement::Bottom;
        let has_title = self.table.show_title;
        let above = usize::from(has_title && !is_below);
        for (index, row) in rows.iter().enumerate() {
            self.band(pen, [left, self.top_of(above + index)], *row);
        }
        if has_title {
            let place = if is_below { rows.len() } else { 0 };
            self.title(pen, [left, self.top_of(place)]);
        }
    }

    fn top_of(&self, band: usize) -> f64 {
        -(band as f64) * self.row_mm
    }

    fn title(&self, pen: &mut dyn SheetPen, [left, top]: [f64; 2]) {
        let end = [left + self.width_mm, top - self.row_mm];
        self.outline(pen, [left, top], end);
        let middle = [left + 0.5 * self.width_mm, top - 0.5 * self.row_mm];
        self.label(pen, middle, &self.table.title);
    }

    /// One row of cells, or the headings when `row` is `None`.
    fn band(&self, pen: &mut dyn SheetPen, [mut x, y]: [f64; 2], row: Option<&TableRowDefinition>) {
        for (index, column) in self.table.columns.iter().enumerate() {
            self.outline(pen, [x, y], [x + column.width_mm, y - self.row_mm]);
            let cell = match row {
                None => (column.heading.clone(), column.heading_justification),
                Some(row) => {
                    let text = row.cells.get(index).map_or("", String::as_str);
                    (shown_value(column, text), column.value_justification)
                }
            };
            self.cell(pen, [x, y - 0.5 * self.row_mm], column, cell);
            x += column.width_mm;
        }
    }

    fn cell(
        &self,
        pen: &mut dyn SheetPen,
        [left, middle]: [f64; 2],
        column: &TableColumnDefinition,
        (text, justification): (String, TableJustification),
    ) {
        let half = 0.5 * estimated_width_mm(&text, TEXT_HEIGHT_MM);
        let x = match justification {
            TableJustification::Left => left + CELL_MARGIN_MM + half,
            TableJustification::Center => left + 0.5 * column.width_mm,
            TableJustification::Right => left + column.width_mm - CELL_MARGIN_MM - half,
        };
        self.label(pen, [x, middle], &text);
    }

    fn label(&self, pen: &mut dyn SheetPen, at: [f64; 2], text: &str) {
        if !text.is_empty() {
            pen.text(SheetText {
                centred: true,
                clockwise_deg: f64::from(self.table.rotation_deg),
                ..text_at(INK, self.on_sheet(at), text)
            });
        }
    }

    fn outline(&self, pen: &mut dyn SheetPen, a: [f64; 2], b: [f64; 2]) {
        let corners = [a, [b[0], a[1]], b, [a[0], b[1]], a].map(|corner| self.on_sheet(corner));
        pen.polyline(INK, &corners);
    }

    /// Turn clockwise around the origin of the table and put the point on the sheet.
    fn on_sheet(&self, [x, y]: [f64; 2]) -> [f64; 2] {
        let [left, top] = self.table.origin_mm;
        let (sin, cos) = f64::from(-self.table.rotation_deg).to_radians().sin_cos();
        [left + x * cos - y * sin, top + x * sin + y * cos]
    }
}
