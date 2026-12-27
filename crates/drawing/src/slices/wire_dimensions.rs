// SPDX-License-Identifier: GPL-2.0-only
//! Drawing dimension wire handlers (`addLinear`, `addRadial`, `addBaseline`, `addChain`,
//! `addOrdinate`, `list`, `delete`, `setTolerance`, `setInspection`, `setTextStyle`) (#4301).

pub(super) use crate::slices::wire_dimensions_fmt::{next_dim_name, safe_scale, to_dim_info};
use crate::{
    model::{
        DrawingBaseViewDefinition, DrawingDimensionDefinition, DrawingDimensionKind,
        DrawingDocument, DrawingEdgeAnchor, DrawingInspectionShape,
    },
    models::DrawingModels,
    presentation::ModelEdges,
    slices::{
        baseline::STEP_MM,
        followed_dimensions::{FollowedDimension, followed_dimensions},
        followed_ordinates::shown_ordinates,
        wire::{decode_json, encode_json, find_view, wire_err},
        wire_dimensions_ext::require_finite_coords,
        wire_dimensions_fmt::{
            extract_point_pairs, map_tolerance_method, measure_linear_mm, ordinate_to_info,
            parse_linear_kind,
        },
        wire_edge_picks::PickedPlace,
        wire_ordinates::handle_add_ordinate,
        wire_radial_dimensions::{build_radial_dim, decode_radial},
        wire_view_geom::ViewSegment,
    },
};
use oblikovati_api::wire::{
    AddDimensionSetArgs, AddLinearDimensionArgs, DeleteDimensionArgs, DimensionResult,
    DimensionSetResult, DrawingDimensionInfo, ListDrawingDimensionsResult,
    METHOD_DRAWING_DIMENSIONS_ADD_BASELINE, METHOD_DRAWING_DIMENSIONS_ADD_CHAIN,
    METHOD_DRAWING_DIMENSIONS_ADD_LINEAR, METHOD_DRAWING_DIMENSIONS_ADD_ORDINATE,
    METHOD_DRAWING_DIMENSIONS_ADD_RADIAL, METHOD_DRAWING_DIMENSIONS_DELETE,
    METHOD_DRAWING_DIMENSIONS_LIST, METHOD_DRAWING_DIMENSIONS_SET_INSPECTION,
    METHOD_DRAWING_DIMENSIONS_SET_TEXT_STYLE, METHOD_DRAWING_DIMENSIONS_SET_TOLERANCE,
    SetDimensionInspectionArgs, SetDimensionTextStyleArgs, SetDimensionToleranceArgs,
};
use oblikovati_foundation::DomainError;

/// Dispatch read-only `drawingDimensions.list` without mutating `doc`.
pub(super) fn handle_list_dimensions(
    doc: &DrawingDocument,
    models: &DrawingModels<'_>,
) -> Result<String, DomainError> {
    encode_json(&list_dimensions_result(doc, models))
}

/// The view that a new dimension measures.
pub(super) struct DimensionTarget<'a> {
    pub views: &'a [DrawingBaseViewDefinition],
    pub view: &'a DrawingBaseViewDefinition,
    pub models: &'a DrawingModels<'a>,
    /// The model edges in the view; a drawing without an open part has none.
    pub edges: Option<ModelEdges<'a>>,
}

impl<'a> DimensionTarget<'a> {
    pub(super) fn find(
        doc: &'a DrawingDocument,
        models: &'a DrawingModels<'a>,
        view_name: &str,
    ) -> Result<Self, DomainError> {
        let sheet = doc.active_sheet();
        let view = find_view(doc, sheet, view_name)?;
        let views = &doc.sheets()[sheet].views;
        Ok(Self {
            views,
            view,
            models,
            edges: models.edges(views, view)?,
        })
    }

    pub(super) fn anchor_at(&self, at: [f64; 2]) -> Option<DrawingEdgeAnchor> {
        self.edges.as_ref()?.anchor_at(at)
    }

