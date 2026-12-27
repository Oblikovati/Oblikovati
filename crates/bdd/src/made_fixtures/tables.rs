// SPDX-License-Identifier: GPL-2.0-only
//! The workbook of the `points-import` scenarios and the line type files of `geometry-format`.

use std::io::{Cursor, Write as _};

/// Points in millimeters, without a header row.
const POINTS: [[u32; 2]; 3] = [[0, 0], [10, 0], [10, 5]];

const BORDER: &str = "12.7,-6.35,12.7,-6.35,0,-6.35";
const CENTER: &str = "31.75,-6.35,6.35,-6.35";

/// Line types with a half and a double size, in the order that the scenario records.
const SIZED_LINE_TYPES: [&str; 8] = [
    "BORDER", "CENTER", "DASHDOT", "DASHED", "DIVIDE", "DOT", "HIDDEN", "PHANTOM",
];

const CONTENT_TYPES: &str = r#"<?xml version="1.0" encoding="UTF-8"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/></Types>"#;
const PACKAGE_LINKS: &str = r#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#;
const WORKBOOK: &str = r#"<?xml version="1.0" encoding="UTF-8"?><workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Coordinates" sheetId="1" r:id="rId1"/></sheets></workbook>"#;
const WORKBOOK_LINKS: &str = r#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/></Relationships>"#;

/// One sheet with the name `Coordinates` and one row for each point.
pub(super) fn three_points_workbook() -> Vec<u8> {
    let parts = [
        ("[Content_Types].xml", CONTENT_TYPES.to_owned()),
        ("_rels/.rels", PACKAGE_LINKS.to_owned()),
        ("xl/workbook.xml", WORKBOOK.to_owned()),
        ("xl/_rels/workbook.xml.rels", WORKBOOK_LINKS.to_owned()),
        ("xl/worksheets/sheet1.xml", coordinate_sheet()),
    ];
    let mut package = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for (name, text) in parts {
        let started = package.start_file(name, stored);
        started.expect("a package in memory accepts a new part");
        let written = package.write_all(text.as_bytes());
        written.expect("a package in memory accepts the text of a part");
    }
    let finished = package.finish();
    finished.expect("a package in memory can end").into_inner()
}

fn coordinate_sheet() -> String {
    let rows = POINTS.iter().enumerate().map(|(index, [x, y])| {
        let row = index + 1;
        format!(r#"<row r="{row}"><c r="A{row}"><v>{x}</v></c><c r="B{row}"><v>{y}</v></c></row>"#)
    });
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData>{}</sheetData></worksheet>"#,
        rows.collect::<String>()
    )
}

pub(super) fn border_and_center() -> Vec<u8> {
    let text = definition("BORDER", BORDER) + &definition("CENTER", CENTER);
    text.into_bytes()
}

/// The 38 names of the recorded list, from BORDER through `ACAD_ISO15W100`. The scenario reads
/// only the names, thus all entries have the same pattern.
pub(super) fn line_type_inventory() -> Vec<u8> {
    let sized = SIZED_LINE_TYPES
        .iter()
        .flat_map(|name| ["", "2", "X2"].map(|size| definition(&format!("{name}{size}"), BORDER)));
    let iso = (2..=15).map(|number| definition(&format!("ACAD_ISO{number:02}W100"), BORDER));
    sized.chain(iso).collect::<String>().into_bytes()
}

fn definition(name: &str, pattern: &str) -> String {
    format!("*{name},{name} test pattern\nA,{pattern}\n")
}
