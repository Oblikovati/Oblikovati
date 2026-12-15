// SPDX-License-Identifier: GPL-2.0-only
//! Extended drawing dimension wire handlers (`addAngular`, `addArcLength`, `listRetrievable`,
//! `retrieve`) for `#4301` Wave 1 parity.

use crate::{
    model::{
        DrawingBaseViewDefinition, DrawingDimensionDefinition, DrawingDimensionKind,
        DrawingDocument,
    },
    slices::{
        wire::{decode_json, encode_json, find_view, wire_err},
        wire_dimensions_fmt::{next_dim_name, safe_scale, to_dim_info},
    },
};
use oblikovati_api::wire::{
    AddAngularDimensionArgs, AddArcLengthDimensionArgs, DimensionResult, DrawingDimensionInfo,
    ListRetrievableDimensionsArgs, METHOD_DRAWING_DIMENSIONS_ADD_ANGULAR,
    METHOD_DRAWING_DIMENSIONS_ADD_ARC_LENGTH, METHOD_DRAWING_DIMENSIONS_LIST_RETRIEVABLE,
    METHOD_DRAWING_DIMENSIONS_RETRIEVE, RetrievableDimensionInfo, RetrievableDimensionsResult,
    RetrieveDimensionsArgs, RetrievedDimensionsResult,
};
use oblikovati_foundation::DomainError;

/// Dispatch read-only `drawingDimensions.listRetrievable` without mutating `doc`.
pub(super) fn handle_list_retrievable(
    doc: &DrawingDocument,
    source_params: &[(String, f64)],
    json: &str,
) -> Result<String, DomainError> {
    let args: ListRetrievableDimensionsArgs =
        decode_json(METHOD_DRAWING_DIMENSIONS_LIST_RETRIEVABLE, json)?;
    let view = find_view(doc, doc.active_sheet(), &args.view_name)?;
    let items = collect_retrievable(view, source_params);
    encode_json(&RetrievableDimensionsResult {
        dimensions: Some(items),
    })
}

/// Dispatch `addAngular`, `addArcLength`, `listRetrievable`, and `retrieve` wire methods.
pub(super) fn try_dispatch_dimensions_ext(
    doc: &mut DrawingDocument,
    source_params: &[(String, f64)],
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_DRAWING_DIMENSIONS_ADD_ANGULAR => handle_add_angular(doc, json),
        METHOD_DRAWING_DIMENSIONS_ADD_ARC_LENGTH => handle_add_arc_length(doc, json),
        METHOD_DRAWING_DIMENSIONS_LIST_RETRIEVABLE => {
            handle_list_retrievable(doc, source_params, json)
        }
        METHOD_DRAWING_DIMENSIONS_RETRIEVE => handle_retrieve(doc, source_params, json),
        _ => return None,
    })
}

fn handle_add_angular(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: AddAngularDimensionArgs = decode_json(METHOD_DRAWING_DIMENSIONS_ADD_ANGULAR, json)?;
    require_finite_coords("addAngular", &[args.x1, args.y1, args.x2, args.y2])?;
    let sheet = doc.active_sheet();
    let view = find_view(doc, sheet, &args.view_name)?.clone();
    let name = next_dim_name(doc, sheet, &args.name);
    let def = build_angular_dim(name, &view, &args);
    doc.add_drawing_dimension(sheet, def.clone())
        .map_err(|e| wire_err("addAngular", e))?;
    encode_json(&DimensionResult {
        dimension: to_dim_info(doc, &def),
    })
}

fn build_angular_dim(
    name: String,
    view: &DrawingBaseViewDefinition,
    args: &AddAngularDimensionArgs,
) -> DrawingDimensionDefinition {
    let angle_deg = compute_angle_deg(view, [args.x1, args.y1], [args.x2, args.y2]);
    let text_pos = [(args.x1 + args.x2) * 0.5, (args.y1 + args.y2) * 0.5 + 8.0];
    let mut def = DrawingDimensionDefinition::new(
        name,
        view.name.clone(),
        DrawingDimensionKind::LinearAligned,
        [args.x1, args.y1],
        [args.x2, args.y2],
        text_pos,
        0.0,
    );
    def.wire_type = Some("angular".into());
    def.value_deg = angle_deg;
    def
}

const MIN_RAY_LEN_MM: f64 = 1.0e-6; // tol:geometric

fn compute_angle_deg(view: &DrawingBaseViewDefinition, p1: [f64; 2], p2: [f64; 2]) -> f64 {
    let a = [p1[0] - view.center_x_mm, p1[1] - view.center_y_mm];
    let b = [p2[0] - view.center_x_mm, p2[1] - view.center_y_mm];
    let len_a = a[0].hypot(a[1]);
    let len_b = b[0].hypot(b[1]);
    if len_a > MIN_RAY_LEN_MM && len_b > MIN_RAY_LEN_MM {
        let cos = ((a[0] * b[0] + a[1] * b[1]) / (len_a * len_b)).clamp(-1.0, 1.0);
        cos.acos().to_degrees()
    } else {
        90.0
    }
}

