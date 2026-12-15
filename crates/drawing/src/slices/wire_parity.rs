// SPDX-License-Identifier: GPL-2.0-only
//! Remaining drawing parity wire handlers (`defineSheetFormat`, `addSheetUsingFormat`, `addDraft`,
//! `addAngular`, `addArcLength`, `listRetrievable`, `retrieve`, `addCoG`, `addCenterMarks`,
//! `addBalloon`, `addHoleTable`, `addHoleNotes`, `addChamferNote`, `addBendNote`; #4308).

use crate::{
    model::{
        DrawingBaseViewDefinition, DrawingDimensionDefinition, DrawingDimensionKind,
        DrawingDocument, DrawingSheetFormat, DrawingSheetRecipe,
    },
    projection::DrawingProjectionService,
    slices::{
        wire::{decode_json, encode_json, find_view, next_view_name, to_view_info, wire_err},
        wire_dimensions::{next_dim_name, safe_scale, to_dim_info},
        wire_sheets::{list_sheets_result, to_sheet_info},
    },
    tolerances::GEOM_EPS,
};
use oblikovati_api::{
    types::{BASE_VIEW_FRONT, DRAWING_VIEW_DRAFT, HIDDEN_LINE_VIEW_STYLE},
    wire::*,
};
use oblikovati_foundation::DomainError;
use oblikovati_part::EvaluatedPart;

/// Dispatch read-only parity queries (`drawingDimensions.listRetrievable`).
pub(super) fn try_dispatch_query(
    doc: &DrawingDocument,
    src: Option<&EvaluatedPart>,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    if method != METHOD_DRAWING_DIMENSIONS_LIST_RETRIEVABLE {
        return None;
    }
    Some(handle_list_retrievable(doc, src, json))
}

/// Dispatch all 14 drawing parity wire methods.
pub(super) fn try_dispatch_wire(
    doc: &mut DrawingDocument,
    src: Option<&EvaluatedPart>,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_DRAWING_DEFINE_SHEET_FORMAT => handle_define_sheet_format(doc, json),
        METHOD_DRAWING_ADD_SHEET_USING_FORMAT => handle_add_sheet_using_format(doc, json),
        METHOD_DRAWING_VIEWS_ADD_DRAFT => handle_add_draft(doc, json),
        METHOD_DRAWING_DIMENSIONS_ADD_ANGULAR => handle_add_angular(doc, json),
        METHOD_DRAWING_DIMENSIONS_ADD_ARC_LENGTH => handle_add_arc_length(doc, json),
        METHOD_DRAWING_DIMENSIONS_LIST_RETRIEVABLE => handle_list_retrievable(doc, src, json),
        METHOD_DRAWING_DIMENSIONS_RETRIEVE => handle_retrieve(doc, src, json),
        METHOD_DRAWING_ANNOTATIONS_ADD_CO_G => {
            super::wire_parity_annotations::handle_add_cog(doc, json)
        }
        METHOD_DRAWING_ANNOTATIONS_ADD_CENTER_MARKS => {
            super::wire_parity_annotations::handle_add_center_marks(doc, json)
        }
        METHOD_DRAWING_ANNOTATIONS_ADD_BALLOON => {
            super::wire_parity_annotations::handle_add_balloon(doc, json)
        }
        METHOD_DRAWING_ANNOTATIONS_ADD_HOLE_TABLE => {
            super::wire_parity_annotations::handle_add_hole_table(doc, json)
        }
        METHOD_DRAWING_ANNOTATIONS_ADD_HOLE_NOTES => {
            super::wire_parity_annotations::handle_add_hole_notes(doc, json)
        }
        METHOD_DRAWING_ANNOTATIONS_ADD_CHAMFER_NOTE => {
            super::wire_parity_annotations::handle_add_chamfer_note(doc, json)
        }
        METHOD_DRAWING_ANNOTATIONS_ADD_BEND_NOTE => {
            super::wire_parity_annotations::handle_add_bend_note(doc, json)
        }
        _ => return None,
    })
}

fn handle_define_sheet_format(
    doc: &mut DrawingDocument,
    json: &str,
) -> Result<String, DomainError> {
    let args: DefineSheetFormatArgs = decode_json(METHOD_DRAWING_DEFINE_SHEET_FORMAT, json)?;
    let paper = DrawingSheetRecipe::with_paper(
        &args.name,
        &args.size,
        &args.orientation,
        [args.width_mm, args.height_mm],
    )
    .map_err(|e| wire_err("defineSheetFormat", e))?;
    let format = DrawingSheetFormat::new(
        paper,
        [args.h_zones, args.v_zones],
        [&args.h_label_mode, &args.v_label_mode],
        &args.title_block_location,
    )
    .map_err(|e| wire_err("defineSheetFormat", e))?;
    doc.define_sheet_format(format)
        .map_err(|e| wire_err("defineSheetFormat", e))?;
    encode_json(&list_sheets_result(doc)?)
}

