// SPDX-License-Identifier: GPL-2.0-only
//! A click finds the table that is in front, and only a CSV file with rows is a source.

use crate::{DrawingCommandSlice, DrawingDocument, model::DrawingGeneralTableDefinition as Table};

#[test]
fn a_point_finds_the_last_table_that_covers_it() {
    let mut doc = DrawingDocument::new();
    for origin in [[80.0, 220.0], [90.0, 210.0]] {
        doc.add_general_table(0, Table::empty("T", origin, 1, 1))
            .unwrap();
    }
    let at = |point| DrawingCommandSlice::table_at(&doc, point);
    assert_eq!(at([82.0, 218.0]), Some("T"));
    assert_eq!(at([100.0, 205.0]), Some("T:2"));
    assert_eq!(at([79.0, 215.0]), None);
    // The title, the headings, and one row have a height of 8 mm.
    let bounds = DrawingCommandSlice::table_bounds(&doc, "T");
    assert_eq!(bounds, Some([[80.0, 196.0], [108.0, 220.0]]));
}

#[test]
fn a_source_must_be_a_csv_file_with_rows() {
    let check = DrawingCommandSlice::check_table_source;
    check("/data/CUTS.CSV", "Item\nRail").unwrap();
    for (path, content) in [("block.opd", "Item\nRail"), ("empty.csv", " \n")] {
        let refused = check(path, content).unwrap_err().to_string();
        assert!(refused.contains(path), "{refused}");
    }
}
