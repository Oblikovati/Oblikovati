// SPDX-License-Identifier: GPL-2.0-only
//! Drawing dimension wire handlers (`addLinear`, `addRadial`, `addBaseline`, `addChain`,
//! `addOrdinate`, `list`, `delete`, `setTolerance`, `setInspection`, `setTextStyle`) (#4301).

pub(super) use crate::slices::wire_dimensions_fmt::{next_dim_name, safe_scale, to_dim_info};
use crate::{
    model::{
        DrawingBaseViewDefinition, DrawingDimensionDefinition, DrawingDimensionKind,
        DrawingDocument, DrawingEdgeAnchor, DrawingInspectionShape, DrawingOrdinateAxis,
        DrawingOrdinateDimension, DrawingOrdinateOrigin,
    },
    presentation::ModelEdges,
    slices::{
        followed_dimensions::{followed_dimension, followed_dimensions},
        wire::{decode_json, encode_json, find_view, wire_err},
        wire_dimensions_ext::require_finite_coords,
        wire_dimensions_fmt::{
            extract_point_pairs, map_tolerance_method, measure_linear_mm, ordinate_to_info,
            parse_linear_kind,
        },
        wire_radial_dimensions::{build_radial_dim, decode_radial},
        wire_view_geom::ViewSegment,
    },
};
use oblikovati_api::wire::{
    AddDimensionSetArgs, AddLinearDimensionArgs, AddOrdinateDimensionsArgs, DeleteDimensionArgs,
    DimensionResult, DimensionSetResult, DrawingDimensionInfo, ListDrawingDimensionsResult,
    METHOD_DRAWING_DIMENSIONS_ADD_BASELINE, METHOD_DRAWING_DIMENSIONS_ADD_CHAIN,
    METHOD_DRAWING_DIMENSIONS_ADD_LINEAR, METHOD_DRAWING_DIMENSIONS_ADD_ORDINATE,
    METHOD_DRAWING_DIMENSIONS_ADD_RADIAL, METHOD_DRAWING_DIMENSIONS_DELETE,
    METHOD_DRAWING_DIMENSIONS_LIST, METHOD_DRAWING_DIMENSIONS_SET_INSPECTION,
    METHOD_DRAWING_DIMENSIONS_SET_TEXT_STYLE, METHOD_DRAWING_DIMENSIONS_SET_TOLERANCE,
    SetDimensionInspectionArgs, SetDimensionTextStyleArgs, SetDimensionToleranceArgs,
};
use oblikovati_foundation::DomainError;
use oblikovati_part::EvaluatedPart;

/// Dispatch read-only `drawingDimensions.list` without mutating `doc`.
pub(super) fn handle_list_dimensions(
    doc: &DrawingDocument,
    part: Option<&EvaluatedPart>,
) -> Result<String, DomainError> {
    encode_json(&list_dimensions_result(doc, part))
}

/// The view that a new dimension measures.
pub(super) struct DimensionTarget<'a> {
    pub views: &'a [DrawingBaseViewDefinition],
    pub view: &'a DrawingBaseViewDefinition,
    pub part: Option<&'a EvaluatedPart>,
    /// The model edges in the view; a drawing without an open part has none.
    pub edges: Option<ModelEdges<'a>>,
}

impl<'a> DimensionTarget<'a> {
    pub(super) fn find(
        doc: &'a DrawingDocument,
        part: Option<&'a EvaluatedPart>,
        view_name: &str,
    ) -> Result<Self, DomainError> {
        let sheet = doc.active_sheet();
        let view = find_view(doc, sheet, view_name)?;
        let views = &doc.sheets()[sheet].views;
        let edges = part.map(|part| ModelEdges::of_view(views, view, part));
        Ok(Self {
            views,
            view,
            part,
            edges: edges.transpose()?,
        })
    }

