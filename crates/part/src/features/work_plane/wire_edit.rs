// SPDX-License-Identifier: GPL-2.0-only
//! Wire `features.edit` handlers for all 7 `WorkPlane` datum constructors, supporting both
//! legacy `args.refs` arrays and panel `Selector` control IDs.

use super::{
    linked,
    wire::update_angle_plane,
    wire_add::{
        linked_from_slots, parse_line_point, parse_parallel, parse_three_points, parse_two_axes,
    },
};
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        work_geometry::{DatumAngle, WorkPlaneLineAngle, WorkPlaneLinePoint},
        work_plane::{WorkPlaneDistance, WorkPlaneExtendedDefinition, WorkPlaneReference},
    },
    features::wire_helpers::{
        axis_ref,
        dto::{json_selector_str, reject_unsupported_choice},
        first_scalar_f64, json_str_list, plane_ref, point_ref, wire_err,
    },
    features::{datum_refs::line_text, sized_datum::with_opposite_size},
};
use oblikovati_api::wire::EditFeatureArgs;
use oblikovati_foundation::DomainError;
use serde_json::Value;

pub(crate) fn edit_offset(
    doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::Offset { base, distance } = def else {
        return Err(expected_plane_err("offset work plane", def));
    };
    let (base_arg, flip) = parse_offset_args(req)?;
    let has_scalar = has_nonempty_scalars(req);
    require_change(
        has_scalar || base_arg.is_some() || flip.is_some(),
        EXPECTED_OFFSET_EDIT,
    )?;
    let base = base_arg.unwrap_or_else(|| base.clone());
    finish_offset(doc, req, (base, *distance), flip)
}

fn finish_offset(
    doc: &mut PartDocument,
    req: &EditFeatureArgs,
    (base, distance): (WorkPlaneReference, WorkPlaneDistance),
    flip: Option<bool>,
) -> Result<PartFeatureDefinition, DomainError> {
    let has_scalar = has_nonempty_scalars(req);
    if let Some(parameter) = turned_parameter(flip, has_scalar, distance.parameter()) {
        let plane = PartFeatureDefinition::Offset { base, distance };
        return with_opposite_size(doc, FeatureId(req.id), parameter, &plane);
    }
    let distance = resolve_offset_distance(doc, &distance, req, has_scalar, flip)?;
    Ok(PartFeatureDefinition::Offset { base, distance })
}

const EXPECTED_OFFSET_EDIT: &str = "scalar distance or base_plane/direction args";

fn require_change(has_change: bool, expected: &str) -> Result<(), DomainError> {
    let refuse = || wire_err("edit workPlane", expected);
    has_change.then_some(()).ok_or_else(refuse)
}

/// The parameter of a number that gets only the opposite sign.
fn turned_parameter(flip: Option<bool>, has_scalar: bool, parameter: Option<u64>) -> Option<u64> {
    parameter.filter(|_| flip == Some(true) && !has_scalar)
}

fn has_nonempty_scalars(req: &EditFeatureArgs) -> bool {
    req.scalars.as_deref().is_some_and(|s| !s.is_empty())
}

fn expected_plane_err(expected: &str, def: &PartFeatureDefinition) -> DomainError {
    wire_err(
        "edit workPlane",
        format!("{expected}, got {:?}", def.kind()),
    )
}

fn parse_offset_args(
    req: &EditFeatureArgs,
) -> Result<(Option<WorkPlaneReference>, Option<bool>), DomainError> {
    let Some(v) = req.args.0.as_ref().filter(|v| !v.is_null()) else {
        return Ok((None, None));
    };
    let flip = parse_choice_flip(v, "direction", "Positive", "Flip")?;
    let base = json_selector_str(v, "base_plane")?
        .map(plane_ref)
        .transpose()?;
    Ok((base, flip))
}

fn parse_choice_flip(
    v: &Value,
    key: &str,
    pos: &str,
    neg: &str,
) -> Result<Option<bool>, DomainError> {
    let Some(raw) = v.get(key).filter(|x| !x.is_null()) else {
        return Ok(None);
    };
    match raw.as_str() {
        Some(s) if s.eq_ignore_ascii_case(pos) => Ok(Some(false)),
        Some(s) if s.eq_ignore_ascii_case(neg) => Ok(Some(true)),
        _ => Err(wire_err(
            format!("edit workPlane {key}"),
            format!("{pos} or {neg}, got {raw}"),
        )),
    }
}