fn handle_add_sheet_using_format(
    doc: &mut DrawingDocument,
    json: &str,
) -> Result<String, DomainError> {
    let args: AddSheetUsingFormatArgs = decode_json(METHOD_DRAWING_ADD_SHEET_USING_FORMAT, json)?;
    let name = if args.name.trim().is_empty() {
        format!("Sheet:{}", doc.sheets().len() + 1)
    } else {
        args.name
    };
    doc.add_sheet_using_format(&name, &args.format)
        .map_err(|e| wire_err("addSheetUsingFormat", e))?;
    let idx = doc.active_sheet();
    encode_json(&SheetResult {
        sheet: to_sheet_info(&doc.sheets()[idx], true)?,
    })
}

fn handle_add_draft(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: AddDraftViewArgs = decode_json(METHOD_DRAWING_VIEWS_ADD_DRAFT, json)?;
    if !(args.width_mm.is_finite()
        && args.height_mm.is_finite()
        && args.width_mm > 0.0
        && args.height_mm > 0.0)
    {
        return Err(wire_err(
            "addDraft",
            format!(
                "positive finite width/height mm, got [{}, {}]",
                args.width_mm, args.height_mm
            ),
        ));
    }
    let name = next_view_name(doc, &args.name);
    let mut view = DrawingBaseViewDefinition::new(
        &name,
        BASE_VIEW_FRONT,
        1.0,
        [args.center_xmm, args.center_ymm],
    )
    .map_err(|e| wire_err("addDraft", e))?;
    view.kind = DRAWING_VIEW_DRAFT;
    view.style = HIDDEN_LINE_VIEW_STYLE;
    view.draft_size_mm = Some([args.width_mm, args.height_mm]);
    doc.add_view_definition(doc.active_sheet(), view.clone())
        .map_err(|e| wire_err("addDraft", e))?;
    encode_json(&ViewResult {
        view: to_view_info(&view, [4, 0]),
    })
}

fn handle_add_angular(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: AddAngularDimensionArgs = decode_json(METHOD_DRAWING_DIMENSIONS_ADD_ANGULAR, json)?;
    let sheet = doc.active_sheet();
    let view = find_view(doc, sheet, &args.view_name)?.clone();
    let a = [args.x1 - view.center_x_mm, args.y1 - view.center_y_mm];
    let b = [args.x2 - view.center_x_mm, args.y2 - view.center_y_mm];
    let len_a = a[0].hypot(a[1]);
    let len_b = b[0].hypot(b[1]);
    let angle_deg = if len_a > GEOM_EPS && len_b > GEOM_EPS {
        ((a[0] * b[0] + a[1] * b[1]) / (len_a * len_b))
            .clamp(-1.0, 1.0)
            .acos()
            .to_degrees()
    } else {
        90.0
    };
    let name = next_dim_name(doc, sheet, &args.name);
    let mut dim = DrawingDimensionDefinition::new(
        name,
        view.name,
        DrawingDimensionKind::LinearAligned,
        [args.x1, args.y1],
        [args.x2, args.y2],
        [(args.x1 + args.x2) * 0.5, (args.y1 + args.y2) * 0.5 + 8.0],
        0.0,
    );
    dim.wire_type = Some("angular".into());
    dim.value_deg = angle_deg;
    doc.add_drawing_dimension(sheet, dim.clone())
        .map_err(|e| wire_err("addAngular", e))?;
    encode_json(&DimensionResult {
        dimension: to_dim_info(doc, &dim),
    })
}

fn handle_add_arc_length(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: AddArcLengthDimensionArgs =
        decode_json(METHOD_DRAWING_DIMENSIONS_ADD_ARC_LENGTH, json)?;
    let sheet = doc.active_sheet();
    let view = find_view(doc, sheet, &args.view_name)?.clone();
    let center = [view.center_x_mm, view.center_y_mm];
    let pick = [args.pick_xmm, args.pick_ymm];
    let r = (pick[0] - center[0]).hypot(pick[1] - center[1]).max(1.0) / safe_scale(view.scale);
    let name = next_dim_name(doc, sheet, &args.name);
    let mut dim = DrawingDimensionDefinition::new(
        name,
        view.name,
        DrawingDimensionKind::LinearAligned,
        center,
        pick,
        [pick[0] + 6.0, pick[1] + 6.0],
        std::f64::consts::FRAC_PI_2 * r,
    );
    dim.wire_type = Some("arcLength".into());
    doc.add_drawing_dimension(sheet, dim.clone())
        .map_err(|e| wire_err("addArcLength", e))?;
    encode_json(&DimensionResult {
        dimension: to_dim_info(doc, &dim),
    })
}

