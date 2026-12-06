// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::model::general_table::TableSortKey;

#[test]
fn csv_table_sorts_and_preserves_inserted_row_on_update() {
    let initial = "Item,Length\nA,10\nB,20\n";
    let mut table =
        DrawingGeneralTableDefinition::from_csv("TABLE", [40.0, 220.0], "two.csv", initial, true)
            .unwrap();
    assert_eq!(table.columns[0].heading, "Item");
    assert_eq!(table.rows.len(), 2);
    table.sort_rows(&[TableSortKey {
        column_index: 0,
        ascending: false,
    }]);
    assert_eq!(table.rows[0].cells, vec!["B", "20"]);
    table.insert_row_after(0);
    assert_eq!(table.rows.len(), 3);
    assert!(!table.rows[1].source_derived);
    let updated = "Item,Length\nA,10\nB,20\nC,30\n";
    assert!(table.apply_csv_update(updated));
    assert_eq!(table.rows.len(), 4);
    assert_eq!(table.rows[0].cells, vec!["B", "20"]);
    assert_eq!(table.rows[1].cells, vec!["", ""]);
    assert_eq!(table.rows[2].cells, vec!["A", "10"]);
    assert_eq!(table.rows[3].cells, vec!["C", "30"]);
}

#[test]
fn csv_without_first_row_headers_leaves_headings_blank_and_skips_first_row() {
    let csv = "Item,Length\nA,10\nB,20\nC,30\n";
    let table =
        DrawingGeneralTableDefinition::from_csv("TABLE", [40.0, 220.0], "three.csv", csv, false)
            .unwrap();
    assert_eq!(table.columns[0].heading, "");
    assert_eq!(table.columns[1].heading, "");
    assert_eq!(table.rows.len(), 3);
    assert_eq!(table.rows[0].cells, vec!["A", "10"]);
}
