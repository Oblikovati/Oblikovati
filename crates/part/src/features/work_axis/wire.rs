// SPDX-License-Identifier: GPL-2.0-only
//! Typed wire create, list, scalar, and edit handlers for `WorkAxis.Line` and `WorkAxis.ThroughPoints`.

use super::linked;
use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    feature::{
        AuthoredFeature, FeatureId,
        part::PartFeatureDefinition,
        work_axis::{WorkAxisConstruction, WorkAxisLine},
        work_geometry::{DatumLength, WorkAxisPoints},
    },
    features::wire_helpers::{
        json_str_list, point_ref, scalar, scalar_f64_at, vec3_from, wire_err,
    },
    features::{
        datum_refs::ref_texts, feature_args::refuse_unused, new_datum::DatumLabel,
        wire_index::WorkList,
    },
};
use oblikovati_api::{
    types::{WORK_AXIS_LINE, WORK_AXIS_TWO_POINTS},
    wire::{
        CreateWorkAxisArgs, CreateWorkAxisResult, EditFeatureArgs, FeatureScalar,
        ListWorkAxesResult, METHOD_WORK_AXES_CREATE, WorkAxisInfo,
    },
};
use oblikovati_foundation::DomainError;
use oblikovati_parameters::ParameterSheet;

/// Create a datum work axis feature and return its evaluated geometric health.
pub(crate) fn create(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    req: &CreateWorkAxisArgs,
) -> Result<CreateWorkAxisResult, DomainError> {
    let def = parse_axis_def(req)?;
    let label = DatumLabel {
        name: &req.name,
        shows_name: req.show_name,
        visible: None,
    };
    place(doc, eval, def, label)
}

/// Add the axis to the part.
pub(crate) fn place(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    def: PartFeatureDefinition,
    label: DatumLabel<'_>,
) -> Result<CreateWorkAxisResult, DomainError> {
    let (id, name) = label.append(doc, WorkList::Axes, def)?;
    let evaluated = eval.evaluate(doc)?;
    let (healthy, reason) = axis_health(&evaluated, id);
    Ok(CreateWorkAxisResult {
        index: WorkList::Axes.index_of(doc, id)?,
        ref_: format!("axis/{}", id.0),
        name,
        healthy,
        reason,
    })
}

/// Collect evaluated origins, unit directions, constructor kinds, and health for all work axes.
pub(crate) fn list(doc: &PartDocument, eval: &EvaluatedPart) -> ListWorkAxesResult {
    let user_axes = doc
        .features()
        .features()
        .iter()
        .filter(|f| f.definition().kind() == "work-axis")
        .zip(WorkList::Axes.origin_items()..)
        .map(|(f, index)| WorkAxisInfo {
            index: index as i64,
            ..axis_info(f, eval)
        });
    let mut axes = super::super::work_plane::origin_frame::axes();
    axes.extend(user_axes);
    ListWorkAxesResult { axes: Some(axes) }
}

pub(crate) fn line_scalars(
    def: &PartFeatureDefinition,
    params: &ParameterSheet,
) -> Vec<FeatureScalar> {
    let Some((origin, _)) = located_parts(def) else {
        return Vec::new();
    };
    let labels = ["Origin X", "Origin Y", "Origin Z"];
    let shown = (0..).zip(labels).zip(origin);
    shown
        .map(|((index, label), at)| scalar(index, label, "cm", at.resolve(params).unwrap_or(0.0)))
        .collect()
}

/// The origin and the direction of an axis that follows no other geometry.
pub(crate) fn located_parts(def: &PartFeatureDefinition) -> Option<([DatumLength; 3], [f64; 3])> {
    match def {
        PartFeatureDefinition::Axis(line) => {
            Some((line.origin().map(DatumLength::Constant), line.direction()))
        }
        PartFeatureDefinition::WorkAxis(axis) => match axis.as_ref() {
            WorkAxisConstruction::Located { origin, direction } => Some((*origin, *direction)),
            _ => None,
        },
        _ => None,
    }
}