    fn anchor_at(&self, at: [f64; 2]) -> Option<DrawingEdgeAnchor> {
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
    fn tie_ends(&self, dim: &mut DrawingDimensionDefinition) {
        dim.start_on = self.anchor_at(dim.anchor_start_mm);
        dim.end_on = self.anchor_at(dim.anchor_end_mm);
    }
}

/// Add a dimension and report it with the values of the model.
pub(super) fn add_dimension(
    doc: &mut DrawingDocument,
    part: Option<&EvaluatedPart>,
    dim: DrawingDimensionDefinition,
) -> Result<DrawingDimensionInfo, DomainError> {
    let sheet = doc.active_sheet();
    doc.add_drawing_dimension(sheet, dim.clone())
        .map_err(|e| wire_err("addDimension", e))?;
    Ok(to_dim_info(
        doc,
        &followed_dimension(doc, sheet, part, &dim),
    ))
}

/// Dispatch `drawingDimensions.*` wire mutations and queries.
pub(super) fn try_dispatch_dimensions(
    doc: &mut DrawingDocument,
    part: Option<&EvaluatedPart>,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_DRAWING_DIMENSIONS_ADD_LINEAR => handle_add_linear(doc, part, json),
        METHOD_DRAWING_DIMENSIONS_ADD_RADIAL => handle_add_radial(doc, part, json),
        METHOD_DRAWING_DIMENSIONS_ADD_BASELINE => handle_add_dim_set(doc, part, json, true),
        METHOD_DRAWING_DIMENSIONS_ADD_CHAIN => handle_add_dim_set(doc, part, json, false),
        METHOD_DRAWING_DIMENSIONS_ADD_ORDINATE => handle_add_ordinate(doc, json),
        METHOD_DRAWING_DIMENSIONS_LIST => handle_list_dimensions(doc, part),
        METHOD_DRAWING_DIMENSIONS_DELETE => handle_delete_dimension(doc, part, json),
        METHOD_DRAWING_DIMENSIONS_SET_TOLERANCE => handle_set_tolerance(doc, part, json),
        METHOD_DRAWING_DIMENSIONS_SET_INSPECTION => handle_set_inspection(doc, part, json),
        METHOD_DRAWING_DIMENSIONS_SET_TEXT_STYLE => handle_set_text_style(doc, part, json),
        _ => return None,
    })
}

fn handle_add_linear(
    doc: &mut DrawingDocument,
    part: Option<&EvaluatedPart>,
    json: &str,
) -> Result<String, DomainError> {
    let args: AddLinearDimensionArgs = decode_json(METHOD_DRAWING_DIMENSIONS_ADD_LINEAR, json)?;
    require_finite_coords(
        "addLinear",
        &[args.x1, args.y1, args.x2, args.y2, args.offset_mm],
    )?;
    let kind = parse_linear_kind(&args.type_)?;
    let name = next_dim_name(doc, doc.active_sheet(), &args.name);
    let target = DimensionTarget::find(doc, part, &args.view_name)?;
    let mut dim = build_linear_dim(name, target.view, kind, &args);
    target.tie_ends(&mut dim);
    let dimension = add_dimension(doc, part, dim)?;
    encode_json(&DimensionResult { dimension })
}

fn build_linear_dim(
    name: String,
    view: &DrawingBaseViewDefinition,
    kind: DrawingDimensionKind,
    args: &AddLinearDimensionArgs,
) -> DrawingDimensionDefinition {
    let (a, b) = ([args.x1, args.y1], [args.x2, args.y2]);
    let value_mm = measure_linear_mm(kind, a, b, view.scale);
    let offset = if args.offset_mm == 0.0 {
        10.0
    } else {
        args.offset_mm
    };
    let text_pos = text_beside(kind, [a, b], a, offset);
    DrawingDimensionDefinition::new(name, view.name.clone(), kind, a, b, text_pos, value_mm)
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
    part: Option<&EvaluatedPart>,
    json: &str,
) -> Result<String, DomainError> {
    let args = decode_radial(json)?;
    let name = next_dim_name(doc, doc.active_sheet(), &args.name);
    let target = DimensionTarget::find(doc, part, &args.view_name)?;
    let dim = build_radial_dim(name, &target, &args)?;
    let dimension = add_dimension(doc, part, dim)?;
    encode_json(&DimensionResult { dimension })
}

struct OrdinateCtx<'a> {
    sheet: usize,
    view: &'a DrawingBaseViewDefinition,
    origin_name: &'a str,
    set_id: &'a str,
    axis: DrawingOrdinateAxis,
    datum: [f64; 2],
}

fn handle_add_dim_set(
    doc: &mut DrawingDocument,
    part: Option<&EvaluatedPart>,
    json: &str,
    baseline: bool,
) -> Result<String, DomainError> {
    let args: AddDimensionSetArgs = decode_json("addDimensionSet", json)?;
    let kind = parse_linear_kind(&args.type_)?;
    let points = parse_dim_set_points(&args)?;
    let set_id = baseline.then(|| doc.next_baseline_set_id(doc.active_sheet()));
    let target = DimensionTarget::find(doc, part, &args.view_name)?;
    let mut set = dim_set(&target, kind, &points, baseline);
    let mut created = Vec::with_capacity(set.len());
    for dim in &mut set {
        dim.name = doc.next_dimension_name(doc.active_sheet());
        dim.baseline_set_id = set_id.clone();
        created.push(add_dimension(doc, part, dim.clone())?);
    }
    encode_json(&DimensionSetResult {
        dimensions: Some(created),
    })
}

