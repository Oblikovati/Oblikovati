// SPDX-License-Identifier: GPL-2.0-only
//! Typed wire create, list, scalar, and edit handlers for `WorkAxis.Line` and `WorkAxis.ThroughPoints`.

use super::linked;
use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    feature::{
        FeatureId, part::PartFeatureDefinition, work_axis::WorkAxisLine,
        work_geometry::WorkAxisPoints,
    },
    features::wire_helpers::{
        json_str_list, point_ref, scalar, scalar_f64_at, vec3_from, wire_err,
    },
    features::{datum_refs::ref_texts, feature_args::refuse_unused, wire_index::WorkList},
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
    let name = WorkList::Axes.next_name(doc);
    let id = doc.append_feature(&name, def)?;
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
            ..axis_info(f.id(), f.name(), f.definition(), eval)
        });
    let mut axes = super::super::work_plane::origin_frame::axes();
    axes.extend(user_axes);
    ListWorkAxesResult { axes: Some(axes) }
}

pub(crate) fn line_scalars(
    def: &PartFeatureDefinition,
    _params: &ParameterSheet,
) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Axis(line) = def else {
        return Vec::new();
    };
    let o = line.origin();
    vec![
        scalar(0, "Origin X", "cm", o[0]),
        scalar(1, "Origin Y", "cm", o[1]),
        scalar(2, "Origin Z", "cm", o[2]),
    ]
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
    let PartFeatureDefinition::Axis(line) = def else {
        let msg = format!("Axis definition, got {:?}", def.kind());
        return Err(wire_err("edit workAxis", msg));
    };
    let dir_arg = parse_line_direction_arg(req, line.direction())?;
    let (origin, changed) = updated_vec3(line.origin(), req);
    if !changed && dir_arg.is_none() {
        let msg = "origin scalar 0..=2 or axis_direction (X|Y|Z|Custom)";
        return Err(wire_err("edit workAxis", msg));
    }
    WorkAxisLine::new(origin, dir_arg.unwrap_or_else(|| line.direction()))
        .map(PartFeatureDefinition::Axis)
        .map_err(|e| wire_err("edit workAxis", e))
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

fn updated_vec3(mut v: [f64; 3], req: &EditFeatureArgs) -> ([f64; 3], bool) {
    let mut changed = false;
    for (idx, slot) in v.iter_mut().enumerate() {
        if let Some(val) = scalar_f64_at(req, idx as i64) {
            *slot = val;
            changed = true;
        }
    }
    (v, changed)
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
    WorkAxisLine::new(o, d)
        .map(PartFeatureDefinition::Axis)
        .map_err(|e| wire_err("create axis line", e))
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

fn axis_info(
    id: FeatureId,
    name: &str,
    def: &PartFeatureDefinition,
    eval: &EvaluatedPart,
) -> WorkAxisInfo {
    let (origin, direction, healthy, reason) = axis_eval_fields(eval, id);
    WorkAxisInfo {
        name: name.into(),
        ref_: format!("axis/{}", id.0),
        kind: axis_wire_kind(def),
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
