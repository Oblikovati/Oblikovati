// SPDX-License-Identifier: GPL-2.0-only
//! The layout of a general table: title, headings, rows, and the sections of a wrapped table.

use super::{SheetPen, TEXT_HEIGHT_MM, estimated_width_mm, text_at};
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
    let mut top = 0.0;
    if table.show_title {
        layout.title(pen);
        top -= layout.row_mm;
    }
    let step = match table.wrap_direction {
        TableWrapDirection::Right => layout.width_mm,
        TableWrapDirection::Left => -layout.width_mm,
    };
    for (index, rows) in sections(table).iter().enumerate() {
        layout.section(pen, [index as f64 * step, top], rows);
    }
}

/// The topmost table of a sheet at a point, as its position among the tables of the sheet.
pub(in crate::slices) fn table_at(
    tables: &[&DrawingGeneralTableDefinition],
    [x, y]: [f64; 2],
) -> Option<usize> {
    let is_inside = |table: &&DrawingGeneralTableDefinition| {
        let mut drawn = SheetScene::empty("", [0.0; 2]);
        draw(&mut drawn, table);
        let points = drawn.strokes.iter().flat_map(|(_, points)| points);
        let bounds = drawing_view_bounds(points.copied());
        bounds.is_some_and(|[low, high]| {
            (low[0]..=high[0]).contains(&x) && (low[1]..=high[1]).contains(&y)
        })
    };
    tables.iter().rposition(is_inside)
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
    fn title(&self, pen: &mut dyn SheetPen) {
        self.outline(pen, [0.0, 0.0], [self.width_mm, -self.row_mm]);
        let middle = [0.5 * self.width_mm, -0.5 * self.row_mm];
        self.label(pen, middle, &self.table.title);
    }

    fn section(&self, pen: &mut dyn SheetPen, [left, top]: [f64; 2], rows: &[&TableRowDefinition]) {
        let mut rows: Vec<_> = rows.iter().map(|row| Some(*row)).collect();
        if self.table.direction == TableDirection::BottomUp {
            rows.reverse();
        }
        match self.table.heading_placement {
            TableHeadingPlacement::Top => rows.insert(0, None),
            TableHeadingPlacement::Bottom => rows.push(None),
            TableHeadingPlacement::None => {}
        }
        for (index, row) in rows.iter().enumerate() {
            self.band(pen, [left, top - index as f64 * self.row_mm], *row);
        }
    }

    /// One row of cells, or the headings when `row` is `None`.
    fn band(&self, pen: &mut dyn SheetPen, [mut x, y]: [f64; 2], row: Option<&TableRowDefinition>) {
        for (index, column) in self.table.columns.iter().enumerate() {
            self.outline(pen, [x, y], [x + column.width_mm, y - self.row_mm]);
            let cell = match row {
                None => (column.heading.as_str(), column.heading_justification),
                Some(row) => (
                    row.cells.get(index).map_or("", String::as_str),
                    column.value_justification,
                ),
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
        (text, justification): (&str, TableJustification),
    ) {
        let half = 0.5 * estimated_width_mm(text, TEXT_HEIGHT_MM);
        let x = match justification {
            TableJustification::Left => left + CELL_MARGIN_MM + half,
            TableJustification::Center => left + 0.5 * column.width_mm,
            TableJustification::Right => left + column.width_mm - CELL_MARGIN_MM - half,
        };
        self.label(pen, [x, middle], text);
    }

    fn label(&self, pen: &mut dyn SheetPen, at: [f64; 2], text: &str) {
        if !text.is_empty() {
            pen.text(SheetText {
                centred: true,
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
