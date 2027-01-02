// SPDX-License-Identifier: GPL-2.0-only
//! Read the positions of the first sheet of a workbook (Office Open XML): one position in each row,
//! X in the first column, Y in the second one, and Z in the third one for a 3D sketch (#4430).

use std::io::{Cursor, Read};
use xml::reader::{EventReader, XmlEvent};
use zip::ZipArchive;

/// A damaged file can tell any size, thus a part of the workbook has this limit in bytes.
const PART_LIMIT: u64 = 256 << 20;
const RELATIONS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

type Workbook<'a> = ZipArchive<Cursor<&'a [u8]>>;

/// The positions in the rows of the first sheet. An empty row is left out.
///
/// # Errors
/// Refuses a file that is not a workbook, and a row that does not start with two numbers.
///
/// # Example
/// `let points = read_point_rows(&bytes)?;`
pub(crate) fn read_point_rows(bytes: &[u8]) -> Result<Vec<[f64; 2]>, String> {
    read_rows(bytes)
}

/// The positions with three numbers, as `read_point_rows`.
///
/// # Errors
/// Refuses also a row that has no number for Z.
///
/// # Example
/// `let points = read_spatial_point_rows(&bytes)?;`
pub(crate) fn read_spatial_point_rows(bytes: &[u8]) -> Result<Vec<[f64; 3]>, String> {
    read_rows(bytes)
}

fn read_rows<const N: usize>(bytes: &[u8]) -> Result<Vec<[f64; N]>, String> {
    let mut workbook = ZipArchive::new(Cursor::new(bytes))
        .map_err(|cause| format!("expected a workbook (.xlsx): {cause}"))?;
    let sheet = first_sheet(&mut workbook)?;
    let rows = sheet_rows(&part(&mut workbook, &sheet)?)?;
    let points: Result<Vec<_>, _> = rows.iter().filter_map(SheetRow::position).collect();
    let points = points?;
    if points.is_empty() {
        let expected = expected_cells(N);
        return Err(format!(
            "expected at least one row with {expected}, found an empty sheet"
        ));
    }
    Ok(points)
}

fn part(workbook: &mut Workbook<'_>, name: &str) -> Result<String, String> {
    let entry = workbook.by_name(name);
    let entry = entry.map_err(|cause| format!("workbook part {name:?}: {cause}"))?;
    let mut text = String::new();
    let read = entry.take(PART_LIMIT).read_to_string(&mut text);
    read.map_err(|cause| format!("workbook part {name:?}: {cause}"))?;
    Ok(text)
}

/// The part with the first sheet. Its name is in the relations of the workbook.
fn first_sheet(workbook: &mut Workbook<'_>) -> Result<String, String> {
    let book = part(workbook, "xl/workbook.xml")?;
    let sheet = find(&book, |tag| {
        (tag.name == "sheet").then(|| tag.value("id", Some(RELATIONS)))?
    })?;
    let sheet = sheet.ok_or("workbook: expected at least one sheet")?;
    let links = part(workbook, "xl/_rels/workbook.xml.rels")?;
    let target = find(&links, |tag| {
        let is_sheet = tag.name == "Relationship" && tag.value("Id", None)? == sheet;
        is_sheet.then(|| tag.value("Target", None))?
    })?;
    let target = target.ok_or_else(|| format!("workbook sheet {sheet:?}: expected its part"))?;
    // A target with a slash at its start is from the root of the package.
    Ok(target
        .strip_prefix('/')
        .map_or_else(|| format!("xl/{target}"), Into::into))
}

struct Tag {
    name: String,
    attributes: Vec<xml::attribute::OwnedAttribute>,
}

impl Tag {
    fn value(&self, name: &str, space: Option<&str>) -> Option<String> {
        let mut all = self.attributes.iter();
        let is_it = |it: &&xml::attribute::OwnedAttribute| {
            it.name.local_name == name && it.name.namespace.as_deref() == space
        };
        all.find(is_it).map(|found| found.value.clone())
    }
}

fn find<T>(text: &str, wanted: impl Fn(&Tag) -> Option<T>) -> Result<Option<T>, String> {
    for event in EventReader::from_str(text) {
        let event = event.map_err(|cause| format!("workbook: {cause}"))?;
        let XmlEvent::StartElement {
            name, attributes, ..
        } = event
        else {
            continue;
        };
        let tag = Tag {
            name: name.local_name,
            attributes,
        };
        if let Some(found) = wanted(&tag) {
            return Ok(Some(found));
        }
    }
    Ok(None)
}