    /// The model edge of a straight curve, at the point of the curve that is nearest to a pick.
    pub(super) fn anchor_on(&self, pick: [f64; 2], on: ViewSegment) -> Option<DrawingEdgeAnchor> {
        let nearest = on.nearest_point(pick);
        self.edges
            .as_ref()?
            .anchor_on_line(nearest, [on.start, on.end])
    }

    /// Tie the two ends of a linear dimension to the model edges under them.
    pub(super) fn tie_ends(&self, dim: &mut DrawingDimensionDefinition) {
        dim.start_on = self.anchor_at(dim.anchor_start_mm);
        dim.end_on = self.anchor_at(dim.anchor_end_mm);
    }
}

/// Add a dimension and report it with the values of the model.
pub(super) fn add_dimension(
    doc: &mut DrawingDocument,
    models: &DrawingModels<'_>,
    dim: DrawingDimensionDefinition,
) -> Result<DrawingDimensionInfo, DomainError> {
    let sheet = doc.active_sheet();
    doc.add_drawing_dimension(sheet, dim.clone())
        .map_err(|e| wire_err("addDimension", e))?;
    Ok(shown_info(doc, models, &dim))
}

/// A dimension of the active sheet as the sheet shows it now.
fn shown_info(
    doc: &DrawingDocument,
    models: &DrawingModels<'_>,
    dim: &DrawingDimensionDefinition,
) -> DrawingDimensionInfo {
    let mut all = followed_dimensions(doc, doc.active_sheet(), models).into_iter();
    let now = all.find(|now| now.dimension.name == dim.name);
    now.map_or_else(|| to_dim_info(doc, dim), |now| info_now(doc, &now))
}

fn info_now(doc: &DrawingDocument, now: &FollowedDimension) -> DrawingDimensionInfo {
    with_cause(to_dim_info(doc, &now.dimension), now.lost.as_ref())
}

/// A dimension without its edge shows its last value, and the reply tells why.
fn with_cause(mut info: DrawingDimensionInfo, lost: Option<&String>) -> DrawingDimensionInfo {
    info.edge_lost = lost.is_some();
    info.edge_lost_cause = lost.cloned().unwrap_or_default();
    info
}

/// Dispatch `drawingDimensions.*` wire mutations and queries.
pub(super) fn try_dispatch_dimensions(
    doc: &mut DrawingDocument,
    models: &DrawingModels<'_>,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_DRAWING_DIMENSIONS_ADD_LINEAR => handle_add_linear(doc, models, json),
        METHOD_DRAWING_DIMENSIONS_ADD_RADIAL => handle_add_radial(doc, models, json),
        METHOD_DRAWING_DIMENSIONS_ADD_BASELINE => handle_add_dim_set(doc, models, json, true),
        METHOD_DRAWING_DIMENSIONS_ADD_CHAIN => handle_add_dim_set(doc, models, json, false),
        METHOD_DRAWING_DIMENSIONS_ADD_ORDINATE => handle_add_ordinate(doc, models, json),
        METHOD_DRAWING_DIMENSIONS_LIST => handle_list_dimensions(doc, models),
        METHOD_DRAWING_DIMENSIONS_DELETE => handle_delete_dimension(doc, models, json),
        METHOD_DRAWING_DIMENSIONS_SET_TOLERANCE => handle_set_tolerance(doc, models, json),
        METHOD_DRAWING_DIMENSIONS_SET_INSPECTION => handle_set_inspection(doc, models, json),
        METHOD_DRAWING_DIMENSIONS_SET_TEXT_STYLE => handle_set_text_style(doc, models, json),
        _ => return None,
    })
}

fn handle_add_linear(
    doc: &mut DrawingDocument,
    models: &DrawingModels<'_>,
    json: &str,
) -> Result<String, DomainError> {
    let args: AddLinearDimensionArgs = decode_json(METHOD_DRAWING_DIMENSIONS_ADD_LINEAR, json)?;
    require_finite_coords(
        "addLinear",
        &[args.x1, args.y1, args.x2, args.y2, args.offset_mm],
    )?;
    let dim = prepare_linear_dim(doc, models, &args)?;
    let dimension = add_dimension(doc, models, dim)?;
    encode_json(&DimensionResult { dimension })
}

