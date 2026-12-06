// SPDX-License-Identifier: GPL-2.0-only
//! Sheet, drafting-style, and annotation wire handlers for the Drawing Bounded Context.

use crate::{
    model::{DRAWING_STANDARD_PRESETS, DrawingDocument, DrawingSheetRecipe},
    slices::wire::{decode_json, encode_json, wire_err},
};
use oblikovati_api::wire::{
    AddDefaultBorderArgs, AddDrawingNoteArgs, AddSheetArgs, AnnotationResult, DeleteAnnotationArgs,
    DrawingAnnotationInfo, ListDrawingAnnotationsResult, ListSheetsResult, ListStandardsResult,
    METHOD_DRAWING_ADD_DEFAULT_BORDER, METHOD_DRAWING_ADD_SHEET,
    METHOD_DRAWING_ANNOTATIONS_ADD_NOTE, METHOD_DRAWING_ANNOTATIONS_DELETE,
    METHOD_DRAWING_ANNOTATIONS_LIST, METHOD_DRAWING_LIST_SHEETS, METHOD_DRAWING_REMOVE_SHEET,
    METHOD_DRAWING_SET_ACTIVE_SHEET, METHOD_DRAWING_SET_SHEET_REVISION,
    METHOD_DRAWING_SET_TITLE_BLOCK, METHOD_DRAWING_STYLES_GET_ACTIVE_STYLE,
    METHOD_DRAWING_STYLES_LIST_STANDARDS, METHOD_DRAWING_STYLES_SET_STANDARD, RemoveSheetArgs,
    SetActiveSheetArgs, SetSheetRevisionArgs, SetStandardArgs, SetTitleBlockArgs, SheetInfo,
    SheetResult,
};
use oblikovati_foundation::DomainError;

pub(super) fn dispatch_sheet_wire(
    doc: &mut DrawingDocument,
    method: &str,
    json: &str,
) -> Result<String, DomainError> {
    match method {
        METHOD_DRAWING_LIST_SHEETS => encode_json(&list_sheets_result(doc)?),
        METHOD_DRAWING_ADD_SHEET => handle_add_sheet(doc, json),
        METHOD_DRAWING_REMOVE_SHEET => handle_remove_sheet(doc, json),
        METHOD_DRAWING_SET_ACTIVE_SHEET => handle_set_active_sheet(doc, json),
        METHOD_DRAWING_SET_TITLE_BLOCK => handle_set_title_block(doc, json),
        METHOD_DRAWING_SET_SHEET_REVISION => handle_set_revision(doc, json),
        _ => handle_add_border(doc, json),
    }
}

pub(super) fn dispatch_style_or_annotation(
    doc: &mut DrawingDocument,
    method: &str,
    json: &str,
) -> Result<String, DomainError> {
    match method {
        METHOD_DRAWING_STYLES_LIST_STANDARDS => handle_list_standards(doc),
        METHOD_DRAWING_STYLES_GET_ACTIVE_STYLE => handle_get_style(doc),
        METHOD_DRAWING_STYLES_SET_STANDARD => handle_set_standard(doc, json),
        METHOD_DRAWING_ANNOTATIONS_ADD_NOTE => handle_add_note(doc, json),
        METHOD_DRAWING_ANNOTATIONS_LIST => handle_list_annotations(doc),
        METHOD_DRAWING_ANNOTATIONS_DELETE => handle_delete_annotation(doc, json),
        other => Err(wire_err(
            "method",
            format!("supported drawing.* wire method, got {other:?}"),
        )),
    }
}

fn handle_add_sheet(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: AddSheetArgs = decode_json(METHOD_DRAWING_ADD_SHEET, json)?;
    let name = if args.name.is_empty() {
        format!("Sheet:{}", doc.sheets().len() + 1)
    } else {
        args.name
    };
    let sheet = DrawingSheetRecipe::with_paper(
        &name,
        &args.size,
        &args.orientation,
        [args.width_mm, args.height_mm],
    )
    .map_err(|e| wire_err("addSheet", e))?;
    doc.add_sheet(sheet).map_err(|e| wire_err("addSheet", e))?;
    let idx = doc.active_sheet();
    encode_json(&SheetResult {
        sheet: to_sheet_info(&doc.sheets()[idx], true)?,
    })
}

fn handle_remove_sheet(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: RemoveSheetArgs = decode_json(METHOD_DRAWING_REMOVE_SHEET, json)?;
    doc.remove_sheet(&args.name)
        .map_err(|e| wire_err("removeSheet", e))?;
    encode_json(&list_sheets_result(doc)?)
}

fn handle_set_active_sheet(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: SetActiveSheetArgs = decode_json(METHOD_DRAWING_SET_ACTIVE_SHEET, json)?;
    let idx = doc
        .sheet_index(&args.name)
        .map_err(|e| wire_err("activeSheet", e))?;
    doc.set_active_sheet(idx)
        .map_err(|e| wire_err("activeSheet", e))?;
    encode_json(&SheetResult {
        sheet: to_sheet_info(&doc.sheets()[idx], true)?,
    })
}

