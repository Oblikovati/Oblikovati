// SPDX-License-Identifier: GPL-2.0-only
//! A workbook (Office Open XML) with one sheet that has a table, for example a bill of materials.

use crate::runtime::shell_actions::parameters::escaped;
use oblikovati_gui::GuiBillExportOptions;
use std::io::{Cursor, Write};
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

const HEAD: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#;
const MAIN: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const LINKS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const PACKAGE: &str = "http://schemas.openxmlformats.org/package/2006";
const TYPE: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml";
/// The type of the main part of a workbook.
pub(in crate::runtime) const PLAIN: &str =
    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml";
/// A workbook that can have macros. This one has none.
pub(in crate::runtime) const WITH_MACROS: &str =
    "application/vnd.ms-excel.sheet.macroEnabled.main+xml";
/// The size of a sheet: columns and rows.
const LIMITS: [usize; 2] = [16_384, 1_048_576];
/// Characters that the name of a sheet cannot have.
const NOT_IN_NAMES: [char; 7] = ['[', ']', ':', '*', '?', '/', '\\'];

/// Each line has the same number of cells. The names of the columns are the first line, or the second
/// one below a title.
pub(in crate::runtime) fn contents(
    lines: &[Vec<&str>],
    options: &GuiBillExportOptions,
    main_type: &str,
) -> Result<Vec<u8>, String> {
    refuse_template(&options.template)?;
    let name = sheet_name(&options.table_name)?;
    let start = cell_place(&options.starting_cell)?;
    let sheet_xml = sheet(lines, start, options)?;
    package(&workbook_parts(main_type, name, sheet_xml))
}