fn prepare_linear_dim(
    doc: &DrawingDocument,
    models: &DrawingModels<'_>,
    args: &AddLinearDimensionArgs,
) -> Result<DrawingDimensionDefinition, DomainError> {
    let kind = parse_linear_kind(&args.type_)?;
    let name = next_dim_name(doc, doc.active_sheet(), &args.name);
    let target = DimensionTarget::find(doc, models, &args.view_name)?;
    let ends = [
        target.picked([args.x1, args.y1], &args.edge_key1)?,
        target.picked([args.x2, args.y2], &args.edge_key2)?,
    ];
    let offset = if args.offset_mm == 0.0 {
        10.0
    } else {
        args.offset_mm
    };
    Ok(build_linear_dim(name, target.view, kind, ends, offset))
}

fn build_linear_dim(
    name: String,
    view: &DrawingBaseViewDefinition,
    kind: DrawingDimensionKind,
    [(a, start_on), (b, end_on)]: [PickedPlace; 2],
    offset: f64,
) -> DrawingDimensionDefinition {
    let value_mm = measure_linear_mm(kind, a, b, view.scale);
    let text_pos = text_beside(kind, [a, b], a, offset);
    let mut dim =
        DrawingDimensionDefinition::new(name, view.name.clone(), kind, a, b, text_pos, value_mm);
    dim.start_on = start_on;
    dim.end_on = end_on;
    dim
}

/// The text is in the middle of the dimension line. The line is parallel to the measured direction
/// at the distance `offset` from `level`: above a horizontal length and left of a vertical one, as
/// in the reference application.
fn text_beside(
    kind: DrawingDimensionKind,
    [a, b]: [[f64; 2]; 2],
    level: [f64; 2],
    offset: f64,
) -> [f64; 2] {
    let middle = [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])];
    let along = match kind {
        DrawingDimensionKind::LinearVertical => [0.0, 1.0],
        DrawingDimensionKind::LinearAligned if a != b => {
            let length = (b[0] - a[0]).hypot(b[1] - a[1]);
            [(b[0] - a[0]) / length, (b[1] - a[1]) / length]
        }
        _ => [1.0, 0.0],
    };
    let across = [-along[1], along[0]];
    let to_level = (level[0] - middle[0]) * across[0] + (level[1] - middle[1]) * across[1];
    [0, 1].map(|k| middle[k] + (to_level + offset) * across[k])
}

fn handle_add_radial(
    doc: &mut DrawingDocument,
    models: &DrawingModels<'_>,
    json: &str,
) -> Result<String, DomainError> {
    let args = decode_radial(json)?;
    let name = next_dim_name(doc, doc.active_sheet(), &args.name);
    let target = DimensionTarget::find(doc, models, &args.view_name)?;
    let dim = build_radial_dim(name, &target, &args)?;
    let dimension = add_dimension(doc, models, dim)?;
    encode_json(&DimensionResult { dimension })
}

fn handle_add_dim_set(
    doc: &mut DrawingDocument,
    models: &DrawingModels<'_>,
    json: &str,
    baseline: bool,
) -> Result<String, DomainError> {
    let args: AddDimensionSetArgs = decode_json("addDimensionSet", json)?;
    let set_id = baseline.then(|| doc.next_baseline_set_id(doc.active_sheet()));
    let set = build_dim_set_from_args(doc, models, &args, baseline)?;
    let created = store_dim_set(doc, models, set, set_id)?;
    encode_json(&DimensionSetResult {
        dimensions: Some(created),
    })
}

fn build_dim_set_from_args(
    doc: &DrawingDocument,
    models: &DrawingModels<'_>,
    args: &AddDimensionSetArgs,
    baseline: bool,
) -> Result<Vec<DrawingDimensionDefinition>, DomainError> {
    let kind = parse_linear_kind(&args.type_)?;
    let points = parse_dim_set_points(args)?;
    let target = DimensionTarget::find(doc, models, &args.view_name)?;
    let places = target.picked_all(&points, args.edge_keys.as_deref())?;
    let offset = set_offset(args.offset_mm)?;
    Ok(dim_set(target.view, kind, &places, (offset, baseline)))
}

