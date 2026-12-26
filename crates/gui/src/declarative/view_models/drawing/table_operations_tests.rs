// SPDX-License-Identifier: GPL-2.0-only
//! The changes that the Table Editor makes in its copy of a table (#4399).

use super::{
    GuiDrawingGeneralTableDefinition as Table, GuiTableColumnUnitFormat, GuiTableDataSource,
    GuiTableLengthUnit, GuiTableNumberFormat, GuiTableRowDefinition, GuiTableSortKey,
};

/// The columns Item and Length, with the rows A, 10 and B, 9 of a file.
fn cuts() -> Table {
    let rows = [["A", "10"], ["B", "9"]].map(|cells| cells.map(str::to_owned).to_vec());
    let mut table = Table::empty("TABLE", [80., 220.], 2, 0);
    table.columns[0].heading = "Item".into();
    table.columns[1].heading = "Length".into();
    let source_row = |(key, cells): (usize, &Vec<String>)| GuiTableRowDefinition {
        cells: cells.clone(),
        visible: true,
        source_derived: true,
        source_key: Some(key),
        ..Default::default()
    };
    table.rows = rows.iter().enumerate().map(source_row).collect();
    table.source = GuiTableDataSource::Csv {
        path: "/data/cuts.csv".into(),
        use_first_row_as_headers: true,
        first_row_is_data: false,
        last_snapshot: rows.to_vec(),
    };
    table
}

fn first_cells(table: &Table) -> Vec<&str> {
    table.rows.iter().map(|row| row.cells[0].as_str()).collect()
}

#[test]
fn a_changed_cell_of_a_source_stays_until_the_row_is_not_static() {
    let mut table = cuts();
    assert!(table.move_column_down(0));
    table.set_cell(0, 0, "12");
    assert_eq!(table.rows[0].cells, ["12", "A"]);
    assert!(table.rows[0].static_value);
    table.set_static(0, false);
    assert_eq!(table.rows[0].cells, ["10", "A"]);
    assert!(!table.rows[0].static_value);
    table.set_cell(9, 0, "no such row");
    table.set_cell(0, 9, "no such column");
    assert_eq!(table.rows[0].cells, ["10", "A"]);
}

#[test]
fn a_row_of_the_user_can_go_and_a_row_of_the_source_stays() {
    let mut table = cuts();
    table.insert_row_after(0);
    table.set_static(1, true);
    assert!(!table.rows[1].static_value, "it has no source");
    assert_eq!(first_cells(&table), ["A", "", "B"]);
    assert!(!table.remove_row(0) && !table.remove_row(9) && table.remove_row(1));
    assert_eq!(first_cells(&table), ["A", "B"]);
}

#[test]
fn a_sort_compares_numbers_as_numbers() {
    let mut table = cuts();
    let by_length = |ascending| GuiTableSortKey {
        column_index: 1,
        ascending,
    };
    table.sort_rows(&[by_length(true)]);
    assert_eq!(first_cells(&table), ["B", "A"]);
    table.sort_rows(&[by_length(false)]);
    assert_eq!(first_cells(&table), ["A", "B"]);
    table.sort_rows(&[]);
    assert_eq!(first_cells(&table), ["A", "B"]);
}

#[test]
fn a_sort_has_one_order_for_numbers_and_texts() {
    let mut table = Table::empty("TABLE", [0.; 2], 1, 40);
    // "2a" is after "10" as a text, and 9 is before 10 as a number.
    let cells = ["10", "2a", "9", "", "b"];
    for (index, row) in table.rows.iter_mut().enumerate() {
        row.cells[0] = cells[index % cells.len()].into();
    }
    table.sort_rows(&[GuiTableSortKey {
        column_index: 0,
        ascending: true,
    }]);
    let mut order = first_cells(&table);
    order.dedup();
    assert_eq!(order, ["9", "10", "", "2a", "b"]);
}

#[test]
fn each_column_has_its_own_label() {
    let mut table = Table::empty("TABLE", [0.; 2], 3, 0);
    for (column, heading) in table.columns.iter_mut().zip(["Item", " ", "Item"]) {
        column.heading = heading.into();
    }
    assert_eq!(table.column_labels(), ["Item", "Column 2", "Item (3)"]);
}

#[test]
fn a_unit_without_fractions_makes_the_format_decimal() {
    let mut format = GuiTableColumnUnitFormat::default();
    format.set_format(GuiTableNumberFormat::FractionHorizontal);
    assert!(format.fractional_scale_enabled());
    assert_eq!(format.precision, "1/16");
    format.set_units(GuiTableLengthUnit::Millimeters);
    assert!(!format.format_enabled() && !format.fractional_scale_enabled());
    assert_eq!(format.format, GuiTableNumberFormat::Decimal);
    assert_eq!(format.precision, "0.12");
}

#[test]
fn a_table_is_the_same_after_its_json_form() {
    let mut table = cuts();
    table.rotate_by(-90);
    assert_eq!(table.rotation_deg, 270);
    assert_eq!(table.browser_label(), "TABLE (cuts.csv)");
    let json = serde_json::to_value(&table).unwrap();
    assert_eq!(json["source"]["kind"], "csv");
    assert_eq!(serde_json::from_value::<Table>(json).unwrap(), table);
}