fn parse_dim_set_points(args: &AddDimensionSetArgs) -> Result<Vec<[f64; 2]>, DomainError> {
    let pts = extract_point_pairs(args.points.as_deref().unwrap_or_default())?;
    if pts.len() < 2 {
        return Err(wire_err("addDimensionSet", "at least 2 pick points"));
    }
    Ok(pts)
}

/// The members of a set, without their names: a baseline set measures from the first point, a
/// chain from the point before.
fn dim_set(
    target: &DimensionTarget<'_>,
    kind: DrawingDimensionKind,
    points: &[[f64; 2]],
    baseline: bool,
) -> Vec<DrawingDimensionDefinition> {
    let member = |index: usize| {
        let a = points[if baseline { 0 } else { index - 1 }];
        let b = points[index];
        let view = target.view;
        let value = measure_linear_mm(kind, a, b, view.scale);
        // The lines of a chain are in one row; the lines of a baseline set are in steps.
        let step = if baseline { index as f64 } else { 1.0 };
        let text = text_beside(kind, [a, b], points[0], 8.0 * step);
        let mut dim =
            DrawingDimensionDefinition::new("", view.name.clone(), kind, a, b, text, value);
        target.tie_ends(&mut dim);
        dim
    };
    (1..points.len()).map(member).collect()
}

fn handle_add_ordinate(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: AddOrdinateDimensionsArgs =
        decode_json(METHOD_DRAWING_DIMENSIONS_ADD_ORDINATE, json)?;
    let sheet = doc.active_sheet();
    let view = find_view(doc, sheet, &args.view_name)?.clone();
    let datum = parse_datum_point(args.datum.as_deref())?;
    let created = create_ordinate_set(doc, sheet, &view, datum, &args)?;
    encode_json(&DimensionSetResult {
        dimensions: Some(created),
    })
}

fn create_ordinate_set(
    doc: &mut DrawingDocument,
    sheet: usize,
    view: &DrawingBaseViewDefinition,
    datum: [f64; 2],
    args: &AddOrdinateDimensionsArgs,
) -> Result<Vec<DrawingDimensionInfo>, DomainError> {
    let origin_name = register_ordinate_origin(doc, sheet, &view.name, datum)?;
    let set_id = doc.next_ordinate_set_id(sheet);
    let axis = parse_ordinate_axis(&args.axis);
    let ctx = OrdinateCtx {
        sheet,
        view,
        origin_name: &origin_name,
        set_id: &set_id,
        axis,
        datum,
    };
    create_ordinate_items(doc, &ctx, args.points.as_deref().unwrap_or_default())
}

fn create_ordinate_items(
    doc: &mut DrawingDocument,
    ctx: &OrdinateCtx<'_>,
    raw_points: &[Option<Vec<f64>>],
) -> Result<Vec<DrawingDimensionInfo>, DomainError> {
    extract_point_pairs(raw_points)?
        .into_iter()
        .map(|pt| append_ordinate_item(doc, ctx, pt))
        .collect()
}

fn register_ordinate_origin(
    doc: &mut DrawingDocument,
    sheet: usize,
    view_name: &str,
    datum: [f64; 2],
) -> Result<String, DomainError> {
    let origin_name = doc.next_ordinate_origin_name(sheet);
    let origin = DrawingOrdinateOrigin::new(origin_name.clone(), view_name.to_owned(), datum);
    doc.add_ordinate_origin(sheet, origin)
        .map_err(|e| wire_err("addOrdinate", e))?;
    Ok(origin_name)
}

fn parse_datum_point(raw: Option<&[f64]>) -> Result<[f64; 2], DomainError> {
    let vals = raw.unwrap_or_default();
    if vals.len() < 2 {
        return Err(wire_err("addOrdinate", "datum [x, y] coordinates"));
    }
    Ok([vals[0], vals[1]])
}

fn parse_ordinate_axis(raw: &str) -> DrawingOrdinateAxis {
    match raw.trim().to_ascii_lowercase().as_str() {
        "vertical" | "y" => DrawingOrdinateAxis::Vertical,
        _ => DrawingOrdinateAxis::Horizontal,
    }
}

