// SPDX-License-Identifier: GPL-2.0-only
//! The positions that a workbook gives, and the rows that it cannot give (#4430).

use super::read_point_rows;
use std::io::{Cursor, Write};
use zip::{ZipWriter, write::SimpleFileOptions};

/// A workbook whose first sheet has these rows of XML.
pub(crate) fn workbook(rows: &str) -> Vec<u8> {
    let links = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
    let parts = [
        (
            "xl/workbook.xml",
            format!(r#"<workbook xmlns:r="{links}"><sheets><sheet name="Second" sheetId="2" r:id="r7"/></sheets></workbook>"#),
        ),
        (
            "xl/_rels/workbook.xml.rels",
            r#"<Relationships><Relationship Id="r7" Target="worksheets/sheet3.xml"/></Relationships>"#.into(),
        ),
        (
            "xl/worksheets/sheet3.xml",
            format!("<worksheet><sheetData>{rows}</sheetData></worksheet>"),
        ),
    ];
    let mut package = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, text) in parts {
        package
            .start_file(name, SimpleFileOptions::default())
            .unwrap();
        package.write_all(text.as_bytes()).unwrap();
    }
    package.finish().unwrap().into_inner()
}

/// Rows with two numbers in the columns A and B.
pub(crate) fn number_rows(points: &[[f64; 2]]) -> String {
    let rows = points.iter().enumerate().map(|(index, [x, y])| {
        let row = index + 1;
        format!(
            r#"<row r="{row}"><c r="A{row}"><v>{x}</v></c><c r="B{row}" t="n"><v>{y}</v></c></row>"#
        )
    });
    rows.collect()
}

#[test]
fn each_row_of_the_first_sheet_is_a_position() {
    let points = [[0.0, 0.0], [10.0, 0.0], [10.0, 5.5]];
    assert_eq!(
        read_point_rows(&workbook(&number_rows(&points))).unwrap(),
        points
    );
}

#[test]
fn an_empty_row_and_the_other_columns_have_no_effect() {
    let rows = r#"<row/><row><c><v>1</v></c><c><v>2</v></c><c t="s"><v>0</v></c></row><row r="9"><c r="AA9"><v>4</v></c></row>"#;
    assert_eq!(read_point_rows(&workbook(rows)).unwrap(), [[1.0, 2.0]]);
}

#[test]
fn a_row_without_two_numbers_is_refused_with_its_number() {
    let refused = |rows: &str| read_point_rows(&workbook(rows)).unwrap_err();
    let one = refused(r#"<row r="4"><c r="B4"><v>1</v></c></row>"#);
    assert!(one.contains("row 4") && one.contains("only one"), "{one}");
    let text = refused(r#"<row><c t="inlineStr"><is><t>mm</t></is></c></row>"#);
    assert!(text.contains("row 1") && text.contains("text"), "{text}");
    assert!(refused("").contains("empty sheet"));
}

#[test]
fn a_file_that_is_not_a_workbook_is_refused() {
    let refused = read_point_rows(b"0,0").unwrap_err();
    assert!(refused.contains("expected a workbook"), "{refused}");
}
