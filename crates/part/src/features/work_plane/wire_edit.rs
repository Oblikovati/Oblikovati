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
        axis_ref, dto::json_selector_str, first_scalar_f64, json_str_list, plane_ref, point_ref,
        wire_err,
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
        return Err(wire_err("edit workPlane", "offset work plane"));
    };
    let val = first_scalar_f64(req)?;
    let next_base = match req
        .args
        .0
        .as_ref()
        .and_then(|v| json_selector_str(v, "base_plane").transpose())
    {
        Some(raw) => plane_ref(raw?)?,
        None => base.clone(),
    };
    Ok(PartFeatureDefinition::Offset {
        base: next_base,
        distance: WorkPlaneDistance::Constant(val),
    })
}

pub(crate) fn edit_angle_axis(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::AtAngleAboutAxis(a) = def else {
        return Err(wire_err("edit workPlane", "angle work plane"));
    };
    let mut next = a.clone();
    if let Some(v) = req.args.0.as_ref() {
        if let Some(r) = json_selector_str(v, "axis")? {
            next.line = axis_ref(r)?;
        }
        if let Some(r) = json_selector_str(v, "base_plane")? {
            next.base = plane_ref(r)?;
        }
    }
    update_angle_plane(&next, first_scalar_f64(req)?)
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
        return Err(wire_err(
            "edit workPlane",
            "ParallelThroughPoint definition",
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
    if base_arg.is_none() && pt_arg.is_none() && args.get("orientation").is_none() {
        return Err(wire_err(
            "edit workPlane",
            format!("refs/base_plane/point, got {args}"),
        ));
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
    if let Some(key) = ["refs", "points"]
        .into_iter()
        .find(|k| args.get(*k).is_some())
    {
        return parse_three_points(&json_str_list(args, key)?);
    }
    if args.get("normal").is_some() {
        return Ok(def.clone());
    }
    Err(wire_err(
        "edit workPlane",
        format!("refs or points array, got {args}"),
    ))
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
        return Err(wire_err("edit workPlane", "LineThroughPoint definition"));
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
        return Err(wire_err("edit workPlane", "NormalToAxis definition"));
    };
    patch_line_point(d, args).map(PartFeatureDefinition::NormalToAxis)
}

fn patch_line_point(
    d: &WorkPlaneLinePoint,
    args: &Value,
) -> Result<WorkPlaneLinePoint, DomainError> {
    let axis_arg = json_selector_str(args, "axis")?;
    let pt_arg = json_selector_str(args, "point")?;
    if axis_arg.is_none() && pt_arg.is_none() && args.get("normal").is_none() {
        return Err(wire_err(
            "edit workPlane",
            format!("refs/axis/point, got {args}"),
        ));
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
    if let Some(key) = ["refs", "axes"]
        .into_iter()
        .find(|k| args.get(*k).is_some())
    {
        return parse_two_axes(&json_str_list(args, key)?);
    }
    if args.get("normal").is_some() {
        return Ok(def.clone());
    }
    Err(wire_err(
        "edit workPlane",
        format!("refs or axes array, got {args}"),
    ))
}

fn edit_args_obj(req: &EditFeatureArgs) -> Result<&Value, DomainError> {
    req.args
        .0
        .as_ref()
        .filter(|v| !v.is_null())
        .ok_or_else(|| wire_err("edit workPlane", "args object with refs or selector fields"))
}
