// SPDX-License-Identifier: GPL-2.0-only
//! OK in the panel of the General Table command.

use super::PanelInput;
use crate::{
    model::{DrawingDocument, DrawingGeneralTableDefinition, TableFirstRow, TableHeadingPlacement},
    slices::wire::wire_err,
};
use oblikovati_foundation::DomainError;

/// The largest table of the panel; a count above it is an input error.
const LARGEST_COUNT: usize = 1000;

pub(super) fn add_table(
    doc: &mut DrawingDocument,
    input: &PanelInput,
    source: Option<&str>,
) -> Result<String, DomainError> {
    let mut table = new_table(input, source)?;
    let title = input.shown("title")?.trim();
    if !title.is_empty() {
        table.title = title.to_owned();
    }
    table.heading_placement = heading(input.shown("heading")?)?;
    let sheet = doc.active_sheet();
    let name = doc.add_general_table(sheet, table);
    let name = name.map_err(|cause| wire_err("generalTable", cause))?;
    Ok(format!("Added table {name}"))
}

fn new_table(
    input: &PanelInput,
    source: Option<&str>,
) -> Result<DrawingGeneralTableDefinition, DomainError> {
    let origin = input.point("location")?;
    let path = input.shown("source")?.trim();
    if path.is_empty() {
        let [columns, rows] = [count(input, "columns", 1)?, count(input, "rows", 0)?];
        return Ok(DrawingGeneralTableDefinition::empty(
            "", origin, columns, rows,
        ));
    }
    let expected = || format!("the text of the CSV file {path:?}");
    let source = source.ok_or_else(|| wire_err("generalTable", expected()))?;
    let first_row = match input.is_checked("first_row_headings")? {
        true => TableFirstRow::Headings,
        false => TableFirstRow::Skipped,
    };
    let table = DrawingGeneralTableDefinition::from_csv("", origin, path, source, first_row);
    table.map_err(|cause| wire_err("generalTable", cause))
}

fn count(input: &PanelInput, id: &str, least: usize) -> Result<usize, DomainError> {
    let expected = format!("a whole number from {least} to {LARGEST_COUNT}");
    let count: usize = input.number(id, &expected)?;
    if (least..=LARGEST_COUNT).contains(&count) {
        return Ok(count);
    }
    Err(wire_err(id, format!("{expected}, got {count}")))
}

pub(in crate::slices) const HEADINGS: &[&str] = &["Top", "Bottom", "No Heading"];

fn heading_label(placement: TableHeadingPlacement) -> &'static str {
    match placement {
        TableHeadingPlacement::Top => HEADINGS[0],
        TableHeadingPlacement::Bottom => HEADINGS[1],
        TableHeadingPlacement::None => HEADINGS[2],
    }
}

fn heading(choice: &str) -> Result<TableHeadingPlacement, DomainError> {
    use TableHeadingPlacement as P;
    let mut placements = [P::Top, P::Bottom, P::None].into_iter();
    let found = placements.find(|placement| heading_label(*placement) == choice);
    found.ok_or_else(|| wire_err("heading", format!("one of {HEADINGS:?}, got {choice:?}")))
}
