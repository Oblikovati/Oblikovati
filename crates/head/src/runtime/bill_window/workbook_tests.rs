// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for bill-of-materials XLSX workbook generation.

use super::{GuiBillExportOptions, cell_place, column_letters, contents};
use std::io::{Cursor, Read};

fn part(bytes: &[u8], name: &str) -> String {
    let mut package = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut text = String::new();
    let mut part = package.by_name(name).unwrap();
    let _ = part.read_to_string(&mut text).unwrap();
    text
}

#[test]
fn a_sheet_has_numbers_and_escaped_text_from_the_starting_cell() {
    let options = GuiBillExportOptions {
        starting_cell: "b3".into(),
        table_name: "Parts & Pins".into(),
        fits_columns: true,
        ..Default::default()
    };
    let lines = [
        vec!["Item", "Part Number"],
        vec!["1", "A<B"],
        vec!["1.10", "007"],
    ];
    let bytes = contents(&lines, &options, super::PLAIN).unwrap();
    let sheet = part(&bytes, "xl/worksheets/sheet1.xml");
    for expected in [
        r#"<c r="B4" s="0"><v>1</v></c>"#,
        r#"<c r="C4" s="0" t="inlineStr"><is><t xml:space="preserve">A&lt;B</t></is></c>"#,
        r#"<t xml:space="preserve">1.10</t>"#,
        r#"<t xml:space="preserve">007</t>"#,
        r#"<col min="3" max="3" width="13" customWidth="1"/>"#,
    ] {
        assert!(sheet.contains(expected), "{expected} in {sheet}");
    }
    assert!(part(&bytes, "xl/workbook.xml").contains("Parts &amp; Pins"));
}

#[test]
fn text_and_frames_are_a_choice() {
    let options = GuiBillExportOptions {
        forces_text: true,
        formats_cells: true,
        ..Default::default()
    };
    let bytes = contents(&[vec!["QTY"], vec!["2"]], &options, super::PLAIN).unwrap();
    let sheet = part(&bytes, "xl/worksheets/sheet1.xml");
    assert!(
        sheet.contains(r#"<c r="A1" s="1" t="inlineStr">"#),
        "{sheet}"
    );
    assert!(
        sheet.contains(r#"<c r="A2" s="2" t="inlineStr">"#),
        "{sheet}"
    );
}

#[test]
fn a_wrong_option_is_refused_with_its_value() {
    let refused = |change: fn(&mut GuiBillExportOptions)| {
        let mut options = GuiBillExportOptions::default();
        change(&mut options);
        contents(&[vec!["QTY"]], &options, super::PLAIN).unwrap_err()
    };
    assert!(refused(|it| it.starting_cell = "7".into()).contains("\"7\""));
    assert!(refused(|it| it.starting_cell = "XFE1".into()).contains("XFE1"));
    assert!(refused(|it| it.table_name = "a/b".into()).contains("a/b"));
    assert!(refused(|it| it.template = "t.xlsx".into()).contains("t.xlsx"));
}

#[test]
fn the_letters_of_a_column_and_its_number_agree() {
    for (letters, column) in [("A", 0), ("Z", 25), ("AA", 26), ("XFD", 16_383)] {
        assert_eq!(column_letters(column), letters);
        assert_eq!(cell_place(&format!("{letters}9")), Ok([column, 8]));
    }
}
