// SPDX-License-Identifier: GPL-2.0-only
//! `drawing.editSheet`: the name and the paper of a sheet (#4427).

use super::{
    DrawingCommandSlice,
    wire::{decode_json, encode_json, wire_err},
    wire_sheets::to_sheet_info,
};
use crate::model::{DrawingDocument, DrawingSheetEdit, DrawingSheetRecipe};
use oblikovati_api::wire::{EditSheetArgs, METHOD_DRAWING_EDIT_SHEET, SheetResult};
use oblikovati_foundation::DomainError;

const SUBJECT: &str = "editSheet";

pub(super) fn handle_edit_sheet(
    doc: &mut DrawingDocument,
    json: &str,
) -> Result<String, DomainError> {
    let args: EditSheetArgs = decode_json(METHOD_DRAWING_EDIT_SHEET, json)?;
    let refused = |cause| wire_err(SUBJECT, cause);
    let index = doc.named_or_active_sheet(&args.sheet).map_err(refused)?;
    let edit = changed_sheet(&doc.sheets()[index], &args)?;
    doc.edit_sheet(index, edit).map_err(refused)?;
    DrawingCommandSlice::sheet_reply(doc, index)
}

/// The sheet with the fields that the request has; the other fields stay.
fn changed_sheet(
    now: &DrawingSheetRecipe,
    args: &EditSheetArgs,
) -> Result<DrawingSheetEdit, DomainError> {
    let paper = changed_paper(now, args)?;
    Ok(DrawingSheetEdit {
        name: args.name.as_deref().unwrap_or(&now.name).to_owned(),
        size: paper.size,
        size_preset: preserved_size_preset(now, &paper),
        orientation: paper.orientation,
        width_mm: paper.width_mm,
        height_mm: paper.height_mm,
        ..sheet_edit_defaults(now)
    })
}

fn preserved_size_preset(now: &DrawingSheetRecipe, paper: &DrawingSheetRecipe) -> String {
    let keeps_paper = [paper.width_mm, paper.height_mm] == [now.width_mm, now.height_mm]
        && paper.size == now.size;
    if keeps_paper {
        now.size_preset.clone()
    } else {
        String::new()
    }
}

fn sheet_edit_defaults(now: &DrawingSheetRecipe) -> DrawingSheetEdit {
    DrawingSheetEdit {
        name: now.name.clone(),
        size: now.size,
        size_preset: now.size_preset.clone(),
        orientation: now.orientation,
        width_mm: now.width_mm,
        height_mm: now.height_mm,
        revision: now.revision.clone(),
        title_block_at: now.title_block_at,
        exclude_from_count: now.exclude_from_count,
        exclude_from_printing: now.exclude_from_printing,
    }
}

fn changed_paper(
    now: &DrawingSheetRecipe,
    args: &EditSheetArgs,
) -> Result<DrawingSheetRecipe, DomainError> {
    let info = to_sheet_info(now, false)?;
    let size = args.size.as_deref().unwrap_or(&info.size);
    let lengths = [args.width_mm.as_deref(), args.height_mm.as_deref()];
    if lengths.iter().any(Option::is_some) && size != "custom" {
        let expected = "widthMm and heightMm only with the size \"custom\"";
        return Err(wire_err(SUBJECT, format!("{expected}, got {size:?}")));
    }
    let orientation = args.orientation.as_deref().unwrap_or(&info.orientation);
    let size_mm = [
        lengths[0].copied().unwrap_or(info.width_mm),
        lengths[1].copied().unwrap_or(info.height_mm),
    ];
    let paper = DrawingSheetRecipe::with_paper(&now.name, size, orientation, size_mm);
    paper.map_err(|cause| wire_err(SUBJECT, cause))
}

impl DrawingCommandSlice {
    /// The reply of a wire method that made or changed the sheet `index`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// let reply = DrawingCommandSlice::sheet_reply(&DrawingDocument::new(), 0).unwrap();
    /// assert!(reply.contains("\"active\":true"));
    /// assert!(DrawingCommandSlice::sheet_reply(&DrawingDocument::new(), 7).is_err());
    /// ```
    pub fn sheet_reply(doc: &DrawingDocument, index: usize) -> Result<String, DomainError> {
        let count = doc.sheets().len();
        let missing = || wire_err("sheet", format!("an index below {count}, got {index}"));
        let sheet = doc.sheets().get(index).ok_or_else(missing)?;
        encode_json(&SheetResult {
            sheet: to_sheet_info(sheet, index == doc.active_sheet())?,
        })
    }
}
