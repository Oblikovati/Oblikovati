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
        wire_view_geom::{ViewArc, ViewSegment, all_straight_segments, extract_view_geometry},
    },
    tolerances::{GEOM_EPS, NORM_EPS},
};
use oblikovati_api::wire::{
    AddAngularDimensionArgs, AddArcLengthDimensionArgs, DimensionResult, DrawingDimensionInfo,
    ListRetrievableDimensionsArgs, METHOD_DRAWING_DIMENSIONS_ADD_ANGULAR,
    METHOD_DRAWING_DIMENSIONS_ADD_ARC_LENGTH, METHOD_DRAWING_DIMENSIONS_LIST_RETRIEVABLE,
    METHOD_DRAWING_DIMENSIONS_RETRIEVE, RetrievableDimensionInfo, RetrievableDimensionsResult,
    RetrieveDimensionsArgs, RetrievedDimensionsResult,
};
use oblikovati_foundation::{Dimension, DomainError, Quantity};
use oblikovati_part::EvaluatedPart;

/// Dispatch read-only `drawingDimensions.listRetrievable` without mutating `doc`.
pub(super) fn handle_list_retrievable(
    doc: &DrawingDocument,
    source_params: &[(String, Quantity)],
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
    source_part: Option<&EvaluatedPart>,
    source_params: &[(String, Quantity)],
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_DRAWING_DIMENSIONS_ADD_ANGULAR => handle_add_angular(doc, source_part, json),
        METHOD_DRAWING_DIMENSIONS_ADD_ARC_LENGTH => handle_add_arc_length(doc, source_part, json),
        METHOD_DRAWING_DIMENSIONS_LIST_RETRIEVABLE if !source_params.is_empty() => {
            handle_list_retrievable(doc, source_params, json)
        }
        METHOD_DRAWING_DIMENSIONS_RETRIEVE if !source_params.is_empty() => {
            handle_retrieve(doc, source_params, json)
        }
        _ => return None,
    })
}