fn append_ordinate_item(
    doc: &mut DrawingDocument,
    ctx: &OrdinateCtx<'_>,
    pt: [f64; 2],
) -> Result<DrawingDimensionInfo, DomainError> {
    let name = doc.next_ordinate_dimension_name(ctx.sheet);
    let delta = match ctx.axis {
        DrawingOrdinateAxis::Horizontal => (pt[0] - ctx.datum[0]) / safe_scale(ctx.view.scale),
        DrawingOrdinateAxis::Vertical => (pt[1] - ctx.datum[1]) / safe_scale(ctx.view.scale),
    };
    let mut ord = DrawingOrdinateDimension::new(
        name,
        ctx.view.name.clone(),
        ctx.origin_name.to_owned(),
        ctx.axis,
        pt,
        [pt[0], pt[1] + 8.0],
        delta,
    );
    ord.ordinate_set_id = Some(ctx.set_id.to_owned());
    doc.add_ordinate_dimension(ctx.sheet, ord.clone())
        .map_err(|e| wire_err("addOrdinate", e))?;
    Ok(ordinate_to_info(doc, &ord))
}

fn handle_delete_dimension(
    doc: &mut DrawingDocument,
    part: Option<&EvaluatedPart>,
    json: &str,
) -> Result<String, DomainError> {
    let args: DeleteDimensionArgs = decode_json(METHOD_DRAWING_DIMENSIONS_DELETE, json)?;
    let sheet = doc.active_sheet();
    let removed = doc
        .delete_drawing_dimension(sheet, &args.name)
        .map_err(|e| wire_err("deleteDimension", e))?
        || doc
            .delete_ordinate_dimension(sheet, &args.name)
            .map_err(|e| wire_err("deleteDimension", e))?;
    if !removed {
        return Err(wire_err(
            "deleteDimension",
            format!("existing dimension {:?}", args.name),
        ));
    }
    encode_json(&list_dimensions_result(doc, part))
}

fn handle_set_tolerance(
    doc: &mut DrawingDocument,
    part: Option<&EvaluatedPart>,
    json: &str,
) -> Result<String, DomainError> {
    let args: SetDimensionToleranceArgs =
        decode_json(METHOD_DRAWING_DIMENSIONS_SET_TOLERANCE, json)?;
    let sheet = doc.active_sheet();
    let updated = edit_dimension(doc, sheet, &args.name, |dim| {
        dim.tolerance_method = map_tolerance_method(args.tolerance.type_.0);
        dim.upper_tolerance = args.tolerance.plus;
        dim.lower_tolerance = args.tolerance.minus;
        dim.hole_fit = args.tolerance.fit.clone();
        if args.tolerance.precision > 0 {
            dim.precision = Some(args.tolerance.precision as u8);
        }
    })?;
    encode_json(&DimensionResult {
        dimension: to_dim_info(doc, &followed_dimension(doc, sheet, part, &updated)),
    })
}

fn handle_set_inspection(
    doc: &mut DrawingDocument,
    part: Option<&EvaluatedPart>,
    json: &str,
) -> Result<String, DomainError> {
    let args: SetDimensionInspectionArgs =
        decode_json(METHOD_DRAWING_DIMENSIONS_SET_INSPECTION, json)?;
    let sheet = doc.active_sheet();
    let updated = edit_dimension(doc, sheet, &args.name, |dim| {
        dim.inspection_enabled = args.inspection.shape.0 != 0;
        dim.inspection_shape = match args.inspection.shape.0 {
            0 => DrawingInspectionShape::None,
            2 => DrawingInspectionShape::Angular,
            _ => DrawingInspectionShape::Rounded,
        };
        dim.inspection_label = args.inspection.label.clone();
        dim.inspection_rate = args.inspection.rate.clone();
    })?;
    encode_json(&DimensionResult {
        dimension: to_dim_info(doc, &followed_dimension(doc, sheet, part, &updated)),
    })
}

fn handle_set_text_style(
    doc: &mut DrawingDocument,
    part: Option<&EvaluatedPart>,
    json: &str,
) -> Result<String, DomainError> {
    let args: SetDimensionTextStyleArgs =
        decode_json(METHOD_DRAWING_DIMENSIONS_SET_TEXT_STYLE, json)?;
    let sheet = doc.active_sheet();
    let updated = edit_dimension(doc, sheet, &args.name, |dim| apply_text_style(dim, &args))?;
    encode_json(&DimensionResult {
        dimension: to_dim_info(doc, &followed_dimension(doc, sheet, part, &updated)),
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
    part: Option<&EvaluatedPart>,
) -> ListDrawingDimensionsResult {
    let sheet = doc.active_sheet();
    let mut dims: Vec<DrawingDimensionInfo> = followed_dimensions(doc, sheet, part)
        .iter()
        .map(|now| to_dim_info(doc, &now.dimension))
        .collect();
    for ord in doc.ordinate_dimensions_on_sheet(sheet) {
        dims.push(ordinate_to_info(doc, ord));
    }
    ListDrawingDimensionsResult {
        dimensions: Some(dims),
    }
}