fn resolve_offset_distance(
    doc: &PartDocument,
    current: &WorkPlaneDistance,
    req: &EditFeatureArgs,
    has_scalar: bool,
    flip: Option<bool>,
) -> Result<WorkPlaneDistance, DomainError> {
    let sign = if flip.unwrap_or(false) { -1.0 } else { 1.0 };
    if has_scalar {
        return Ok(WorkPlaneDistance::Constant(sign * first_scalar_f64(req)?));
    }
    if sign > 0.0 {
        return Ok(*current);
    }
    let distance = current.resolve(doc.parameters());
    let distance = distance.map_err(|e| wire_err("edit workPlane", e))?;
    Ok(WorkPlaneDistance::Constant(-distance))
}

const EXPECTED_ANGLE_EDIT: &str = "scalar angle or axis/base_plane/direction args";

pub(crate) fn edit_angle_axis(
    doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    if let PartFeatureDefinition::WorkPlaneExtended(plane) = def {
        return edit_edge_angle(doc, def, plane, req);
    }
    let PartFeatureDefinition::AtAngleAboutAxis(plane) = def else {
        return Err(expected_plane_err("angle work plane", def));
    };
    edit_axis_angle(doc, plane, req)
}

fn edit_axis_angle(
    doc: &mut PartDocument,
    plane: &WorkPlaneLineAngle,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let mut next = plane.clone();
    let (changed_arg, flip) = apply_angle_args(&mut next, req)?;
    let has_scalar = has_nonempty_scalars(req);
    require_change(
        has_scalar || changed_arg || flip.is_some(),
        EXPECTED_ANGLE_EDIT,
    )?;
    let parameter = turned_parameter(flip, has_scalar, next.angle.parameter_id());
    if let Some(parameter) = parameter {
        return turn_linked_angle(doc, req, parameter, next);
    }
    resolve_angle_plane(doc, &next, req, has_scalar, flip)
}

fn turn_linked_angle(
    doc: &mut PartDocument,
    req: &EditFeatureArgs,
    parameter: u64,
    plane: WorkPlaneLineAngle,
) -> Result<PartFeatureDefinition, DomainError> {
    let plane = PartFeatureDefinition::AtAngleAboutAxis(plane);
    with_opposite_size(doc, FeatureId(req.id), parameter, &plane)
}

/// A plane that turns around an edge gets a new angle or direction, or `refs` with a new edge and
/// plane.
fn edit_edge_angle(
    doc: &mut PartDocument,
    def: &PartFeatureDefinition,
    plane: &WorkPlaneExtendedDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let (flip, has_scalar) = (angle_flip(req)?, has_nonempty_scalars(req));
    if !has_scalar && flip.is_none() {
        return linked_from_slots(def, plane, &json_str_list(edit_args_obj(req)?, "refs")?);
    }
    let WorkPlaneExtendedDefinition::AngleToPlaneAroundEdge { base, edge, angle } = plane else {
        return Err(expected_plane_err("angle work plane", def));
    };
    if let Some(parameter) = turned_parameter(flip, has_scalar, angle.parameter_id()) {
        return with_opposite_size(doc, FeatureId(req.id), parameter, def);
    }
    let angle = edited_edge_angle(doc, *angle, req, flip)?;
    linked::angle_around_edge(&line_text(edge), base.clone(), angle)
}

fn edited_edge_angle(
    doc: &PartDocument,
    current: DatumAngle,
    req: &EditFeatureArgs,
    flip: Option<bool>,
) -> Result<DatumAngle, DomainError> {
    let is_flipped = flip == Some(true);
    let angle = match has_nonempty_scalars(req) {
        true => first_scalar_f64(req)?.to_radians(),
        false if !is_flipped => return Ok(current),
        false => {
            let angle = current.resolve(doc.parameters());
            angle.map_err(|cause| wire_err("edit workPlane", cause))?
        }
    };
    let angle = DatumAngle::constant(if is_flipped { -angle } else { angle });
    angle.map_err(|cause| wire_err("plane angle", cause))
}

