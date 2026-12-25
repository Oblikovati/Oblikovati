// SPDX-License-Identifier: GPL-2.0-only
//! The rows of a CSV file in a general table, and the update when the file changes (#4399).

use super::{DrawingGeneralTableDefinition, TableFirstRow, TableRowDefinition, parse_csv_rows};

fn table(csv: &str, has_headings: bool) -> DrawingGeneralTableDefinition {
    let first_row = match has_headings {
        true => TableFirstRow::Headings,
        false => TableFirstRow::Skipped,
    };
    table_with(csv, first_row)
}

fn table_with(csv: &str, first_row: TableFirstRow) -> DrawingGeneralTableDefinition {
    let origin = [40.0, 220.0];
    let table = DrawingGeneralTableDefinition::from_csv("T", origin, "a.csv", csv, first_row);
    table.unwrap()
}

fn cells(table: &DrawingGeneralTableDefinition) -> Vec<String> {
    table.rows.iter().map(|row| row.cells.join(" ")).collect()
}

#[test]
fn an_update_keeps_the_order_and_the_rows_of_the_user() {
    let mut table = table("Item,Length\nA,10\nB,20\n", true);
    assert_eq!(table.columns[0].heading, "Item");
    let blank = TableRowDefinition {
        cells: vec![String::new(); 2],
        source_derived: false,
        source_key: None,
        ..table.rows[0].clone()
    };
    table.rows.swap(0, 1);
    table.rows.insert(1, blank);
    let newer = "Item,Length\nA,11\nB,20\nC,30\n";
    assert!(table.differs_from_csv(newer) && table.apply_csv_update(newer));
    assert_eq!(cells(&table), ["B 20", " ", "A 11", "C 30"]);
    assert!(!table.differs_from_csv(newer) && !table.apply_csv_update(newer));
    // A file that some program writes now can be empty for a moment.
    assert!(!table.differs_from_csv("  \n"));
}

#[test]
fn a_row_that_left_the_file_goes_away_but_a_static_row_stays() {
    let mut table = table("Item\nA\nB\nC\n", true);
    table.rows[1].cells[0] = "mine".into();
    table.rows[1].static_value = true;
    assert!(table.apply_csv_update("Item\nD\n"));
    assert_eq!(cells(&table), ["D", "mine"]);
}

#[test]
fn an_update_follows_the_order_of_the_columns() {
    let mut table = table("Item,Length\nA,10\n", true);
    table.columns.swap(0, 1);
    table.rows[0].cells.swap(0, 1);
    assert!(table.apply_csv_update("Item,Length\nA,12\nB,20\n"));
    assert_eq!(cells(&table), ["12 A", "20 B"]);
}

#[test]
fn a_first_row_of_data_stays_in_the_table_at_an_update() {
    let mut table = table_with("Rail,40\nPost,20\n", TableFirstRow::Data);
    assert_eq!(cells(&table), ["Rail 40", "Post 20"]);
    let saved = serde_yaml_ng::to_string(&table).unwrap();
    assert!(saved.contains("first_row_is_data: true"), "{saved}");
    assert!(table.apply_csv_update("Rail,45\nPost,20\n"));
    assert_eq!(cells(&table), ["Rail 45", "Post 20"]);
}

#[test]
fn csv_without_first_row_headers_leaves_headings_blank_and_skips_first_row() {
    let table = table("Item,Length\nA,10\nB,20\nC,30\n", false);
    assert!(table.columns.iter().all(|column| column.heading.is_empty()));
    assert_eq!(cells(&table), ["A 10", "B 20", "C 30"]);
}

#[test]
fn a_cell_in_quotes_can_have_commas_quotes_and_line_breaks() {
    let rows = parse_csv_rows("a, \"b, \"\"c\"\"\" ,d\r\n\r\n\"two\nlines\",5\" pipe\n,\n");
    let expected = [
        vec!["a", "b, \"c\"", "d"],
        vec!["two\nlines", "5\" pipe"],
        vec!["", ""],
    ];
    assert_eq!(rows, expected);
}