fn store_dim_set(
    doc: &mut DrawingDocument,
    models: &DrawingModels<'_>,
    mut set: Vec<DrawingDimensionDefinition>,
    set_id: Option<String>,
) -> Result<Vec<DrawingDimensionInfo>, DomainError> {
    let mut created = Vec::with_capacity(set.len());
    for dim in &mut set {
        dim.name = doc.next_dimension_name(doc.active_sheet());
        dim.baseline_set_id = set_id.clone();
        created.push(add_dimension(doc, models, dim.clone())?);
    }
    Ok(created)
}

fn parse_dim_set_points(args: &AddDimensionSetArgs) -> Result<Vec<[f64; 2]>, DomainError> {
    let pts = extract_point_pairs(args.points.as_deref().unwrap_or_default())?;
    if pts.len() < 2 {
        return Err(wire_err("addDimensionSet", "at least 2 pick points"));
    }
    Ok(pts)
}

/// The distance from the first point to the first line of a set.
fn set_offset(offset_mm: f64) -> Result<f64, DomainError> {
    require_finite_coords("addDimensionSet", &[offset_mm])?;
    Ok(if offset_mm == 0.0 { STEP_MM } else { offset_mm })
}

/// The members of a set, without their names: a baseline set measures from the first point, a
/// chain from the point before.
fn dim_set(
    view: &DrawingBaseViewDefinition,
    kind: DrawingDimensionKind,
    places: &[PickedPlace],
    (offset, baseline): (f64, bool),
) -> Vec<DrawingDimensionDefinition> {
    (1..places.len())
        .map(|i| dim_set_member(view, kind, places, i, offset, baseline))
        .collect()
}

fn dim_set_member(
    view: &DrawingBaseViewDefinition,
    kind: DrawingDimensionKind,
    places: &[PickedPlace],
    index: usize,
    offset: f64,
    baseline: bool,
) -> DrawingDimensionDefinition {
    let (a, start_on) = places[if baseline { 0 } else { index - 1 }].clone();
    let (b, end_on) = places[index].clone();
    let steps = if baseline { index - 1 } else { 0 };
    let line_offset = offset + offset.signum() * STEP_MM * steps as f64;
    let text = text_beside(kind, [a, b], places[0].0, line_offset);
    let value = measure_linear_mm(kind, a, b, view.scale);
    let mut dim = DrawingDimensionDefinition::new("", view.name.clone(), kind, a, b, text, value);
    (dim.start_on, dim.end_on) = (start_on, end_on);
    dim
}

fn handle_delete_dimension(
    doc: &mut DrawingDocument,
    models: &DrawingModels<'_>,
    json: &str,
) -> Result<String, DomainError> {
    let args: DeleteDimensionArgs = decode_json(METHOD_DRAWING_DIMENSIONS_DELETE, json)?;
    let (sheet, err) = (doc.active_sheet(), |e| wire_err("deleteDimension", e));
    let removed = doc
        .delete_drawing_dimension(sheet, &args.name)
        .map_err(err)?
        || doc
            .delete_ordinate_dimension(sheet, &args.name)
            .map_err(err)?;
    if !removed {
        let msg = format!("existing dimension {:?}", args.name);
        return Err(wire_err("deleteDimension", msg));
    }
    encode_json(&list_dimensions_result(doc, models))
}

fn handle_set_tolerance(
    doc: &mut DrawingDocument,
    models: &DrawingModels<'_>,
    json: &str,
) -> Result<String, DomainError> {
    let args: SetDimensionToleranceArgs =
        decode_json(METHOD_DRAWING_DIMENSIONS_SET_TOLERANCE, json)?;
    let updated = edit_dimension(doc, doc.active_sheet(), &args.name, |dim| {
        dim.tolerance_method = map_tolerance_method(args.tolerance.type_.0);
        dim.upper_tolerance = args.tolerance.plus;
        dim.lower_tolerance = args.tolerance.minus;
        dim.hole_fit = args.tolerance.fit.clone();
        if args.tolerance.precision > 0 {
            dim.precision = Some(args.tolerance.precision as u8);
        }
    })?;
    encode_json(&DimensionResult {
        dimension: shown_info(doc, models, &updated),
    })
}