fn angle_flip(req: &EditFeatureArgs) -> Result<Option<bool>, DomainError> {
    let args = req.args.0.as_ref().filter(|args| !args.is_null());
    args.map_or(Ok(None), |args| {
        parse_choice_flip(args, "direction", "CounterClockwise", "Clockwise")
    })
}

fn apply_angle_args(
    next: &mut WorkPlaneLineAngle,
    req: &EditFeatureArgs,
) -> Result<(bool, Option<bool>), DomainError> {
    let Some(v) = req.args.0.as_ref().filter(|v| !v.is_null()) else {
        return Ok((false, None));
    };
    let flip = angle_flip(req)?;
    let mut changed = false;
    if let Some(r) = json_selector_str(v, "axis")? {
        next.line = axis_ref(r)?;
        changed = true;
    }
    if let Some(r) = json_selector_str(v, "base_plane")? {
        next.base = plane_ref(r)?;
        changed = true;
    }
    Ok((changed, flip))
}

fn resolve_angle_plane(
    doc: &PartDocument,
    next: &WorkPlaneLineAngle,
    req: &EditFeatureArgs,
    has_scalar: bool,
    flip: Option<bool>,
) -> Result<PartFeatureDefinition, DomainError> {
    let sign = if flip.unwrap_or(false) { -1.0 } else { 1.0 };
    if has_scalar {
        return update_angle_plane(next, sign * first_scalar_f64(req)?);
    }
    if sign > 0.0 {
        return Ok(PartFeatureDefinition::AtAngleAboutAxis(next.clone()));
    }
    let cur = next
        .angle
        .resolve(doc.parameters())
        .map_err(|e| wire_err("edit workPlane", e))?;
    update_angle_plane(next, -cur.to_degrees())
}

pub(crate) fn edit_parallel(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let args = edit_args_obj(req)?;
    let exp = "refs/base_plane/point";
    reject_unsupported_choice(args, "edit workPlane", "orientation", "Parallel", exp)?;
    if args.get("refs").is_some() {
        return parse_parallel(&json_str_list(args, "refs")?);
    }
    let PartFeatureDefinition::ParallelThroughPoint(d) = def else {
        return Err(wire_err(
            "edit workPlane",
            format!("ParallelThroughPoint, got {:?}", def.kind()),
        ));
    };
    patch_parallel(d, args).map(PartFeatureDefinition::ParallelThroughPoint)
}

fn patch_parallel(
    d: &crate::feature::work_geometry::WorkPlaneThroughPoint,
    args: &Value,
) -> Result<crate::feature::work_geometry::WorkPlaneThroughPoint, DomainError> {
    let base_arg = json_selector_str(args, "base_plane")?;
    let pt_arg = json_selector_str(args, "point")?;
    if base_arg.is_none() && pt_arg.is_none() {
        let msg = format!("refs/base_plane/point, got {args}");
        return Err(wire_err("edit workPlane", msg));
    }
    let base = base_arg
        .map(plane_ref)
        .transpose()?
        .unwrap_or_else(|| d.base.clone());
    let point = pt_arg.map(point_ref).transpose()?.unwrap_or(d.point);
    Ok(crate::feature::work_geometry::WorkPlaneThroughPoint { base, point })
}

pub(crate) fn edit_three_points(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let args = edit_args_obj(req)?;
    let normal = args.get("normal").filter(|v| !v.is_null());
    let next = resolve_three_points_base(def, args, normal.is_some())?;
    normal.map_or(Ok(next.clone()), |raw| flip_three_points(&next, raw))
}

fn resolve_three_points_base(
    def: &PartFeatureDefinition,
    args: &Value,
    has_normal: bool,
) -> Result<PartFeatureDefinition, DomainError> {
    let key = ["refs", "points"]
        .into_iter()
        .find(|k| args.get(*k).is_some());
    match key {
        Some(k) => parse_three_points(&json_str_list(args, k)?),
        None if has_normal => Ok(def.clone()),
        None => Err(wire_err(
            "edit workPlane",
            format!("refs/points, got {args}"),
        )),
    }
}