/// An axis at `origin`. Numbers make the line itself, and a parameter keeps its link.
pub(crate) fn located(
    origin: [DatumLength; 3],
    direction: [f64; 3],
) -> Result<PartFeatureDefinition, DomainError> {
    let numbers = origin.map(|length| match length {
        DatumLength::Constant(number) => Some(number),
        DatumLength::Parameter(_) => None,
    });
    let line = WorkAxisLine::new(numbers.map(Option::unwrap_or_default), direction);
    let line = line.map_err(|cause| wire_err("work axis line", cause))?;
    if numbers.iter().all(Option::is_some) {
        return Ok(PartFeatureDefinition::Axis(line));
    }
    let axis = WorkAxisConstruction::Located { origin, direction };
    Ok(PartFeatureDefinition::WorkAxis(Box::new(axis)))
}

pub(crate) fn points_scalars(
    _def: &PartFeatureDefinition,
    _params: &ParameterSheet,
) -> Vec<FeatureScalar> {
    Vec::new()
}

pub(crate) fn edit_line(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let Some((origin, direction)) = located_parts(def) else {
        let msg = format!("Axis definition, got {:?}", def.kind());
        return Err(wire_err("edit workAxis", msg));
    };
    let dir_arg = parse_line_direction_arg(req, direction)?;
    let (origin, changed) = updated_origin(origin, req);
    if !changed && dir_arg.is_none() {
        let msg = "origin scalar 0..=2 or axis_direction (X|Y|Z|Custom)";
        return Err(wire_err("edit workAxis", msg));
    }
    located(origin, dir_arg.unwrap_or(direction))
}

fn parse_line_direction_arg(
    req: &EditFeatureArgs,
    current: [f64; 3],
) -> Result<Option<[f64; 3]>, DomainError> {
    let raw = req.args.0.as_ref().and_then(|v| v.get("axis_direction"));
    let Some(raw) = raw.filter(|v| !v.is_null()) else {
        return Ok(None);
    };
    match raw.as_str().map(str::to_ascii_lowercase).as_deref() {
        Some("x") => Ok(Some([1.0, 0.0, 0.0])),
        Some("y") => Ok(Some([0.0, 1.0, 0.0])),
        Some("z") => Ok(Some([0.0, 0.0, 1.0])),
        Some("custom") => Ok(Some(current)),
        _ => Err(wire_err(
            "edit workAxis axis_direction",
            format!("X, Y, Z, or Custom, got {raw}"),
        )),
    }
}

fn updated_origin(mut origin: [DatumLength; 3], req: &EditFeatureArgs) -> ([DatumLength; 3], bool) {
    let mut changed = false;
    for (index, slot) in (0..).zip(&mut origin) {
        if let Some(number) = scalar_f64_at(req, index) {
            *slot = DatumLength::Constant(number);
            changed = true;
        }
    }
    (origin, changed)
}

fn axis_edit_args(req: &EditFeatureArgs) -> Result<&serde_json::Value, DomainError> {
    req.args
        .0
        .as_ref()
        .filter(|v| !v.is_null())
        .ok_or_else(|| wire_err("edit workAxis", "args with refs or points [p1, p2]"))
}

pub(crate) fn edit_through_points(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let args = axis_edit_args(req)?;
    let dir = args.get("direction").filter(|v| !v.is_null());
    let next = resolve_through_points_base(def, args, dir.is_some())?;
    dir.map_or(Ok(next.clone()), |raw| flip_axis_direction(&next, raw))
}

fn resolve_through_points_base(
    def: &PartFeatureDefinition,
    args: &serde_json::Value,
    has_dir: bool,
) -> Result<PartFeatureDefinition, DomainError> {
    let key = ["refs", "points"]
        .into_iter()
        .find(|k| args.get(*k).is_some());
    match key {
        Some(k) => parse_axis_points(&json_str_list(args, k)?),
        None if has_dir => Ok(def.clone()),
        None => Err(wire_err(
            "edit workAxis",
            format!("refs/points, got {args}"),
        )),
    }
}

