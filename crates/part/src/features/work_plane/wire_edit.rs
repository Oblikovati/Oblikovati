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
    if let Some(args) = req.args.0.as_ref().filter(|v| !v.is_null()) {
        reject_unsupported_choice(
            args,
            "edit workPlane",
            "direction",
            "distance or base_plane",
        )?;
    }
    let val = first_scalar_f64(req)?;
    let next_base = opt_plane_arg(req)?.unwrap_or_else(|| base.clone());
    Ok(PartFeatureDefinition::Offset {
        base: next_base,
        distance: WorkPlaneDistance::Constant(val),
    })
}

fn opt_plane_arg(
    req: &EditFeatureArgs,
) -> Result<Option<crate::feature::work_plane::WorkPlaneReference>, DomainError> {
    let Some(v) = req.args.0.as_ref() else {
        return Ok(None);
    };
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
    if args.get("refs").is_some() {
        return parse_parallel(&json_str_list(args, "refs")?);
    }
    let PartFeatureDefinition::ParallelThroughPoint(d) = def else {
        let msg = format!("ParallelThroughPoint definition, got {:?}", def.kind());
        return Err(wire_err("edit workPlane", msg));
    };
    patch_parallel(d, args).map(PartFeatureDefinition::ParallelThroughPoint)
}

fn patch_parallel(
    d: &crate::feature::work_geometry::WorkPlaneThroughPoint,
    args: &Value,
) -> Result<crate::feature::work_geometry::WorkPlaneThroughPoint, DomainError> {
    reject_unsupported_choice(
        args,
        "edit workPlane",
        "orientation",
        "refs/base_plane/point",
    )?;
    let base_arg = json_selector_str(args, "base_plane")?;
    let pt_arg = json_selector_str(args, "point")?;
    if base_arg.is_none() && pt_arg.is_none() {
        let msg = format!("refs/base_plane/point, got {args}");
        return Err(wire_err("edit workPlane", msg));
    }
    let mut next = d.clone();
    if let Some(r) = base_arg {
        next.base = plane_ref(r)?;
    }
    if let Some(r) = pt_arg {
        next.point = point_ref(r)?;
    }
    Ok(next)
}

pub(crate) fn edit_three_points(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let args = edit_args_obj(req)?;
    let sel_key = ["refs", "points"]
        .into_iter()
        .find(|k| args.get(*k).is_some());
    let normal = args.get("normal").filter(|v| !v.is_null());
    if sel_key.is_none() && normal.is_none() {
        let msg = format!("refs or points array, got {args}");
        return Err(wire_err("edit workPlane", msg));
    }
    let mut next = match sel_key {
        Some(key) => parse_three_points(&json_str_list(args, key)?)?,
        None => def.clone(),
    };
    if let Some(raw) = normal {
        next = flip_three_points(&next, raw)?;
    }
    Ok(next)
}

fn flip_three_points(
    def: &PartFeatureDefinition,
    raw: &Value,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::ThroughThreePoints([p0, p1, p2]) = def else {
        let msg = format!("ThroughThreePoints definition, got {:?}", def.kind());
        return Err(wire_err("edit workPlane", msg));
    };
    if raw.as_str().is_some_and(|s| s.eq_ignore_ascii_case("flip")) {
        return Ok(PartFeatureDefinition::ThroughThreePoints([*p0, *p2, *p1]));
    }
    let msg = format!("Flip to invert plane normal, got {raw}");
    Err(wire_err("edit workPlane normal", msg))
}

pub(crate) fn edit_line_point(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let args = edit_args_obj(req)?;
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
    reject_unsupported_choice(args, "edit workPlane", "normal", "refs/axis/point")?;
    let axis_arg = json_selector_str(args, "axis")?;
    let pt_arg = json_selector_str(args, "point")?;
    if axis_arg.is_none() && pt_arg.is_none() {
        let msg = format!("refs/axis/point, got {args}");
        return Err(wire_err("edit workPlane", msg));
    }
    let mut next = *d;
    if let Some(r) = axis_arg {
        next.line = axis_ref(r)?;
    }
    if let Some(r) = pt_arg {
        next.point = point_ref(r)?;
    }
    Ok(next)
}

pub(crate) fn edit_two_axes(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let args = edit_args_obj(req)?;
    let sel_key = ["refs", "axes"]
        .into_iter()
        .find(|k| args.get(*k).is_some());
    let normal = args.get("normal").filter(|v| !v.is_null());
    if sel_key.is_none() && normal.is_none() {
        let msg = format!("refs or axes array, got {args}");
        return Err(wire_err("edit workPlane", msg));
    }
    let mut next = match sel_key {
        Some(key) => parse_two_axes(&json_str_list(args, key)?)?,
        None => def.clone(),
    };
    if let Some(raw) = normal {
        next = flip_two_axes(&next, raw)?;
    }
    Ok(next)
}

fn flip_two_axes(
    def: &PartFeatureDefinition,
    raw: &Value,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::ThroughTwoAxes([a0, a1]) = def else {
        let msg = format!("ThroughTwoAxes definition, got {:?}", def.kind());
        return Err(wire_err("edit workPlane", msg));
    };
    if raw.as_str().is_some_and(|s| s.eq_ignore_ascii_case("flip")) {
        return Ok(PartFeatureDefinition::ThroughTwoAxes([*a1, *a0]));
    }
    let msg = format!("Flip to invert plane normal, got {raw}");
    Err(wire_err("edit workPlane normal", msg))
}

fn edit_args_obj(req: &EditFeatureArgs) -> Result<&Value, DomainError> {
    req.args
        .0
        .as_ref()
        .filter(|v| !v.is_null())
        .ok_or_else(|| wire_err("edit workPlane", "args object with refs or selector fields"))
}