fn handle_set_title_block(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: SetTitleBlockArgs = decode_json(METHOD_DRAWING_SET_TITLE_BLOCK, json)?;
    let idx = doc
        .named_or_active_sheet(&args.sheet)
        .map_err(|e| wire_err("titleBlock", e))?;
    doc.set_title_block(idx, &args.location)
        .map_err(|e| wire_err("titleBlock", e))?;
    encode_json(&SheetResult {
        sheet: to_sheet_info(&doc.sheets()[idx], idx == doc.active_sheet())?,
    })
}

fn handle_set_revision(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: SetSheetRevisionArgs = decode_json(METHOD_DRAWING_SET_SHEET_REVISION, json)?;
    let idx = doc
        .named_or_active_sheet(&args.sheet)
        .map_err(|e| wire_err("revision", e))?;
    doc.set_sheet_revision(idx, &args.revision)
        .map_err(|e| wire_err("revision", e))?;
    encode_json(&SheetResult {
        sheet: to_sheet_info(&doc.sheets()[idx], idx == doc.active_sheet())?,
    })
}

fn handle_add_border(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: AddDefaultBorderArgs = decode_json(METHOD_DRAWING_ADD_DEFAULT_BORDER, json)?;
    let idx = doc
        .named_or_active_sheet(&args.sheet)
        .map_err(|e| wire_err("border", e))?;
    doc.set_zoned_border(
        idx,
        [args.h_zones, args.v_zones],
        [&args.h_label_mode, &args.v_label_mode],
    )
    .map_err(|e| wire_err("border", e))?;
    encode_json(&SheetResult {
        sheet: to_sheet_info(&doc.sheets()[idx], idx == doc.active_sheet())?,
    })
}

fn handle_list_standards(doc: &DrawingDocument) -> Result<String, DomainError> {
    encode_json(&ListStandardsResult {
        standards: Some(
            DRAWING_STANDARD_PRESETS
                .iter()
                .map(|p| p.wire_name.into())
                .collect(),
        ),
        active: doc.standard_style().wire_name.into(),
    })
}

fn handle_get_style(doc: &DrawingDocument) -> Result<String, DomainError> {
    let s = doc.standard_style();
    encode_json(&serde_json::json!({
        "standard": s.wire_name,
        "visibleLineMm": s.visible_line_mm
    }))
}

fn handle_set_standard(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: SetStandardArgs = decode_json(METHOD_DRAWING_STYLES_SET_STANDARD, json)?;
    doc.set_drafting_standard(&args.standard)
        .map_err(|e| wire_err("standard", e))?;
    handle_get_style(doc)
}

fn handle_add_note(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: AddDrawingNoteArgs = decode_json(METHOD_DRAWING_ANNOTATIONS_ADD_NOTE, json)?;
    let added = doc
        .add_note(
            &args.name,
            [args.xmm, args.ymm],
            &args.text,
            [args.leader_xmm, args.leader_ymm],
        )
        .map_err(|e| wire_err("note", e))?;
    encode_json(&AnnotationResult {
        annotation: DrawingAnnotationInfo {
            name: added.name().into(),
            kind: "note".into(),
            ..DrawingAnnotationInfo::default()
        },
    })
}

fn handle_list_annotations(doc: &DrawingDocument) -> Result<String, DomainError> {
    let sheet = &doc.sheets()[doc.active_sheet()];
    let list = sheet
        .annotations
        .iter()
        .map(|a| DrawingAnnotationInfo {
            name: a.name().into(),
            kind: "annotation".into(),
            ..DrawingAnnotationInfo::default()
        })
        .collect();
    encode_json(&ListDrawingAnnotationsResult {
        annotations: Some(list),
    })
}

fn handle_delete_annotation(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: DeleteAnnotationArgs = decode_json(METHOD_DRAWING_ANNOTATIONS_DELETE, json)?;
    doc.remove_annotation(doc.active_sheet(), &args.name)
        .map_err(|e| wire_err("deleteAnnotation", e))?;
    encode_json(&serde_json::json!({ "deleted": args.name }))
}

fn list_sheets_result(doc: &DrawingDocument) -> Result<ListSheetsResult, DomainError> {
    let active = doc.active_sheet();
    let sheets = doc
        .sheets()
        .iter()
        .enumerate()
        .map(|(i, s)| to_sheet_info(s, i == active))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(ListSheetsResult {
        sheets: Some(sheets),
        model_reference: doc.model_reference().into(),
    })
}

fn to_sheet_info(sheet: &DrawingSheetRecipe, active: bool) -> Result<SheetInfo, DomainError> {
    let [size, orientation, _] = sheet.paper_spelling().map_err(|e| wire_err("sheet", e))?;
    let [width_mm, height_mm] = sheet.dimensions_mm().map_err(|e| wire_err("sheet", e))?;
    Ok(SheetInfo {
        name: sheet.name.clone(),
        size: size.into(),
        orientation: orientation.into(),
        width_mm,
        height_mm,
        active,
        revision: sheet.revision.clone(),
        ..SheetInfo::default()
    })
}
