// SPDX-License-Identifier: GPL-2.0-only
//! `drawingAnnotations.addCustomTable`: a table with the cells of the request, or with the rows of
//! a file (#4399).

use super::{
    DrawingCommandSlice,
    wire::{decode_json, wire_err},
    wire_sheets::annotation_reply,
};
use crate::{
    model::{
        DrawingAnnotationDefinition, DrawingDocument, DrawingGeneralTableDefinition, TableFirstRow,
        TableRowDefinition,
    },
    models::DrawingModels,
};
use oblikovati_api::wire::{AddCustomTableArgs, METHOD_DRAWING_ANNOTATIONS_ADD_CUSTOM_TABLE};
use oblikovati_foundation::DomainError;

const SUBJECT: &str = "addCustomTable";

/// Add a table that is not linked to a file. Only the host can read a file.
pub(super) fn handle_add_custom_table(
    doc: &mut DrawingDocument,
    json: &str,
) -> Result<String, DomainError> {
    let args = decode(json)?;
    if let Some(source) = &args.source {
        let msg = format!("the text of the file {:?}, got none", source.path);
        return Err(wire_err(SUBJECT, msg));
    }
    let title = args.title.trim().to_owned();
    let headers = args.headers.unwrap_or_default();
    let rows = args.rows.unwrap_or_default();
    let origin = [args.xmm, args.ymm];
    if title.is_empty() {
        return add_untitled_table(doc, &args.name, origin, headers, rows);
    }
    add_titled_table(doc, args.name, title, origin, headers, rows)
}

fn add_untitled_table(
    doc: &mut DrawingDocument,
    name: &str,
    origin: [f64; 2],
    headers: Vec<String>,
    rows: Vec<Option<Vec<String>>>,
) -> Result<String, DomainError> {
    let added = doc
        .add_custom_table(name, origin, headers, rows)
        .map_err(|e| wire_err(SUBJECT, e))?;
    annotation_reply(doc, &DrawingModels::default(), &added)
}

fn add_titled_table(
    doc: &mut DrawingDocument,
    name: String,
    title: String,
    origin: [f64; 2],
    headers: Vec<String>,
    rows: Vec<Option<Vec<String>>>,
) -> Result<String, DomainError> {
    let rows = rows.into_iter().map(Option::unwrap_or_default).collect();
    let mut table = authored(origin, headers, rows)?;
    (table.name, table.title) = (name, title);
    add(doc, table)
}

/// The cells of the request in a table that can have a title.
fn authored(
    origin: [f64; 2],
    headers: Vec<String>,
    rows: Vec<Vec<String>>,
) -> Result<DrawingGeneralTableDefinition, DomainError> {
    if headers.is_empty() {
        return Err(wire_err(
            SUBJECT,
            "headers with at least one column, got []",
        ));
    }
    let mut table = DrawingGeneralTableDefinition::empty("", origin, headers.len(), rows.len());
    for (column, heading) in table.columns.iter_mut().zip(headers) {
        column.heading = heading;
    }
    for (row, cells) in table.rows.iter_mut().zip(rows) {
        put_cells(row, cells)?;
    }
    Ok(table)
}

fn put_cells(row: &mut TableRowDefinition, mut cells: Vec<String>) -> Result<(), DomainError> {
    let columns = row.cells.len();
    if cells.len() > columns {
        let expected = format!("rows with at most {columns} cells");
        return Err(wire_err(SUBJECT, format!("{expected}, got {cells:?}")));
    }
    cells.resize(columns, String::new());
    row.cells = cells;
    Ok(())
}

fn add(
    doc: &mut DrawingDocument,
    table: DrawingGeneralTableDefinition,
) -> Result<String, DomainError> {
    let sheet = doc.active_sheet();
    let name = doc.add_general_table(sheet, table);
    let name = name.map_err(|cause| wire_err(SUBJECT, cause))?;
    let missing = || wire_err(SUBJECT, format!("the new table {name:?} on the sheet"));
    let added = doc.general_table(sheet, &name).ok_or_else(missing)?;
    let added = DrawingAnnotationDefinition::GeneralTable(Box::new(added.clone()));
    annotation_reply(doc, &DrawingModels::default(), &added)
}

fn decode(json: &str) -> Result<AddCustomTableArgs, DomainError> {
    decode_json(METHOD_DRAWING_ANNOTATIONS_ADD_CUSTOM_TABLE, json)
}

impl DrawingCommandSlice {
    /// The file that a request for a custom table names as the source of its rows.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::DrawingCommandSlice;
    /// let linked = r#"{"xmm":20,"ymm":200,"headers":null,"source":{"path":"cuts.csv"}}"#;
    /// let file = DrawingCommandSlice::custom_table_file(linked).unwrap();
    /// assert_eq!(file.as_deref(), Some("cuts.csv"));
    /// ```
    pub fn custom_table_file(json: &str) -> Result<Option<String>, DomainError> {
        let args = decode(json)?;
        let Some(source) = args.source else {
            return Ok(None);
        };
        let [headers, rows] = [
            args.headers.map_or(0, |it| it.len()),
            args.rows.map_or(0, |it| it.len()),
        ];
        if headers + rows > 0 {
            let expected = "a source without headers and rows";
            let got = format!("{headers} headers and {rows} rows");
            return Err(wire_err(SUBJECT, format!("{expected}, got {got}")));
        }
        Ok(Some(source.path))
    }

    /// Add the custom table of a request with the rows of its file, whose text is `content`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// let linked = r#"{"xmm":20,"ymm":200,"headers":null,"source":{"path":"cuts.csv"}}"#;
    /// let mut drawing = DrawingDocument::new();
    /// let reply = DrawingCommandSlice::add_linked_table(&mut drawing, linked, "Rail,40");
    /// assert!(reply.unwrap().contains("\"rowCount\":1"));
    /// ```
    pub fn add_linked_table(
        doc: &mut DrawingDocument,
        json: &str,
        content: &str,
    ) -> Result<String, DomainError> {
        let args = decode(json)?;
        let source = args
            .source
            .ok_or_else(|| wire_err(SUBJECT, "a source with the path of a file, got none"))?;
        Self::check_table_source(&source.path, content)?;
        let mut table = build_linked_table(args.name, [args.xmm, args.ymm], *source, content)?;
        table.title = args.title.trim().to_owned();
        table.show_title = !table.title.is_empty();
        add(doc, table)
    }
}

fn build_linked_table(
    name: String,
    origin: [f64; 2],
    source: oblikovati_api::wire::CustomTableSource,
    content: &str,
) -> Result<DrawingGeneralTableDefinition, DomainError> {
    let first_row = if source.first_row_headers {
        TableFirstRow::Headings
    } else {
        TableFirstRow::Data
    };
    DrawingGeneralTableDefinition::from_csv(name, origin, source.path, content, first_row)
        .map_err(|e| wire_err(SUBJECT, e))
}

#[cfg(test)]
#[path = "wire_custom_table_tests.rs"]
mod tests;