fn handle_add_angular(
    doc: &mut DrawingDocument,
    source_part: Option<&EvaluatedPart>,
    json: &str,
) -> Result<String, DomainError> {
    let args: AddAngularDimensionArgs = decode_json(METHOD_DRAWING_DIMENSIONS_ADD_ANGULAR, json)?;
    require_finite_coords("addAngular", &[args.x1, args.y1, args.x2, args.y2])?;
    let sheet = doc.active_sheet();
    let view = find_view(doc, sheet, &args.view_name)?.clone();
    let angle_deg = compute_angle_deg(
        &doc.sheets()[doc.active_sheet()].views,
        &view,
        source_part,
        [args.x1, args.y1],
        [args.x2, args.y2],
    )?;
    let name = next_dim_name(doc, sheet, &args.name);
    let def = build_angular_dim(name, &view, &args, angle_deg);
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
    angle_deg: f64,
) -> DrawingDimensionDefinition {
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

fn compute_angle_deg(
    views: &[DrawingBaseViewDefinition],
    view: &DrawingBaseViewDefinition,
    source_part: Option<&EvaluatedPart>,
    p1: [f64; 2],
    p2: [f64; 2],
) -> Result<f64, DomainError> {
    let geom = extract_view_geometry(views, view, source_part)?;
    let segments = all_straight_segments(&geom);
    let (seg_a, seg_b) = pick_two_segments(&view.name, &segments, p1, p2)?;
    angle_between_picked_segments(seg_a, seg_b, p1, p2)
}

fn pick_two_segments(
    view_name: &str,
    segments: &[ViewSegment],
    p1: [f64; 2],
    p2: [f64; 2],
) -> Result<(ViewSegment, ViewSegment), DomainError> {
    if segments.len() < 2 {
        return Err(wire_err(
            "addAngular",
            format!(
                "view {view_name:?} with at least two straight edges near {p1:?} and {p2:?}, found {}",
                segments.len()
            ),
        ));
    }
    let idx_a = nearest_segment_idx(segments, p1, None)?;
    let idx_b = nearest_segment_idx(segments, p2, Some(idx_a))?;
    Ok((segments[idx_a], segments[idx_b]))
}

fn nearest_segment_idx(
    segments: &[ViewSegment],
    pick: [f64; 2],
    exclude: Option<usize>,
) -> Result<usize, DomainError> {
    segments
        .iter()
        .enumerate()
        .filter(|(i, _)| Some(*i) != exclude)
        .min_by(|(_, a), (_, b)| {
            a.distance_to_point(pick)
                .total_cmp(&b.distance_to_point(pick))
        })
        .map(|(i, _)| i)
        .ok_or_else(|| {
            wire_err(
                "addAngular",
                format!("distinct straight edge near {pick:?}"),
            )
        })
}

fn angle_between_picked_segments(
    seg_a: ViewSegment,
    seg_b: ViewSegment,
    p1: [f64; 2],
    p2: [f64; 2],
) -> Result<f64, DomainError> {
    let (da, db) = picked_unit_dirs(seg_a, seg_b, [p1, p2])?;
    let cross = da[0] * db[1] - da[1] * db[0];
    if cross.abs() <= NORM_EPS {
        return Err(wire_err(
            "addAngular",
            format!("two non-parallel edges near {p1:?} and {p2:?}"),
        ));
    }
    let apex = line_intersection(seg_a.start, da, seg_b.start, db, cross);
    let ra = directed_ray(apex, seg_a, da, p1);
    let rb = directed_ray(apex, seg_b, db, p2);
    let sin_val = (ra[0] * rb[1] - ra[1] * rb[0]).abs();
    let cos_val = ra[0] * rb[0] + ra[1] * rb[1];
    Ok(sin_val.atan2(cos_val).to_degrees())
}

fn picked_unit_dirs(
    seg_a: ViewSegment,
    seg_b: ViewSegment,
    [p1, p2]: [[f64; 2]; 2],
) -> Result<([f64; 2], [f64; 2]), DomainError> {
    let (Some(da), Some(db)) = (seg_a.unit_dir(), seg_b.unit_dir()) else {
        return Err(wire_err(
            "addAngular",
            format!(
                "non-degenerate straight edges near {p1:?} and {p2:?}, got lengths {:.6} and {:.6}",
                seg_a.length(),
                seg_b.length()
            ),
        ));
    };
    Ok((da, db))
}

/// Apex of the lines `a + t·da` and `b + s·db`; `cross` is `da × db`, already checked non-zero.
pub(super) fn line_intersection(
    a: [f64; 2],
    da: [f64; 2],
    b: [f64; 2],
    db: [f64; 2],
    cross: f64,
) -> [f64; 2] {
    let diff = [b[0] - a[0], b[1] - a[1]];
    let t = (diff[0] * db[1] - diff[1] * db[0]) / cross;
    [a[0] + t * da[0], a[1] + t * da[1]]
}

fn directed_ray(apex: [f64; 2], seg: ViewSegment, dir: [f64; 2], pick: [f64; 2]) -> [f64; 2] {
    let to_pick = [pick[0] - apex[0], pick[1] - apex[1]];
    let proj = to_pick[0] * dir[0] + to_pick[1] * dir[1];
    if proj.abs() > GEOM_EPS {
        return if proj >= 0.0 { dir } else { [-dir[0], -dir[1]] };
    }
    let mid = seg.midpoint();
    let to_mid = [mid[0] - apex[0], mid[1] - apex[1]];
    let mproj = to_mid[0] * dir[0] + to_mid[1] * dir[1];
    if mproj >= 0.0 {
        dir
    } else {
        [-dir[0], -dir[1]]
    }
}

fn handle_add_arc_length(
    doc: &mut DrawingDocument,
    source_part: Option<&EvaluatedPart>,
    json: &str,
) -> Result<String, DomainError> {
    let args: AddArcLengthDimensionArgs =
        decode_json(METHOD_DRAWING_DIMENSIONS_ADD_ARC_LENGTH, json)?;
    require_finite_coords("addArcLength", &[args.pick_xmm, args.pick_ymm])?;
    let sheet = doc.active_sheet();
    let view = find_view(doc, sheet, &args.view_name)?.clone();
    let pick = [args.pick_xmm, args.pick_ymm];
    let arc = find_nearest_arc(
        &doc.sheets()[doc.active_sheet()].views,
        &view,
        source_part,
        pick,
    )?;
    let name = next_dim_name(doc, sheet, &args.name);
    let def = build_arc_length_dim(name, &view, arc, pick);
    doc.add_drawing_dimension(sheet, def.clone())
        .map_err(|e| wire_err("addArcLength", e))?;
    encode_json(&DimensionResult {
        dimension: to_dim_info(doc, &def),
    })
}

fn find_nearest_arc(
    views: &[DrawingBaseViewDefinition],
    view: &DrawingBaseViewDefinition,
    source_part: Option<&EvaluatedPart>,
    pick: [f64; 2],
) -> Result<ViewArc, DomainError> {
    let geom = extract_view_geometry(views, view, source_part)?;
    geom.arcs
        .iter()
        .copied()
        .min_by(|a, b| a.distance_to_point(pick).total_cmp(&b.distance_to_point(pick)))
        .ok_or_else(|| {
            wire_err(
                "addArcLength",
                format!(
                    "view {:?} with a circular or arc curve near {pick:?}, found 0 circular/arc curves",
                    view.name
                ),
            )
        })
}

fn build_arc_length_dim(
    name: String,
    view: &DrawingBaseViewDefinition,
    arc: ViewArc,
    pick: [f64; 2],
) -> DrawingDimensionDefinition {
    let model_radius_mm = arc.radius_mm / safe_scale(view.scale);
    let arc_len = model_radius_mm * arc.sweep_rad;
    let mut def = DrawingDimensionDefinition::new(
        name,
        view.name.clone(),
        DrawingDimensionKind::LinearAligned,
        arc.center_mm,
        pick,
        [pick[0] + 6.0, pick[1] + 6.0],
        arc_len,
    );
    def.wire_type = Some("arcLength".into());
    def
}

fn handle_retrieve(
    doc: &mut DrawingDocument,
    source_params: &[(String, Quantity)],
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
    source_params: &[(String, Quantity)],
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
    source_params: &[(String, Quantity)],
) -> Vec<RetrievableDimensionInfo> {
    source_params
        .iter()
        .filter(|(_, q)| q.dimension == Dimension::Length && q.value.is_finite() && q.value > 0.0)
        .enumerate()
        .map(|(idx, (name, q))| RetrievableDimensionInfo {
            name: name.clone(),
            value_mm: q.value * 10.0,
            sheet_x: view.center_x_mm,
            sheet_y: view.center_y_mm + (idx as f64) * 5.0,
        })
        .collect()
}

fn require_finite_coords(subject: &str, coords: &[f64]) -> Result<(), DomainError> {
    if coords.iter().all(|v| v.is_finite()) {
        return Ok(());
    }
    Err(wire_err(
        subject,
        format!("finite sheet coordinates, got {coords:?}"),
    ))
}
