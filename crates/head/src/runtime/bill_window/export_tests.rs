// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for bill-of-materials text export.

use super::{BillTable, GuiBillExport, GuiBillExportOptions, GuiBillFormat, contents};
use oblikovati_command_core::{BillRow, BillView};

fn text(format: GuiBillFormat, left_out: &[&str]) -> Result<String, String> {
    let row = |cells: [&str; 2]| BillRow {
        cells: cells.map(str::to_owned).to_vec(),
        ..Default::default()
    };
    let table = BillTable {
        columns: vec!["Part Number".into(), "QTY".into()],
        rows: vec![row(["Pin, 5 \"short\"", "2"]), row(["Plate", "1"])],
        ..Default::default()
    };
    let export = GuiBillExport {
        view: BillView::Structured,
        format,
        path: String::new(),
        options: GuiBillExportOptions {
            left_out: left_out.iter().map(|it| (*it).to_owned()).collect(),
            ..Default::default()
        },
    };
    contents(&table, &export).map(|bytes| String::from_utf8(bytes).unwrap())
}

#[test]
fn only_a_cell_with_the_separator_or_a_quote_is_in_quotes() {
    let comma = text(GuiBillFormat::CommaText, &[]).unwrap();
    let quoted = "\"Pin, 5 \"\"short\"\"\"";
    assert_eq!(
        comma,
        format!("Part Number,QTY\r\n{quoted},2\r\nPlate,1\r\n")
    );
    let tab = text(GuiBillFormat::TabText, &["Part Number"]).unwrap();
    assert_eq!(tab, "QTY\r\n2\r\n1\r\n");
}

#[test]
fn an_export_without_a_column_is_refused() {
    let refused = text(GuiBillFormat::TabText, &["Part Number", "QTY"]);
    assert!(refused.unwrap_err().contains("no column is chosen"));
}
