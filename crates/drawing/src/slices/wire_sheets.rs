// SPDX-License-Identifier: GPL-2.0-only
//! Sheet, drafting-style, and annotation wire handlers for the Drawing Bounded Context.

use crate::{
    model::{
        DRAWING_STANDARD_PRESETS, DrawingAnnotationDefinition, DrawingCenterlines, DrawingDocument,
        DrawingOrdinateDimension, DrawingOrdinateOrigin, DrawingSheetRecipe, DrawingStandardPreset,
        drawing_view_bounds,
    },
    models::DrawingModels,
    slices::{
        wire::{decode_json, encode_json, wire_err},
        wire_sheet_edit::handle_edit_sheet,
    },
};
use oblikovati_api::{
    types::DIMENSION_INCH,
    wire::{
        AddCenterlinesArgs, AddDefaultBorderArgs, AddDrawingNoteArgs, AddSheetArgs,
        AnnotationResult, DeleteAnnotationArgs, DimensionStyleInfo, DrawingAnnotationInfo,
        LineStyleInfo, ListDrawingAnnotationsResult, ListSheetsResult, ListStandardsResult,
        METHOD_DRAWING_ADD_DEFAULT_BORDER, METHOD_DRAWING_ADD_SHEET,
        METHOD_DRAWING_ANNOTATIONS_ADD_CENTERLINES, METHOD_DRAWING_ANNOTATIONS_ADD_NOTE,
        METHOD_DRAWING_ANNOTATIONS_DELETE, METHOD_DRAWING_ANNOTATIONS_LIST,
        METHOD_DRAWING_EDIT_SHEET, METHOD_DRAWING_LIST_SHEETS, METHOD_DRAWING_REMOVE_SHEET,
        METHOD_DRAWING_SET_ACTIVE_SHEET, METHOD_DRAWING_SET_SHEET_REVISION,
        METHOD_DRAWING_SET_TITLE_BLOCK, METHOD_DRAWING_STYLES_GET_ACTIVE_STYLE,
        METHOD_DRAWING_STYLES_LIST_STANDARDS, METHOD_DRAWING_STYLES_SET_STANDARD, RemoveSheetArgs,
        SetActiveSheetArgs, SetSheetRevisionArgs, SetStandardArgs, SetTitleBlockArgs, SheetInfo,
        SheetResult, StandardStyleInfo, StandardStyleResult, TextStyleInfo,
    },
};
use oblikovati_foundation::DomainError;

pub(super) fn dispatch_read_only(
    doc: &DrawingDocument,
    models: &DrawingModels<'_>,
    method: &str,
) -> Result<String, DomainError> {
    match method {
        METHOD_DRAWING_LIST_SHEETS => encode_json(&list_sheets_result(doc)?),
        METHOD_DRAWING_STYLES_LIST_STANDARDS => handle_list_standards(doc),
        METHOD_DRAWING_STYLES_GET_ACTIVE_STYLE => handle_get_style(doc),
        METHOD_DRAWING_ANNOTATIONS_LIST => handle_list_annotations(doc, models),
        other => Err(wire_err(
            "query",
            format!("read-only drawing.* method, got {other:?}"),
        )),
    }
}

pub(super) fn dispatch_sheet_wire(
    doc: &mut DrawingDocument,
    method: &str,
    json: &str,
) -> Result<String, DomainError> {
    match method {
        METHOD_DRAWING_LIST_SHEETS => encode_json(&list_sheets_result(doc)?),
        METHOD_DRAWING_ADD_SHEET => handle_add_sheet(doc, json),
        METHOD_DRAWING_REMOVE_SHEET => handle_remove_sheet(doc, json),
        METHOD_DRAWING_EDIT_SHEET => handle_edit_sheet(doc, json),
        METHOD_DRAWING_SET_ACTIVE_SHEET => handle_set_active_sheet(doc, json),
        METHOD_DRAWING_SET_TITLE_BLOCK => handle_set_title_block(doc, json),
        METHOD_DRAWING_SET_SHEET_REVISION => handle_set_revision(doc, json),
        _ => handle_add_border(doc, json),
    }
}

