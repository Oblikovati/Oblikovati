// SPDX-License-Identifier: GPL-2.0-only
//! Extended drawing dimension wire handlers (`addAngular`, `addArcLength`, `listRetrievable`,
//! `retrieve`) for `#4301` Wave 1 parity.

use crate::{
    model::{
        DrawingBaseViewDefinition, DrawingDimensionDefinition, DrawingDimensionKind,
        DrawingDocument,
    },
    models::DrawingModels,
    slices::{
        wire::{decode_json, encode_json, find_view, wire_err},
        wire_arc_length::handle_add_arc_length,
        wire_dimensions::{DimensionTarget, add_dimension},
        wire_dimensions_fmt::{next_dim_name, to_dim_info},
        wire_edge_picks::{PickedPlace, text_position},
        wire_view_geom::{ViewSegment, all_straight_segments, extract_view_geometry},
    },
    tolerances::{GEOM_EPS, NORM_EPS},
};
use oblikovati_api::wire::{
    AddAngularDimensionArgs, DimensionResult, DrawingDimensionInfo, ListRetrievableDimensionsArgs,
    METHOD_DRAWING_DIMENSIONS_ADD_ANGULAR, METHOD_DRAWING_DIMENSIONS_ADD_ARC_LENGTH,
    METHOD_DRAWING_DIMENSIONS_LIST_RETRIEVABLE, METHOD_DRAWING_DIMENSIONS_RETRIEVE,
    RetrievableDimensionInfo, RetrievableDimensionsResult, RetrieveDimensionsArgs,
    RetrievedDimensionsResult,
};
use oblikovati_foundation::{Dimension, DomainError, Quantity};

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
    models: &DrawingModels<'_>,
    source_params: &[(String, Quantity)],
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_DRAWING_DIMENSIONS_ADD_ANGULAR => handle_add_angular(doc, models, json),
        METHOD_DRAWING_DIMENSIONS_ADD_ARC_LENGTH => handle_add_arc_length(doc, models, json),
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
    models: &DrawingModels<'_>,
    json: &str,
) -> Result<String, DomainError> {
    let args: AddAngularDimensionArgs = decode_json(METHOD_DRAWING_DIMENSIONS_ADD_ANGULAR, json)?;
    require_finite_coords("addAngular", &[args.x1, args.y1, args.x2, args.y2])?;
    let name = next_dim_name(doc, doc.active_sheet(), &args.name);
    let target = DimensionTarget::find(doc, models, &args.view_name)?;
    let dim = build_angular_dim(name, &target, &args)?;
    let dimension = add_dimension(doc, models, dim)?;
    encode_json(&DimensionResult { dimension })
}

fn build_angular_dim(
    name: String,
    target: &DimensionTarget<'_>,
    args: &AddAngularDimensionArgs,
) -> Result<DrawingDimensionDefinition, DomainError> {
    let text = text_position(args.text_xmm.as_deref(), args.text_ymm.as_deref())?;
    let p0 = ([args.x1, args.y1], args.edge_key1.as_str());
    let p1 = ([args.x2, args.y2], args.edge_key2.as_str());
    let sides = picked_sides(target, [p0, p1])?;
    let first = place_on_side(target, p0, sides[0])?;
    let second = place_on_side(target, p1, sides[1])?;
    let value_deg = angle_between_picked_segments(sides[0], sides[1], first.0, second.0)?;
    Ok(finish_angular_dim(
        name,
        &target.view.name,
        [first, second],
        text,
        value_deg,
    ))
}

fn finish_angular_dim(
    name: String,
    view: &str,
    [(a, start_on), (b, end_on)]: [PickedPlace; 2],
    text: Option<[f64; 2]>,
    value_deg: f64,
) -> DrawingDimensionDefinition {
    let text = text.unwrap_or([0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1]) + 8.0]);
    let kind = DrawingDimensionKind::LinearAligned;
    let mut dim = DrawingDimensionDefinition::new(name, view.to_owned(), kind, a, b, text, 0.0);
    dim.wire_type = Some("angular".into());
    dim.value_deg = value_deg;
    (dim.start_on, dim.end_on) = (start_on, end_on);
    dim
}