fn handle_list_retrievable(
    doc: &DrawingDocument,
    src: Option<&EvaluatedPart>,
    json: &str,
) -> Result<String, DomainError> {
    let args: ListRetrievableDimensionsArgs =
        decode_json(METHOD_DRAWING_DIMENSIONS_LIST_RETRIEVABLE, json)?;
    let view = find_view(doc, doc.active_sheet(), &args.view_name)?;
    let items = collect_retrievable(view, src)?;
    encode_json(&RetrievableDimensionsResult {
        dimensions: Some(items),
    })
}

fn handle_retrieve(
    doc: &mut DrawingDocument,
    src: Option<&EvaluatedPart>,
    json: &str,
) -> Result<String, DomainError> {
    let args: RetrieveDimensionsArgs = decode_json(METHOD_DRAWING_DIMENSIONS_RETRIEVE, json)?;
    let sheet = doc.active_sheet();
    let view = find_view(doc, sheet, &args.view_name)?.clone();
    let candidates = collect_retrievable(&view, src)?;
    let selected: Vec<RetrievableDimensionInfo> = match args.names.as_deref() {
        Some(names) if !names.is_empty() => candidates
            .into_iter()
            .filter(|c| names.iter().any(|n| n == &c.name))
            .collect(),
        _ => candidates,
    };
    let offset = if args.offset_mm != 0.0 {
        args.offset_mm
    } else {
        12.0
    };
    let mut created = Vec::new();
    for (idx, item) in selected.into_iter().enumerate() {
        let name = doc.next_dimension_name(sheet);
        let y = item.sheet_y + offset + (idx as f64) * 6.0;
        let mut dim = DrawingDimensionDefinition::new(
            name,
            &view.name,
            DrawingDimensionKind::LinearHorizontal,
            [item.sheet_x, item.sheet_y],
            [item.sheet_x + item.value_mm * view.scale, item.sheet_y],
            [item.sheet_x, y],
            item.value_mm,
        );
        dim.wire_type = Some("horizontal".into());
        dim.retrieved_from = Some(item.name);
        doc.add_drawing_dimension(sheet, dim.clone())
            .map_err(|e| wire_err("retrieve", e))?;
        created.push(to_dim_info(doc, &dim));
    }
    encode_json(&RetrievedDimensionsResult {
        dimensions: Some(created),
    })
}

fn collect_retrievable(
    view: &DrawingBaseViewDefinition,
    src: Option<&EvaluatedPart>,
) -> Result<Vec<RetrievableDimensionInfo>, DomainError> {
    if let Some([w, h]) = view.draft_size_mm {
        return Ok(vec![
            RetrievableDimensionInfo {
                name: "Width".into(),
                value_mm: w,
                sheet_x: view.center_x_mm,
                sheet_y: view.center_y_mm,
            },
            RetrievableDimensionInfo {
                name: "Height".into(),
                value_mm: h,
                sheet_x: view.center_x_mm,
                sheet_y: view.center_y_mm + 5.0,
            },
        ]);
    }
    let Some(part) = src else {
        return Ok(Vec::new());
    };
    let projected = DrawingProjectionService::project_part(view, part)?;
    let (mut min_x, mut max_x, mut min_y, mut max_y) = (
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
    );
    for line in &projected.lines {
        for &[x, y] in &line.points {
            min_x = min_x.min(x);
            max_x = max_x.max(x);
            min_y = min_y.min(y);
            max_y = max_y.max(y);
        }
    }
    let mut out = Vec::new();
    let scale = safe_scale(view.scale);
    if min_x.is_finite() && (max_x - min_x) > GEOM_EPS {
        out.push(RetrievableDimensionInfo {
            name: "Width".into(),
            value_mm: (max_x - min_x) / scale,
            sheet_x: view.center_x_mm,
            sheet_y: view.center_y_mm,
        });
    }
    if min_y.is_finite() && (max_y - min_y) > GEOM_EPS {
        out.push(RetrievableDimensionInfo {
            name: "Height".into(),
            value_mm: (max_y - min_y) / scale,
            sheet_x: view.center_x_mm,
            sheet_y: view.center_y_mm + 5.0,
        });
    }
    Ok(out)
}
