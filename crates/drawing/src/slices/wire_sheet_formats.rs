// SPDX-License-Identifier: GPL-2.0-only
//! Sheet format (`defineSheetFormat`, `addSheetUsingFormat`) and DXF export wire handlers (#4301).

use crate::{
    model::{DrawingDocument, DrawingSheetFormat, DrawingSheetRecipe},
    models::DrawingModels,
    slices::{
        DrawingSheetModel,
        wire::{decode_json, encode_json, wire_err},
        wire_dxf::build_active_sheet_dxf,
        wire_sheets::{list_sheets_result, to_sheet_info},
    },
};
use oblikovati_api::wire::{
    AddSheetUsingFormatArgs, DefineSheetFormatArgs, ExportDrawingDXFArgs, ExportDrawingDXFResult,
    METHOD_DRAWING_ADD_SHEET_USING_FORMAT, METHOD_DRAWING_DEFINE_SHEET_FORMAT,
    METHOD_DRAWING_EXPORT_DXF, SheetResult,
};
use oblikovati_foundation::DomainError;
use std::{fs, path::Path};

/// Dispatch read-only `drawing.exportDXF` wire query against `doc`.
pub(super) fn try_dispatch_sheet_format_query(
    doc: &DrawingDocument,
    models: &DrawingModels<'_>,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    if method == METHOD_DRAWING_EXPORT_DXF {
        let model = DrawingSheetModel::of_sheet(doc, models.clone());
        return Some(export_dxf(doc, &model, json));
    }
    None
}

/// Dispatch `drawing.defineSheetFormat` and `drawing.addSheetUsingFormat` mutations.
pub(super) fn try_dispatch_sheet_formats(
    doc: &mut DrawingDocument,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_DRAWING_DEFINE_SHEET_FORMAT => handle_define_sheet_format(doc, json),
        METHOD_DRAWING_ADD_SHEET_USING_FORMAT => handle_add_sheet_using_format(doc, json),
        _ => return None,
    })
}

fn handle_define_sheet_format(
    doc: &mut DrawingDocument,
    json: &str,
) -> Result<String, DomainError> {
    let args: DefineSheetFormatArgs = decode_json(METHOD_DRAWING_DEFINE_SHEET_FORMAT, json)?;
    let err = |e| wire_err("defineSheetFormat", e);
    let paper = DrawingSheetRecipe::with_paper(
        &args.name,
        &args.size,
        &args.orientation,
        [args.width_mm, args.height_mm],
    )
    .map_err(err)?;
    let zones = [args.h_zones, args.v_zones];
    let labels = [args.h_label_mode.as_str(), args.v_label_mode.as_str()];
    let format =
        DrawingSheetFormat::new(paper, zones, labels, &args.title_block_location).map_err(err)?;
    doc.define_sheet_format(format).map_err(err)?;
    encode_json(&list_sheets_result(doc)?)
}

fn handle_add_sheet_using_format(
    doc: &mut DrawingDocument,
    json: &str,
) -> Result<String, DomainError> {
    let args: AddSheetUsingFormatArgs = decode_json(METHOD_DRAWING_ADD_SHEET_USING_FORMAT, json)?;
    let name = next_unique_sheet_name(doc, args.name);
    doc.add_sheet_using_format(&name, &args.format)
        .map_err(|e| wire_err("addSheetUsingFormat", e))?;
    let idx = doc.active_sheet();
    encode_json(&SheetResult {
        sheet: to_sheet_info(&doc.sheets()[idx], true)?,
    })
}

fn next_unique_sheet_name(doc: &DrawingDocument, requested: String) -> String {
    if !requested.is_empty() {
        return requested;
    }
    let mut index = doc.sheets().len() + 1;
    loop {
        let candidate = format!("Sheet:{index}");
        if doc.sheet_index(&candidate).is_err() {
            return candidate;
        }
        index += 1;
    }
}

pub(super) fn export_dxf(
    doc: &DrawingDocument,
    model: &DrawingSheetModel<'_>,
    json: &str,
) -> Result<String, DomainError> {
    let args: ExportDrawingDXFArgs = decode_json(METHOD_DRAWING_EXPORT_DXF, json)?;
    require_dxf_export_ready(&args.path, model)?;
    let exported = build_active_sheet_dxf(doc, model, &args.version)?;
    write_dxf_file(&args.path, &exported.content)?;
    encode_json(&ExportDrawingDXFResult {
        path: args.path,
        entities: exported.entity_count as i64,
    })
}

fn require_dxf_export_ready(path: &str, model: &DrawingSheetModel<'_>) -> Result<(), DomainError> {
    if path.trim().is_empty() {
        return Err(wire_err(
            "exportDXF",
            format!("non-empty DXF file path, got {path:?}"),
        ));
    }
    // A file cannot tell its reader that a view is missing.
    if let Some(cause) = model.projected.iter().find_map(|s| s.as_ref().err()) {
        return Err(wire_err(
            "exportDXF",
            format!("views that show their models: {cause}"),
        ));
    }
    Ok(())
}

fn write_dxf_file(path: &str, content: &str) -> Result<(), DomainError> {
    let target = Path::new(path);
    if let Some(parent) = target.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|e| {
            wire_err(
                "exportDXF",
                format!("creatable parent directory for {path:?}: {e}"),
            )
        })?;
    }
    fs::write(target, content)
        .map_err(|e| wire_err("exportDXF", format!("writable DXF file {path:?}: {e}")))
}