fn handle_set_inspection(
    doc: &mut DrawingDocument,
    models: &DrawingModels<'_>,
    json: &str,
) -> Result<String, DomainError> {
    let args: SetDimensionInspectionArgs =
        decode_json(METHOD_DRAWING_DIMENSIONS_SET_INSPECTION, json)?;
    let updated = edit_dimension(doc, doc.active_sheet(), &args.name, |dim| {
        dim.inspection_enabled = args.inspection.shape.0 != 0;
        dim.inspection_shape = map_inspection_shape(args.inspection.shape.0);
        dim.inspection_label.clone_from(&args.inspection.label);
        dim.inspection_rate.clone_from(&args.inspection.rate);
    })?;
    encode_json(&DimensionResult {
        dimension: shown_info(doc, models, &updated),
    })
}

fn map_inspection_shape(code: i32) -> DrawingInspectionShape {
    match code {
        0 => DrawingInspectionShape::None,
        2 => DrawingInspectionShape::Angular,
        _ => DrawingInspectionShape::Rounded,
    }
}

fn handle_set_text_style(
    doc: &mut DrawingDocument,
    models: &DrawingModels<'_>,
    json: &str,
) -> Result<String, DomainError> {
    let args: SetDimensionTextStyleArgs =
        decode_json(METHOD_DRAWING_DIMENSIONS_SET_TEXT_STYLE, json)?;
    let sheet = doc.active_sheet();
    let updated = edit_dimension(doc, sheet, &args.name, |dim| apply_text_style(dim, &args))?;
    encode_json(&DimensionResult {
        dimension: shown_info(doc, models, &updated),
    })
}

fn apply_text_style(dim: &mut DrawingDimensionDefinition, args: &SetDimensionTextStyleArgs) {
    let prefix = args.prefix.as_deref().map_or("", String::as_str);
    let suffix = args.suffix.as_deref().map_or("", String::as_str);
    if args.prefix.is_some() || args.suffix.is_some() {
        dim.text_template = format!("{prefix}<<>>{suffix}");
    }
    if let Some(ov) = args.override_text.as_deref() {
        dim.override_displayed_value = !ov.is_empty();
        dim.displayed_value_override = ov.clone();
    }
    if let Some(hide) = args.hide_value.as_deref().copied() {
        dim.hide_dimension_value = hide;
    }
    if let Some(dual) = args.dual_unit.as_deref().copied() {
        dim.dual_unit = dual;
    }
}

fn edit_dimension(
    doc: &mut DrawingDocument,
    sheet: usize,
    name: &str,
    mutate: impl FnOnce(&mut DrawingDimensionDefinition),
) -> Result<DrawingDimensionDefinition, DomainError> {
    let mut dim = doc
        .dimensions_on_sheet(sheet)
        .into_iter()
        .find(|d| d.name == name)
        .cloned()
        .ok_or_else(|| wire_err("dimension", format!("existing dimension {name:?}")))?;
    mutate(&mut dim);
    doc.update_drawing_dimension(sheet, dim.clone())
        .map_err(|e| wire_err("updateDimension", e))?;
    Ok(dim)
}

fn list_dimensions_result(
    doc: &DrawingDocument,
    models: &DrawingModels<'_>,
) -> ListDrawingDimensionsResult {
    let sheet = doc.active_sheet();
    let mut dims: Vec<DrawingDimensionInfo> = followed_dimensions(doc, sheet, models)
        .iter()
        .map(|now| info_now(doc, now))
        .collect();
    let (doc, lost) = shown_ordinates(doc, sheet, models);
    for ord in doc.ordinate_dimensions_on_sheet(sheet) {
        dims.push(with_cause(ordinate_to_info(&doc, ord), lost.get(&ord.name)));
    }
    ListDrawingDimensionsResult {
        dimensions: Some(dims),
    }
}
