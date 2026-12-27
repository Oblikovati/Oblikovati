// SPDX-License-Identifier: GPL-2.0-only
//! Lay out a parts list from the current BOM of the model, which the host reads.
use super::{DrawingAnnotationDefinition, DrawingTablePresentation, table::grid_table};

const COLUMNS: [(&str, f64); 4] = [
    ("ITEM", 12.),
    ("PART NUMBER", 40.),
    ("DESCRIPTION", 50.),
    ("QTY", 12.),
];

/// One row of the parts-only BOM of the model.
///
/// ```
/// use oblikovati_drawing::DrawingPartsListRow;
/// let bolt = DrawingPartsListRow {
///     item: 1, part_number: "BLT-M6".into(), description: "Hex Bolt".into(), quantity: 4,
/// };
/// assert_eq!(bolt.quantity, 4);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawingPartsListRow {
    pub item: i64,
    pub part_number: String,
    pub description: String,
    pub quantity: i64,
}

impl DrawingAnnotationDefinition {
    /// The table of a parts list with these rows; `None` for a different annotation.
    pub(crate) fn parts_list_presentation(
        &self,
        rows: &[DrawingPartsListRow],
    ) -> Option<DrawingTablePresentation> {
        let Self::PartsList { x_mm, y_mm, .. } = self else {
            return None;
        };
        let cells: Vec<[String; 4]> = rows.iter().map(row_cells).collect();
        Some(grid_table(
            [*x_mm, *y_mm],
            &COLUMNS.map(|(_, width)| width),
            &COLUMNS.map(|(heading, _)| heading.into()),
            cells.iter().map(|row| row.as_slice()),
        ))
    }
}

fn row_cells(row: &DrawingPartsListRow) -> [String; 4] {
    [
        row.item.to_string(),
        row.part_number.clone(),
        row.description.clone(),
        row.quantity.to_string(),
    ]
}