pub(super) fn dispatch_style_or_annotation(
    doc: &mut DrawingDocument,
    models: &DrawingModels<'_>,
    method: &str,
    json: &str,
) -> Result<String, DomainError> {
    match method {
        METHOD_DRAWING_STYLES_LIST_STANDARDS => handle_list_standards(doc),
        METHOD_DRAWING_STYLES_GET_ACTIVE_STYLE => handle_get_style(doc),
        METHOD_DRAWING_STYLES_SET_STANDARD => handle_set_standard(doc, json),
        METHOD_DRAWING_ANNOTATIONS_ADD_NOTE => handle_add_note(doc, json),
        METHOD_DRAWING_ANNOTATIONS_ADD_CENTERLINES => handle_add_centerlines(doc, models, json),
        METHOD_DRAWING_ANNOTATIONS_LIST => handle_list_annotations(doc, models),
        METHOD_DRAWING_ANNOTATIONS_DELETE => handle_delete_annotation(doc, models, json),
        other => Err(wire_err(
            "method",
            format!("supported drawing.* method, got {other:?}"),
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
    let preset = doc.standard_style();
    let label = preset.wire_name.to_ascii_uppercase();
    encode_json(&StandardStyleResult {
        style: StandardStyleInfo {
            standard: preset.wire_name.into(),
            dimension: build_dim_style(preset, &label),
            text: TextStyleInfo {
                name: format!("Note Text ({label})"),
                font_name: "Arial".into(),
                height_mm: preset.text_height_mm,
            },
            line: LineStyleInfo {
                name: format!("Visible ({label})"),
                weight_mm: preset.visible_line_mm,
            },
        },
    })
}

fn build_dim_style(preset: &DrawingStandardPreset, label: &str) -> DimensionStyleInfo {
    let unit = if preset.dimension_unit == DIMENSION_INCH {
        "in"
    } else {
        "mm"
    };
    DimensionStyleInfo {
        name: format!("Default ({label})"),
        text_height_mm: preset.text_height_mm,
        arrow_size_mm: preset.arrow_size_mm,
        decimal_places: preset.decimal_places,
        unit: unit.into(),
        line_weight_mm: preset.dimension_line_mm,
    }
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
        annotation: to_annotation_info(&added, 0),
    })
}

fn handle_add_centerlines(
    doc: &mut DrawingDocument,
    models: &DrawingModels<'_>,
    json: &str,
) -> Result<String, DomainError> {
    let args: AddCenterlinesArgs = decode_json(METHOD_DRAWING_ANNOTATIONS_ADD_CENTERLINES, json)?;
    let added = doc
        .add_centerlines(&args.name, &args.view_name)
        .map_err(|e| wire_err("centerlines", e))?;
    let curves = centerline_curve_count(doc, &args.view_name, models);
    encode_json(&AnnotationResult {
        annotation: to_annotation_info(&added, curves),
    })
}

fn handle_list_annotations(
    doc: &DrawingDocument,
    models: &DrawingModels<'_>,
) -> Result<String, DomainError> {
    let sheet = &doc.sheets()[doc.active_sheet()];
    if sheet.annotations.is_empty() {
        return encode_json(&ListDrawingAnnotationsResult { annotations: None });
    }
    let list = sheet
        .annotations
        .iter()
        .map(|a| to_annotation_info(a, annotation_cl_count(doc, a, models)))
        .collect();
    encode_json(&ListDrawingAnnotationsResult {
        annotations: Some(list),
    })
}

fn annotation_cl_count(
    doc: &DrawingDocument,
    ann: &DrawingAnnotationDefinition,
    models: &DrawingModels<'_>,
) -> usize {
    annotation_view_name(ann).map_or(0, |vn| centerline_curve_count(doc, vn, models))
}

fn handle_delete_annotation(
    doc: &mut DrawingDocument,
    models: &DrawingModels<'_>,
    json: &str,
) -> Result<String, DomainError> {
    let args: DeleteAnnotationArgs = decode_json(METHOD_DRAWING_ANNOTATIONS_DELETE, json)?;
    doc.remove_annotation(doc.active_sheet(), &args.name)
        .map_err(|e| wire_err("deleteAnnotation", e))?;
    handle_list_annotations(doc, models)
}

fn centerline_curve_count(
    doc: &DrawingDocument,
    view_name: &str,
    models: &DrawingModels<'_>,
) -> usize {
    let sheet = &doc.sheets()[doc.active_sheet()];
    let Some(view) = sheet.views.iter().find(|v| v.name == view_name) else {
        return 0;
    };
    let Ok(Some(proj)) = models.project(&sheet.views, view) else {
        return 0;
    };
    drawing_view_bounds(proj.lines.iter().flat_map(|l| l.points.iter().copied()))
        .map_or(0, |b| DrawingCenterlines::from_view_bounds(b).curve_count())
}

pub(super) fn annotation_reply(
    doc: &DrawingDocument,
    models: &DrawingModels<'_>,
    annotation: &DrawingAnnotationDefinition,
) -> Result<String, DomainError> {
    encode_json(&AnnotationResult {
        annotation: to_annotation_info(annotation, annotation_cl_count(doc, annotation, models)),
    })
}

pub(super) fn to_annotation_info(
    annotation: &DrawingAnnotationDefinition,
    centerline_count: usize,
) -> DrawingAnnotationInfo {
    let (kind, tag, curves, rows) = annotation_details(annotation, centerline_count);
    let threads = match annotation {
        DrawingAnnotationDefinition::Markup(m) => m.thread_count,
        _ => 0,
    };
    DrawingAnnotationInfo {
        name: annotation.name().into(),
        kind: kind.into(),
        view_name: annotation_view_name(annotation).unwrap_or_default().into(),
        tag: tag.into(),
        curve_count: curves as i64,
        row_count: rows as i64,
        thread_count: threads as i64,
    }
}

fn annotation_view_name(annotation: &DrawingAnnotationDefinition) -> Option<&str> {
    match annotation {
        DrawingAnnotationDefinition::Centerlines { view_name, .. } => Some(view_name),
        DrawingAnnotationDefinition::Markup(m) if !m.view_name.is_empty() => Some(&m.view_name),
        _ => None,
    }
}

fn annotation_details(
    ann: &DrawingAnnotationDefinition,
    cl_count: usize,
) -> (&'static str, &str, usize, usize) {
    use DrawingAnnotationDefinition as A;
    match ann {
        A::Centerlines { .. } => ("centerline", "", cl_count, 0),
        A::Note { text, .. } => {
            let n = ann
                .note_presentation()
                .map_or(0, |p| p.leader_segments_mm.len());
            ("drawingNote", text, n, 0)
        }
        A::TextNote(note) => ("textNote", &note.text, 0, 0),
        A::LeaderText(l) => ("leaderText", &l.text, l.segment_count(), 0),
        A::Markup(m) => (m.kind.wire_spelling(), &m.tag, m.curve_count, m.row_count),
        _ => annotation_symbol_or_table_details(ann),
    }
}

fn annotation_symbol_or_table_details(
    ann: &DrawingAnnotationDefinition,
) -> (&'static str, &str, usize, usize) {
    use DrawingAnnotationDefinition as A;
    let c = symbol_curve_count(ann);
    match ann {
        A::FeatureControlFrame { .. } => ("featureControlFrame", "", c, 0),
        A::SurfaceTexture { roughness, .. } => ("surfaceTexture", roughness, c, 0),
        A::DatumFeature { letter, .. } => ("datumFeature", letter, c, 0),
        A::RevisionCloud { tag, .. } => ("revisionCloud", tag, c, 0),
        _ => annotation_table_or_dim_details(ann),
    }
}

fn symbol_curve_count(ann: &DrawingAnnotationDefinition) -> usize {
    use DrawingAnnotationDefinition as A;
    match ann {
        A::FeatureControlFrame { .. } => ann
            .authored_table_presentation()
            .map_or(0, |f| f.lines.len()),
        A::SurfaceTexture { .. } => ann
            .surface_texture_presentation()
            .map_or(0, |s| s.segments_mm.len()),
        A::DatumFeature { .. } => ann
            .datum_feature_presentation()
            .map_or(0, |d| d.curve_count()),
        A::RevisionCloud { .. } => ann
            .revision_cloud_presentation()
            .map_or(0, |c| c.curve_count()),
        _ => 0,
    }
}

/// A custom table reports its lines and the number of its rows.
fn custom_table(headers: usize, rows: usize) -> (&'static str, &'static str, usize, usize) {
    ("customTable", "", headers + rows + 3, rows)
}

/// The number of curves that the wire reports for an origin indicator.
fn origin_curves(origin: &DrawingOrdinateOrigin) -> usize {
    if origin.indicator_visible { 3 } else { 0 }
}

/// The number of curves that the wire reports for an ordinate dimension.
fn ordinate_curves(dimension: &DrawingOrdinateDimension) -> usize {
    if dimension.set_options.continuous_running {
        3
    } else {
        1
    }
}

fn annotation_table_or_dim_details(
    ann: &DrawingAnnotationDefinition,
) -> (&'static str, &str, usize, usize) {
    use DrawingAnnotationDefinition as A;
    match ann {
        A::RevisionTag { revision, .. } => ("revisionTag", revision, 3, 0),
        A::RevisionTable { revisions: r, .. } => ("revisionTable", "", r.len() + 6, r.len()),
        A::CustomTable { headers, rows, .. } => custom_table(headers.len(), rows.len()),
        A::PartsList { .. } => ("partsList", "", 0, 0),
        A::Dimension(d) => ("generalDimension", &d.name, 3, 0),
        A::OrdinateOrigin(o) => ("ordinateOrigin", &o.name, origin_curves(o), 0),
        A::OrdinateDimension(d) => ("ordinateDimension", &d.name, ordinate_curves(d), 0),
        // The contract has one kind for all the tables of the user.
        A::GeneralTable(t) => ("customTable", &t.title, t.columns.len(), t.rows.len()),
        _ => ("annotation", "", 0, 0),
    }
}

pub(super) fn list_sheets_result(doc: &DrawingDocument) -> Result<ListSheetsResult, DomainError> {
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

pub(super) fn to_sheet_info(
    sheet: &DrawingSheetRecipe,
    active: bool,
) -> Result<SheetInfo, DomainError> {
    let [size, orientation, corner] = sheet.paper_spelling().map_err(|e| wire_err("sheet", e))?;
    let [width_mm, height_mm] = sheet.dimensions_mm().map_err(|e| wire_err("sheet", e))?;
    let mut info = SheetInfo {
        name: sheet.name.clone(),
        size: size.into(),
        orientation: orientation.into(),
        width_mm,
        height_mm,
        active,
        ..SheetInfo::default()
    };
    populate_sheet_chrome(&mut info, sheet, corner);
    Ok(info)
}

fn populate_sheet_chrome(info: &mut SheetInfo, sheet: &DrawingSheetRecipe, corner: &str) {
    info.has_border = sheet.border;
    info.has_title_block = !sheet.title_block.is_empty();
    info.revision = sheet.revision.clone();
    info.title_block_location = corner.into();
    info.border_h_zones = sheet.border_h_zones;
    info.border_v_zones = sheet.border_v_zones;
}