fn workbook_parts(main_type: &str, name: &str, sheet_xml: String) -> [(&'static str, String); 6] {
    let main = links(&[("officeDocument", "xl/workbook.xml")]);
    let parts = links(&[
        ("worksheet", "worksheets/sheet1.xml"),
        ("styles", "styles.xml"),
    ]);
    [
        ("[Content_Types].xml", content_types(main_type)),
        ("_rels/.rels", main),
        ("xl/workbook.xml", workbook(name)),
        ("xl/_rels/workbook.xml.rels", parts),
        ("xl/styles.xml", styles()),
        ("xl/worksheets/sheet1.xml", sheet_xml),
    ]
}

fn refuse_template(template: &str) -> Result<(), String> {
    match template.trim().is_empty() {
        true => Ok(()),
        false => Err(format!(
            "Export template {template:?}: templates are not supported, expected an empty field"
        )),
    }
}

fn package(parts: &[(&str, String)]) -> Result<Vec<u8>, String> {
    let failed = |cause: &dyn std::fmt::Display| format!("Export workbook: {cause}");
    let mut package = ZipWriter::new(Cursor::new(Vec::new()));
    let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    for (name, text) in parts {
        let started = package.start_file(*name, stored);
        started.map_err(|cause| failed(&cause))?;
        let written = package.write_all(text.as_bytes());
        written.map_err(|cause| failed(&cause))?;
    }
    let finished = package.finish().map_err(|cause| failed(&cause))?;
    Ok(finished.into_inner())
}

fn sheet_name(name: &str) -> Result<&str, String> {
    let name = name.trim();
    let is_usable = (1..=31).contains(&name.chars().count()) && !name.contains(NOT_IN_NAMES);
    is_usable.then_some(name).ok_or_else(|| {
        format!("Export table name {name:?}: expected 1 to 31 characters without []:*?/\\")
    })
}

/// The column and the row of "B3", both from zero.
fn cell_place(cell: &str) -> Result<[usize; 2], String> {
    let cell = cell.trim();
    let digits = cell.find(|it: char| it.is_ascii_digit());
    let (letters, row) = cell.split_at(digits.unwrap_or(cell.len()));
    let column = letters.chars().try_fold(0_usize, |sum, letter| {
        let value = letter.to_digit(36).filter(|value| *value >= 10)?;
        let sum = sum * 26 + value as usize - 9;
        (sum <= LIMITS[0]).then_some(sum)
    });
    let row = row.parse().ok().filter(|row| (1..=LIMITS[1]).contains(row));
    let place = column.zip(row).and_then(|(column, row)| {
        let column = column.checked_sub(1)?;
        Some([column, row - 1])
    });
    place.ok_or_else(|| format!("Export starting cell {cell:?}: expected a cell such as \"A1\""))
}

fn column_letters(column: usize) -> String {
    let last = char::from(b'A' + (column % 26) as u8);
    let mut letters = match column / 26 {
        0 => String::new(),
        before => column_letters(before - 1),
    };
    letters.push(last);
    letters
}

fn sheet(
    lines: &[Vec<&str>],
    start: [usize; 2],
    options: &GuiBillExportOptions,
) -> Result<String, String> {
    check_sheet_bounds(lines, start, &options.starting_cell)?;
    let rows: String = lines
        .iter()
        .enumerate()
        .map(|(index, cells)| sheet_row(cells, index, start, options))
        .collect();
    let widths = match options.fits_columns {
        true => widths(lines, start[0]),
        false => String::new(),
    };
    Ok(format!(
        r#"{HEAD}<worksheet xmlns="{MAIN}">{widths}<sheetData>{rows}</sheetData></worksheet>"#
    ))
}

fn check_sheet_bounds(
    lines: &[Vec<&str>],
    [column, row]: [usize; 2],
    starting_cell: &str,
) -> Result<(), String> {
    if column + lines[0].len() > LIMITS[0] || row + lines.len() > LIMITS[1] {
        return Err(format!(
            "Export starting cell {starting_cell:?}: expected a cell that leaves space for {} rows",
            lines.len()
        ));
    }
    Ok(())
}

/// The line at `index`. The title and the names of the columns have the style of a head.
fn sheet_row(
    cells: &[&str],
    index: usize,
    [column, row]: [usize; 2],
    options: &GuiBillExportOptions,
) -> String {
    let number = row + index + 1;
    let last_head = usize::from(options.includes_title);
    let style = match options.formats_cells {
        false => 0,
        true if index <= last_head => 1,
        true => 2,
    };
    let cells = cells.iter().enumerate().map(|(offset, text)| {
        let place = format!("{}{number}", column_letters(column + offset));
        cell(&place, style, text, options.forces_text)
    });
    format!(r#"<row r="{number}">{}</row>"#, cells.collect::<String>())
}

fn cell(place: &str, style: usize, text: &str, forces_text: bool) -> String {
    if !forces_text && is_number(text) {
        return format!(r#"<c r="{place}" s="{style}"><v>{text}</v></c>"#);
    }
    // XML 1.0 has no control characters.
    let text = text.replace(
        |it: char| it.is_control() && !matches!(it, '\t' | '\n' | '\r'),
        " ",
    );
    let text = escaped(&text);
    format!(
        r#"<c r="{place}" s="{style}" t="inlineStr"><is><t xml:space="preserve">{text}</t></is></c>"#
    )
}

/// "007" and "1.10" are names and not numbers: a number would lose their zeros.
fn is_number(text: &str) -> bool {
    let value = text.parse::<f64>().ok().filter(|value| value.is_finite());
    value.is_some_and(|value| value.to_string() == text)
}

/// Each column gets the width of its longest text in characters.
fn widths(lines: &[Vec<&str>], first: usize) -> String {
    let columns = (0..lines[0].len()).map(|offset| {
        let lengths = lines.iter().map(|cells| cells[offset].chars().count());
        // 255 is the largest width of a column in a sheet.
        let width = (lengths.max().unwrap_or(0) + 2).min(255);
        let number = first + offset + 1;
        format!(r#"<col min="{number}" max="{number}" width="{width}" customWidth="1"/>"#)
    });
    format!("<cols>{}</cols>", columns.collect::<String>())
}

fn workbook(name: &str) -> String {
    let name = escaped(name);
    format!(
        r#"{HEAD}<workbook xmlns="{MAIN}" xmlns:r="{LINKS}"><sheets><sheet name="{name}" sheetId="1" r:id="rId1"/></sheets></workbook>"#
    )
}

fn links(targets: &[(&str, &str)]) -> String {
    let links = targets.iter().enumerate().map(|(index, (kind, target))| {
        let id = index + 1;
        format!(r#"<Relationship Id="rId{id}" Type="{LINKS}/{kind}" Target="{target}"/>"#)
    });
    let links: String = links.collect();
    format!(r#"{HEAD}<Relationships xmlns="{PACKAGE}/relationships">{links}</Relationships>"#)
}

fn content_types(main_type: &str) -> String {
    let parts = [
        ("/xl/workbook.xml", main_type.to_owned()),
        ("/xl/worksheets/sheet1.xml", format!("{TYPE}.worksheet+xml")),
        ("/xl/styles.xml", format!("{TYPE}.styles+xml")),
    ];
    let parts =
        parts.map(|(part, kind)| format!(r#"<Override PartName="{part}" ContentType="{kind}"/>"#));
    let parts = parts.concat();
    let links = "application/vnd.openxmlformats-package.relationships+xml";
    format!(
        r#"{HEAD}<Types xmlns="{PACKAGE}/content-types"><Default Extension="rels" ContentType="{links}"/><Default Extension="xml" ContentType="application/xml"/>{parts}</Types>"#
    )
}

/// Style 0 is plain, 1 is a bold head with a frame, and 2 is a cell with a frame.
fn styles() -> String {
    let side = |name: &str| format!(r#"<{name} style="thin"><color auto="1"/></{name}>"#);
    let frame = ["left", "right", "top", "bottom"].map(side).concat();
    let font = r#"<sz val="11"/><name val="Calibri"/>"#;
    let style = |font: usize, border: usize| {
        format!(
            r#"<xf numFmtId="0" fontId="{font}" fillId="0" borderId="{border}" xfId="0" applyFont="1" applyBorder="1"/>"#
        )
    };
    let (plain, head, cell) = (style(0, 0), style(1, 1), style(0, 1));
    format!(
        r#"{HEAD}<styleSheet xmlns="{MAIN}"><fonts count="2"><font>{font}</font><font><b/>{font}</font></fonts><fills count="2"><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="gray125"/></fill></fills><borders count="2"><border><left/><right/><top/><bottom/><diagonal/></border><border>{frame}<diagonal/></border></borders><cellStyleXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/></cellStyleXfs><cellXfs count="3">{plain}{head}{cell}</cellXfs></styleSheet>"#
    )
}

#[cfg(test)]
#[path = "workbook_tests.rs"]
mod tests;