fn flip_three_points(
    def: &PartFeatureDefinition,
    raw: &Value,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::ThroughThreePoints([p0, p1, p2]) = def else {
        let msg = format!("ThroughThreePoints, got {:?}", def.kind());
        return Err(wire_err("edit workPlane", msg));
    };
    match raw.as_str().map(str::to_ascii_lowercase).as_deref() {
        Some("righthanded") => Ok(PartFeatureDefinition::ThroughThreePoints([*p0, *p1, *p2])),
        Some("flip") => Ok(PartFeatureDefinition::ThroughThreePoints([*p0, *p2, *p1])),
        _ => Err(wire_err(
            "edit workPlane normal",
            format!("RightHanded or Flip, got {raw}"),
        )),
    }
}

pub(crate) fn edit_line_point(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    edit_axis_point_plane(def, req, false)
}

pub(crate) fn edit_normal_axis(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    edit_axis_point_plane(def, req, true)
}

fn edit_axis_point_plane(
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
    normal: bool,
) -> Result<PartFeatureDefinition, DomainError> {
    let args = edit_args_obj(req)?;
    let exp = "refs/axis/point";
    reject_unsupported_choice(args, "edit workPlane", "normal", "Default", exp)?;
    if args.get("refs").is_some() {
        return parse_line_point(&json_str_list(args, "refs")?, normal);
    }
    patch_axis_point_plane(def, args, normal)
}

fn patch_axis_point_plane(
    def: &PartFeatureDefinition,
    args: &Value,
    normal: bool,
) -> Result<PartFeatureDefinition, DomainError> {
    match (normal, def) {
        (false, PartFeatureDefinition::LineThroughPoint(d)) => {
            patch_line_point(d, args).map(PartFeatureDefinition::LineThroughPoint)
        }
        (true, PartFeatureDefinition::NormalToAxis(d)) => {
            patch_line_point(d, args).map(PartFeatureDefinition::NormalToAxis)
        }
        _ => Err(expected_plane_err("line/point plane", def)),
    }
}

fn patch_line_point(
    d: &WorkPlaneLinePoint,
    args: &Value,
) -> Result<WorkPlaneLinePoint, DomainError> {
    let axis_arg = json_selector_str(args, "axis")?;
    let pt_arg = json_selector_str(args, "point")?;
    if axis_arg.is_none() && pt_arg.is_none() {
        let msg = format!("refs/axis/point, got {args}");
        return Err(wire_err("edit workPlane", msg));
    }
    let line = axis_arg.map(axis_ref).transpose()?.unwrap_or(d.line);
    let point = pt_arg.map(point_ref).transpose()?.unwrap_or(d.point);
    Ok(WorkPlaneLinePoint { line, point })
}

pub(crate) fn edit_two_axes(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let args = edit_args_obj(req)?;
    let normal = args.get("normal").filter(|v| !v.is_null());
    let key = ["refs", "axes"]
        .into_iter()
        .find(|k| args.get(*k).is_some());
    let next = match key {
        Some(k) => parse_two_axes(&json_str_list(args, k)?)?,
        None if normal.is_some() => def.clone(),
        None => return Err(wire_err("edit workPlane", format!("refs/axes, got {args}"))),
    };
    normal.map_or(Ok(next.clone()), |raw| flip_two_axes(&next, raw))
}

fn flip_two_axes(
    def: &PartFeatureDefinition,
    raw: &Value,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::ThroughTwoAxes([a0, a1]) = def else {
        let msg = format!("ThroughTwoAxes, got {:?}", def.kind());
        return Err(wire_err("edit workPlane", msg));
    };
    match raw.as_str().map(str::to_ascii_lowercase).as_deref() {
        Some("righthanded") => Ok(PartFeatureDefinition::ThroughTwoAxes([*a0, *a1])),
        Some("flip") => Ok(PartFeatureDefinition::ThroughTwoAxes([*a1, *a0])),
        _ => Err(wire_err(
            "edit workPlane normal",
            format!("RightHanded or Flip, got {raw}"),
        )),
    }
}

fn edit_args_obj(req: &EditFeatureArgs) -> Result<&Value, DomainError> {
    req.args
        .0
        .as_ref()
        .filter(|v| !v.is_null())
        .ok_or_else(|| wire_err("edit workPlane", "args object with refs or selector fields"))
}
