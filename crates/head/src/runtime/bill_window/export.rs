// SPDX-License-Identifier: GPL-2.0-only
//! The contents of an exported bill of materials: a workbook, or text with separators.

use super::workbook;
use oblikovati_command_core::BillTable;
use oblikovati_gui::{GuiBillExport, GuiBillExportOptions, GuiBillFormat};

pub(super) fn contents(table: &BillTable, export: &GuiBillExport) -> Result<Vec<u8>, String> {
    let lines = lines(table, &export.options);
    if lines[0].is_empty() {
        return Err("BOM export: no column is chosen, expected one or more columns".into());
    }
    match export.format {
        GuiBillFormat::Workbook => workbook::contents(&lines, &export.options, workbook::PLAIN),
        GuiBillFormat::TabText => Ok(separated(&lines, '\t')),
        GuiBillFormat::CommaText => Ok(separated(&lines, ',')),
    }
}

/// The names of the columns, and then one line for each row.
fn lines<'a>(table: &'a BillTable, options: &GuiBillExportOptions) -> Vec<Vec<&'a str>> {
    let goes_out = |index: &usize| !options.left_out.contains(&table.columns[*index]);
    let columns: Vec<usize> = (0..table.columns.len()).filter(goes_out).collect();
    let line = |cells: &'a [String]| {
        let cell = |index: &usize| cells.get(*index).map_or("", String::as_str);
        columns.iter().map(cell).collect()
    };
    let rows = table.rows.iter().map(|row| line(&row.cells));
    [line(&table.columns)].into_iter().chain(rows).collect()
}

/// A cell with a separator, a quote, or a line break is in quotes (RFC 4180).
pub(in crate::runtime) fn separated(lines: &[Vec<&str>], separator: char) -> Vec<u8> {
    let quoted = |cell: &&str| match cell.contains([separator, '"', '\r', '\n']) {
        true => format!("\"{}\"", cell.replace('"', "\"\"")),
        false => (*cell).to_owned(),
    };
    let line = |cells: &Vec<&str>| {
        let cells: Vec<String> = cells.iter().map(quoted).collect();
        cells.join(&separator.to_string()) + "\r\n"
    };
    lines.iter().map(line).collect::<String>().into_bytes()
}

#[cfg(test)]
mod tests {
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
}
