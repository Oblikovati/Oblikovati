// SPDX-License-Identifier: GPL-2.0-only
//! Wire `features.edit` handlers for all 7 `WorkPlane` datum constructors, supporting both
//! legacy `args.refs` arrays and panel `Selector` control IDs.

use super::wire::{
    parse_line_point, parse_parallel, parse_three_points, parse_two_axes, update_angle_plane,
};
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition, work_geometry::WorkPlaneLinePoint,
        work_plane::WorkPlaneDistance,
    },
    features::wire_helpers::{
        axis_ref,
        dto::{json_selector_str, reject_unsupported_choice},
        first_scalar_f64, json_str_list, plane_ref, point_ref, wire_err,
    },
};
use oblikovati_api::wire::EditFeatureArgs;
use oblikovati_foundation::DomainError;
use serde_json::Value;

pub(crate) fn edit_offset(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::Offset { base, .. } = def else {
        let msg = format!("offset work plane, got {:?}", def.kind());
        return Err(wire_err("edit workPlane", msg));
    };
    let next_base = opt_plane_arg(req)?.unwrap_or_else(|| base.clone());
    let val = first_scalar_f64(req)?;
    Ok(PartFeatureDefinition::Offset {
        base: next_base,
        distance: WorkPlaneDistance::Constant(val),
    })
}

fn opt_plane_arg(
    req: &EditFeatureArgs,
) -> Result<Option<crate::feature::work_plane::WorkPlaneReference>, DomainError> {
    let Some(v) = req.args.0.as_ref().filter(|v| !v.is_null()) else {
        return Ok(None);
    };
    reject_unsupported_choice(v, "edit workPlane", "direction", "distance or base_plane")?;
    json_selector_str(v, "base_plane")?
        .map(plane_ref)
        .transpose()
}

pub(crate) fn edit_angle_axis(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::AtAngleAboutAxis(a) = def else {
        let msg = format!("angle work plane, got {:?}", def.kind());
        return Err(wire_err("edit workPlane", msg));
    };
    let mut next = a.clone();
    if let Some(v) = req.args.0.as_ref() {
        apply_angle_args(&mut next, v)?;
    }
    update_angle_plane(&next, first_scalar_f64(req)?)
}

fn apply_angle_args(
    next: &mut crate::feature::work_geometry::WorkPlaneLineAngle,
    v: &Value,
) -> Result<(), DomainError> {
    reject_unsupported_choice(
        v,
        "edit workPlane",
        "direction",
        "angle, axis, or base_plane",
    )?;
    if let Some(r) = json_selector_str(v, "axis")? {
        next.line = axis_ref(r)?;
    }
    if let Some(r) = json_selector_str(v, "base_plane")? {
        next.base = plane_ref(r)?;
    }
    Ok(())
}

pub(crate) fn edit_parallel(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let args = edit_args_obj(req)?;
    let exp = "refs/base_plane/point";
    reject_unsupported_choice(args, "edit workPlane", "orientation", exp)?;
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
    apply_three_points_args(def, args)
}

fn apply_three_points_args(
    def: &PartFeatureDefinition,
    args: &Value,
) -> Result<PartFeatureDefinition, DomainError> {
    let normal = args.get("normal").filter(|v| !v.is_null());
    let key = ["refs", "points"]
        .into_iter()
        .find(|k| args.get(*k).is_some());
    let next = match key {
        Some(k) => parse_three_points(&json_str_list(args, k)?)?,
        None if normal.is_some() => def.clone(),
        None => {
            return Err(wire_err(
                "edit workPlane",
                format!("refs/points, got {args}"),
            ));
        }
    };
    normal.map_or(Ok(next.clone()), |raw| flip_three_points(&next, raw))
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
    let args = edit_args_obj(req)?;
    reject_unsupported_choice(args, "edit workPlane", "normal", "refs/axis/point")?;
    if args.get("refs").is_some() {
        return parse_line_point(&json_str_list(args, "refs")?, false);
    }
    let PartFeatureDefinition::LineThroughPoint(d) = def else {
        let msg = format!("LineThroughPoint definition, got {:?}", def.kind());
        return Err(wire_err("edit workPlane", msg));
    };
    patch_line_point(d, args).map(PartFeatureDefinition::LineThroughPoint)
}

pub(crate) fn edit_normal_axis(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let args = edit_args_obj(req)?;
    reject_unsupported_choice(args, "edit workPlane", "normal", "refs/axis/point")?;
    if args.get("refs").is_some() {
        return parse_line_point(&json_str_list(args, "refs")?, true);
    }
    let PartFeatureDefinition::NormalToAxis(d) = def else {
        let msg = format!("NormalToAxis definition, got {:?}", def.kind());
        return Err(wire_err("edit workPlane", msg));
    };
    patch_line_point(d, args).map(PartFeatureDefinition::NormalToAxis)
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
    apply_two_axes_args(def, args)
}

fn apply_two_axes_args(
    def: &PartFeatureDefinition,
    args: &Value,
) -> Result<PartFeatureDefinition, DomainError> {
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