fn place_on_side(
    target: &DimensionTarget<'_>,
    (at, key): ([f64; 2], &str),
    side: ViewSegment,
) -> Result<PickedPlace, DomainError> {
    if key.is_empty() {
        return Ok((at, target.anchor_on(at, side)));
    }
    target.picked(at, key)
}

/// The two sides of the angle: the edges with a key, else the nearest straight lines of the view.
fn picked_sides(
    target: &DimensionTarget<'_>,
    picks: [([f64; 2], &str); 2],
) -> Result<[ViewSegment; 2], DomainError> {
    let [first, second] = picks.map(|(_, key)| target.straight_edge(key));
    let [first, second] = [first?, second?];
    if let (Some(first), Some(second)) = (first, second) {
        return Ok([first, second]);
    }
    resolve_missing_sides(target, [picks[0].0, picks[1].0], [first, second])
}

fn resolve_missing_sides(
    target: &DimensionTarget<'_>,
    picks: [[f64; 2]; 2],
    [first, second]: [Option<ViewSegment>; 2],
) -> Result<[ViewSegment; 2], DomainError> {
    let geometry = extract_view_geometry(target.views, target.view, target.models)?;
    let lines = all_straight_segments(&geometry);
    let view = &target.view.name;
    let first = first.map_or_else(
        || require_nearest_segment(&lines, view, picks[0], second),
        Ok,
    )?;
    let second = second.map_or_else(
        || require_nearest_segment(&lines, view, picks[1], Some(first)),
        Ok,
    )?;
    Ok([first, second])
}

fn require_nearest_segment(
    lines: &[ViewSegment],
    view: &str,
    at: [f64; 2],
    other: Option<ViewSegment>,
) -> Result<ViewSegment, DomainError> {
    nearest_segment(lines, at, other).ok_or_else(|| {
        let expected = "at least two straight edges, one of them near";
        wire_err(
            "addAngular",
            format!("view {view:?} with {expected} {at:?}"),
        )
    })
}

fn nearest_segment(
    lines: &[ViewSegment],
    pick: [f64; 2],
    other: Option<ViewSegment>,
) -> Option<ViewSegment> {
    let is_free = |line: &&ViewSegment| other.is_none_or(|other| !is_part_of(**line, other));
    let gap = |line: &ViewSegment| line.distance_to_point(pick);
    let free = lines.iter().filter(is_free);
    free.min_by(|a, b| gap(a).total_cmp(&gap(b))).copied()
}

/// A line of the view can be the visible part of an edge.
fn is_part_of(line: ViewSegment, edge: ViewSegment) -> bool {
    let ends = [line.start, line.end];
    ends.iter()
        .all(|end| edge.distance_to_point(*end) <= GEOM_EPS)
}

pub(super) fn angle_between_picked_segments(
    seg_a: ViewSegment,
    seg_b: ViewSegment,
    p1: [f64; 2],
    p2: [f64; 2],
) -> Result<f64, DomainError> {
    let (da, db) = picked_unit_dirs(seg_a, seg_b, [p1, p2])?;
    let cross = da[0] * db[1] - da[1] * db[0];
    if cross.abs() <= NORM_EPS {
        let msg = format!("two non-parallel edges near {p1:?} and {p2:?}");
        return Err(wire_err("addAngular", msg));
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

pub(super) fn require_finite_coords(subject: &str, coords: &[f64]) -> Result<(), DomainError> {
    if coords.iter().all(|v| v.is_finite()) {
        return Ok(());
    }
    Err(wire_err(
        subject,
        format!("finite sheet coordinates, got {coords:?}"),
    ))
}