fn expected_cells(count: usize) -> &'static str {
    match count {
        2 => "two numbers in columns A and B",
        _ => "three numbers in columns A, B, and C",
    }
}

/// The first three cells of a row. A cell is `Err` with its text when it has no number.
#[derive(Default)]
struct SheetRow {
    number: usize,
    cells: [Option<Result<f64, String>>; 3],
}

impl SheetRow {
    /// The first `N` numbers; `None` for a row without a cell there.
    fn position<const N: usize>(&self) -> Option<Result<[f64; N], String>> {
        let cells: Vec<_> = self.cells.iter().take(N).flatten().collect();
        if cells.is_empty() {
            return None;
        }
        let numbers: Result<Vec<f64>, _> = cells.into_iter().cloned().collect();
        let found = match numbers {
            Err(text) => format!("{text:?}"),
            Ok(numbers) => match numbers.try_into() {
                Ok(position) => return Some(Ok(position)),
                Err(few) => format!("only {}", ["zero", "one", "two"][few.len()]),
            },
        };
        let (row, expected) = (self.number, expected_cells(N));
        Some(Err(format!(
            "row {row}: expected {expected}, found {found}"
        )))
    }
}

/// The work of the reader: the rows, the open cell, and its text.
#[derive(Default)]
struct SheetReader {
    rows: Vec<SheetRow>,
    column: Option<usize>,
    /// The kind of the open cell; a number has none, or "n".
    kind: Option<String>,
    text: String,
}

impl SheetReader {
    fn start(&mut self, tag: &Tag) {
        match tag.name.as_str() {
            "row" => self.start_row(tag),
            "c" => {
                let next = self.column.map_or(0, |column| column + 1);
                self.column = Some(tag.value("r", None).map_or(next, |place| column_of(&place)));
                self.kind = tag.value("t", None);
                self.text.clear();
            }
            "v" | "t" => self.text.clear(),
            _ => {}
        }
    }

    fn start_row(&mut self, tag: &Tag) {
        let next = self.rows.last().map_or(1, |row| row.number + 1);
        let number = tag.value("r", None).and_then(|text| text.parse().ok());
        self.rows.push(SheetRow {
            number: number.unwrap_or(next),
            ..Default::default()
        });
        self.column = None;
    }

    fn end_cell(&mut self) {
        let text = std::mem::take(&mut self.text);
        let (Some(row), Some(column)) = (self.rows.last_mut(), self.column) else {
            return;
        };
        let Some(cell) = row
            .cells
            .get_mut(column)
            .filter(|_| !text.trim().is_empty())
        else {
            return;
        };
        let is_number = self.kind.as_deref().is_none_or(|kind| kind == "n");
        let number = text
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|it| it.is_finite() && is_number);
        *cell = Some(number.ok_or_else(|| if is_number { text } else { "text".into() }));
    }
}

/// The letters of a cell place, for example 1 for "B3". A column after the limit of a sheet is
/// far from the first three columns, thus the largest number is correct for it.
fn column_of(place: &str) -> usize {
    let letters = place.bytes().take_while(u8::is_ascii_alphabetic);
    let number = letters.fold(0_usize, |sum, letter| {
        let digit = usize::from(letter.to_ascii_uppercase() - b'A') + 1;
        sum.saturating_mul(26).saturating_add(digit)
    });
    number.saturating_sub(1)
}

fn sheet_rows(text: &str) -> Result<Vec<SheetRow>, String> {
    let mut reader = SheetReader::default();
    for event in EventReader::from_str(text) {
        match event.map_err(|cause| format!("workbook sheet: {cause}"))? {
            XmlEvent::StartElement {
                name, attributes, ..
            } => {
                reader.start(&Tag {
                    name: name.local_name,
                    attributes,
                });
            }
            XmlEvent::Characters(text) => reader.text.push_str(&text),
            XmlEvent::EndElement { name } if name.local_name == "c" => reader.end_cell(),
            _ => {}
        }
    }
    Ok(reader.rows)
}

#[cfg(test)]
#[path = "point_workbook_tests.rs"]
pub(crate) mod tests;