fn handle_add_arc_length(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: AddArcLengthDimensionArgs =
        decode_json(METHOD_DRAWING_DIMENSIONS_ADD_ARC_LENGTH, json)?;
    require_finite_coords("addArcLength", &[args.pick_xmm, args.pick_ymm])?;
    let sheet = doc.active_sheet();
    let view = find_view(doc, sheet, &args.view_name)?.clone();
    let name = next_dim_name(doc, sheet, &args.name);
    let def = build_arc_length_dim(name, &view, [args.pick_xmm, args.pick_ymm]);
    doc.add_drawing_dimension(sheet, def.clone())
        .map_err(|e| wire_err("addArcLength", e))?;
    encode_json(&DimensionResult {
        dimension: to_dim_info(doc, &def),
    })
}

fn build_arc_length_dim(
    name: String,
    view: &DrawingBaseViewDefinition,
    pick: [f64; 2],
) -> DrawingDimensionDefinition {
    let center = [view.center_x_mm, view.center_y_mm];
    let r = (pick[0] - center[0]).hypot(pick[1] - center[1]).max(1.0) / safe_scale(view.scale);
    let arc_len = std::f64::consts::FRAC_PI_2 * r;
    let mut def = DrawingDimensionDefinition::new(
        name,
        view.name.clone(),
        DrawingDimensionKind::LinearAligned,
        center,
        pick,
        [pick[0] + 6.0, pick[1] + 6.0],
        arc_len,
    );
    def.wire_type = Some("arcLength".into());
    def
}

fn handle_retrieve(
    doc: &mut DrawingDocument,
    source_params: &[(String, f64)],
    json: &str,
) -> Result<String, DomainError> {
    let args: RetrieveDimensionsArgs = decode_json(METHOD_DRAWING_DIMENSIONS_RETRIEVE, json)?;
    let sheet = doc.active_sheet();
    let view = find_view(doc, sheet, &args.view_name)?.clone();
    let selected = select_retrievable(&view, source_params, args.names.as_deref());
    let offset = if args.offset_mm != 0.0 {
        args.offset_mm
    } else {
        12.0
    };
    let created = create_retrieved_dims(doc, sheet, &view, selected, offset)?;
    encode_json(&RetrievedDimensionsResult {
        dimensions: Some(created),
    })
}

fn select_retrievable(
    view: &DrawingBaseViewDefinition,
    source_params: &[(String, f64)],
    filter: Option<&[String]>,
) -> Vec<RetrievableDimensionInfo> {
    let candidates = collect_retrievable(view, source_params);
    match filter {
        Some(names) if !names.is_empty() => candidates
            .into_iter()
            .filter(|c| names.iter().any(|n| n == &c.name))
            .collect(),
        _ => candidates,
    }
}

fn create_retrieved_dims(
    doc: &mut DrawingDocument,
    sheet: usize,
    view: &DrawingBaseViewDefinition,
    selected: Vec<RetrievableDimensionInfo>,
    offset: f64,
) -> Result<Vec<DrawingDimensionInfo>, DomainError> {
    let mut created = Vec::with_capacity(selected.len());
    for (idx, item) in selected.into_iter().enumerate() {
        let name = doc.next_dimension_name(sheet);
        let def = build_retrieved_dim(name, view, item, offset + (idx as f64) * 6.0);
        doc.add_drawing_dimension(sheet, def.clone())
            .map_err(|e| wire_err("retrieve", e))?;
        created.push(to_dim_info(doc, &def));
    }
    Ok(created)
}

fn build_retrieved_dim(
    name: String,
    view: &DrawingBaseViewDefinition,
    item: RetrievableDimensionInfo,
    y_offset: f64,
) -> DrawingDimensionDefinition {
    let mut def = DrawingDimensionDefinition::new(
        name,
        view.name.clone(),
        DrawingDimensionKind::LinearHorizontal,
        [item.sheet_x, item.sheet_y],
        [item.sheet_x + item.value_mm * view.scale, item.sheet_y],
        [item.sheet_x, item.sheet_y + y_offset],
        item.value_mm,
    );
    def.wire_type = Some("horizontal".into());
    def.retrieved_from = Some(item.name);
    def
}

fn collect_retrievable(
    view: &DrawingBaseViewDefinition,
    source_params: &[(String, f64)],
) -> Vec<RetrievableDimensionInfo> {
    source_params
        .iter()
        .enumerate()
        .filter(|(_, (_, val))| val.is_finite() && *val > 0.0)
        .map(|(idx, (name, value_mm))| RetrievableDimensionInfo {
            name: name.clone(),
            value_mm: *value_mm,
            sheet_x: view.center_x_mm,
            sheet_y: view.center_y_mm + (idx as f64) * 5.0,
        })
        .collect()
}

fn require_finite_coords(subject: &str, coords: &[f64]) -> Result<(), DomainError> {
    if coords.iter().all(|v| v.is_finite()) {
        return Ok(());
    }
    Err(wire_err(subject, "finite sheet coordinates"))
}