fn flip_axis_direction(
    def: &PartFeatureDefinition,
    raw: &serde_json::Value,
) -> Result<PartFeatureDefinition, DomainError> {
    match raw.as_str().map(str::to_ascii_lowercase).as_deref() {
        Some("forward") => Ok(def.clone()),
        Some("flip") => reversed_axis(def),
        _ => Err(wire_err(
            "edit workAxis direction",
            format!("Forward or Flip, got {raw}"),
        )),
    }
}

fn reversed_axis(def: &PartFeatureDefinition) -> Result<PartFeatureDefinition, DomainError> {
    match def {
        PartFeatureDefinition::AxisThroughPoints(axis) => {
            let (first, second) = (axis.second, axis.first);
            let axis = WorkAxisPoints { first, second };
            Ok(PartFeatureDefinition::AxisThroughPoints(axis))
        }
        PartFeatureDefinition::WorkAxis(_) => {
            let mut points = ref_texts(linked::described(def).1);
            points.reverse();
            parse_axis_points(&points)
        }
        _ => Err(wire_err(
            "edit workAxis",
            format!("an axis through two points, got {:?}", def.kind()),
        )),
    }
}

fn parse_axis_def(req: &CreateWorkAxisArgs) -> Result<PartFeatureDefinition, DomainError> {
    refuse_unused(
        METHOD_WORK_AXES_CREATE,
        &[("construction", req.construction)],
    )?;
    match req.kind.as_str() {
        k if k == WORK_AXIS_LINE.0 => parse_axis_line(req),
        k if k == WORK_AXIS_TWO_POINTS.0 => parse_axis_points(req.refs.as_deref().unwrap_or(&[])),
        other => linked::parse(other, req.refs.as_deref().unwrap_or(&[])),
    }
}

fn parse_axis_line(req: &CreateWorkAxisArgs) -> Result<PartFeatureDefinition, DomainError> {
    let o = vec3_from(req.origin.as_deref(), [0.0, 0.0, 0.0])?;
    let d = vec3_from(req.direction.as_deref(), [0.0, 0.0, 1.0])?;
    located(o.map(DatumLength::Constant), d)
}

fn parse_axis_points(refs: &[String]) -> Result<PartFeatureDefinition, DomainError> {
    let [p1, p2] = refs else {
        return Err(wire_err("create axis two points", "2 point refs"));
    };
    if point_ref(p1).is_err() || point_ref(p2).is_err() {
        return linked::parse(&WORK_AXIS_TWO_POINTS.0, refs);
    }
    Ok(PartFeatureDefinition::AxisThroughPoints(WorkAxisPoints {
        first: point_ref(p1)?,
        second: point_ref(p2)?,
    }))
}

fn axis_info(axis: &AuthoredFeature<PartFeatureDefinition>, eval: &EvaluatedPart) -> WorkAxisInfo {
    let id = axis.id();
    let (origin, direction, healthy, reason) = axis_eval_fields(eval, id);
    WorkAxisInfo {
        name: axis.name().into(),
        ref_: format!("axis/{}", id.0),
        kind: axis_wire_kind(axis.definition()),
        show_name: axis.shows_name(),
        origin,
        direction,
        is_origin: false,
        healthy,
        reason,
        ..WorkAxisInfo::default()
    }
}

fn axis_eval_fields(
    eval: &EvaluatedPart,
    id: FeatureId,
) -> (Option<Vec<f64>>, Option<Vec<f64>>, bool, String) {
    match eval.datum_axis(id) {
        Ok(line) => (
            Some(line.origin().to_vec()),
            Some(line.direction().to_vec()),
            true,
            String::new(),
        ),
        Err(err) => (None, None, false, eval.datum_reason(id, &err)),
    }
}

fn axis_wire_kind(def: &PartFeatureDefinition) -> String {
    match def {
        PartFeatureDefinition::AxisThroughPoints(_) => WORK_AXIS_TWO_POINTS.0.into_owned(),
        PartFeatureDefinition::WorkAxis(_) => linked::described(def).0,
        _ => WORK_AXIS_LINE.0.into_owned(),
    }
}

fn axis_health(eval: &EvaluatedPart, id: FeatureId) -> (bool, String) {
    match eval.datum_axis(id) {
        Ok(_) => (true, String::new()),
        Err(err) => (false, eval.datum_reason(id, &err)),
    }
}
