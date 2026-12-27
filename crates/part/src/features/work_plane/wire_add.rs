// SPDX-License-Identifier: GPL-2.0-only
//! Work plane definitions from the `workPlanes.create` and `workPlanes.redefine` arguments.
use super::linked;
use crate::{
    document::PartDocument,
    feature::{
        part::PartFeatureDefinition,
        work_geometry::{WorkPlaneLineAngle, WorkPlaneLinePoint, WorkPlaneThroughPoint},
    },
    features::{
        feature_args::{datum_angle, datum_length, refuse_unused},
        wire_helpers::{
            axis_ref,
            dto::{format_axis_ref, format_plane_ref, format_point_ref},
            plane_ref, point_ref, vec3_from, wire_err,
        },
    },
};
use oblikovati_api::{
    types::{
        WORK_PLANE_LINE_AND_POINT, WORK_PLANE_LINE_PLANE_ANGLE, WORK_PLANE_NORMAL_TO_CURVE,
        WORK_PLANE_OFFSET, WORK_PLANE_PLANE_AND_POINT, WORK_PLANE_THREE_POINTS,
        WORK_PLANE_TWO_LINES,
    },
    wire::{
        CreateWorkPlaneArgs, METHOD_WORK_PLANES_CREATE, METHOD_WORK_PLANES_REDEFINE as REDEFINE,
        RedefineWorkPlaneArgs,
    },
};
use oblikovati_foundation::DomainError;
use serde_json::json;

pub(super) fn parse_plane_def(
    doc: &PartDocument,
    req: &CreateWorkPlaneArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    refuse_unused(
        METHOD_WORK_PLANES_CREATE,
        &[
            ("construction", req.construction),
            ("proximity", req.proximity.is_some()),
            ("quadrant", req.quadrant.is_some()),
        ],
    )?;
    parse_plane_kind(doc, req, req.refs.as_deref().unwrap_or_default())
}

fn parse_plane_kind(
    doc: &PartDocument,
    req: &CreateWorkPlaneArgs,
    refs: &[String],
) -> Result<PartFeatureDefinition, DomainError> {
    match req.kind.as_str() {
        "fixed-frame" | "fixed" => parse_fixed_frame(req),
        k if k == WORK_PLANE_OFFSET.0 => parse_offset(doc, refs, &req.offset),
        k if k == WORK_PLANE_PLANE_AND_POINT.0 => parse_parallel(refs),
        k if k == WORK_PLANE_THREE_POINTS.0 => parse_three_points(refs),
        k if k == WORK_PLANE_LINE_AND_POINT.0 => parse_line_point(refs, false),
        k if k == WORK_PLANE_NORMAL_TO_CURVE.0 => parse_normal(refs),
        k if k == WORK_PLANE_LINE_PLANE_ANGLE.0 => parse_angle(doc, refs, &req.angle),
        k if k == WORK_PLANE_TWO_LINES.0 => parse_two_lines(refs),
        other => linked::parse(other, refs),
    }
}

fn parse_fixed_frame(req: &CreateWorkPlaneArgs) -> Result<PartFeatureDefinition, DomainError> {
    let plane = oblikovati_sketch::SketchPlane::from_axis_directions(
        vec3_from(req.origin.as_deref(), [0.0, 0.0, 0.0])?,
        vec3_from(req.x_axis.as_deref(), [1.0, 0.0, 0.0])?,
        vec3_from(req.y_axis.as_deref(), [0.0, 1.0, 0.0])?,
        oblikovati_sketch::SketchPlaneOptions::default(),
    );
    let plane = plane.map_err(|cause| wire_err("fixed-frame workPlane", cause))?;
    Ok(PartFeatureDefinition::Fixed(plane))
}

fn parse_offset(
    doc: &PartDocument,
    refs: &[String],
    offset: &str,
) -> Result<PartFeatureDefinition, DomainError> {
    let [base] = refs else {
        return Err(wire_err("workPlane offset", "1 ref [plane]"));
    };
    let distance = datum_length(doc, &json!({ "offset": offset }), "offset")?;
    let distance = distance.ok_or_else(|| wire_err("workPlane offset \"\"", "a length"))?;
    let base = plane_ref(base)?;
    Ok(PartFeatureDefinition::Offset { base, distance })
}

fn parse_angle(
    doc: &PartDocument,
    refs: &[String],
    angle: &str,
) -> Result<PartFeatureDefinition, DomainError> {
    let [line, base] = refs else {
        return Err(wire_err("workPlane angle", "2 refs [axis, plane]"));
    };
    let angle = datum_angle(doc, &json!({ "angle": angle }), "angle")?;
    let angle = angle.ok_or_else(|| wire_err("workPlane angle \"\"", "an angle"))?;
    let (line, base) = (axis_ref(line)?, plane_ref(base)?);
    Ok(PartFeatureDefinition::AtAngleAboutAxis(
        WorkPlaneLineAngle { line, base, angle },
    ))
}

pub(super) fn parse_parallel(refs: &[String]) -> Result<PartFeatureDefinition, DomainError> {
    let [p, pt] = refs else {
        return Err(wire_err("workPlane parallel", "2 refs [plane, point]"));
    };
    Ok(PartFeatureDefinition::ParallelThroughPoint(
        WorkPlaneThroughPoint {
            base: plane_ref(p)?,
            point: point_ref(pt)?,
        },
    ))
}

pub(super) fn parse_three_points(refs: &[String]) -> Result<PartFeatureDefinition, DomainError> {
    let [p1, p2, p3] = refs else {
        return Err(wire_err("workPlane threePoints", "3 point refs"));
    };
    Ok(PartFeatureDefinition::ThroughThreePoints([
        point_ref(p1)?,
        point_ref(p2)?,
        point_ref(p3)?,
    ]))
}

pub(super) fn parse_line_point(
    refs: &[String],
    normal: bool,
) -> Result<PartFeatureDefinition, DomainError> {
    let [line, pt] = refs else {
        return Err(wire_err("workPlane linePoint", "2 refs [axis, point]"));
    };
    let spec = WorkPlaneLinePoint {
        line: axis_ref(line)?,
        point: point_ref(pt)?,
    };
    Ok(if normal {
        PartFeatureDefinition::NormalToAxis(spec)
    } else {
        PartFeatureDefinition::LineThroughPoint(spec)
    })
}

pub(super) fn parse_two_axes(refs: &[String]) -> Result<PartFeatureDefinition, DomainError> {
    let [a1, a2] = refs else {
        return Err(wire_err("workPlane twoLines", "2 axis refs"));
    };
    Ok(PartFeatureDefinition::ThroughTwoAxes([
        axis_ref(a1)?,
        axis_ref(a2)?,
    ]))
}

/// Two datum axes, or lines with an edge of a body.
fn parse_two_lines(refs: &[String]) -> Result<PartFeatureDefinition, DomainError> {
    match refs {
        [_, _] if refs.iter().any(|line| axis_ref(line).is_err()) => {
            linked::parse(&WORK_PLANE_TWO_LINES.0, refs)
        }
        _ => parse_two_axes(refs),
    }
}

/// A datum axis and a datum point, or a line and a point with an entity of a body.
fn parse_normal(refs: &[String]) -> Result<PartFeatureDefinition, DomainError> {
    match refs {
        [line, point] if axis_ref(line).is_err() || point_ref(point).is_err() => {
            linked::parse(&WORK_PLANE_NORMAL_TO_CURVE.0, refs)
        }
        _ => parse_line_point(refs, true),
    }
}

/// The plane with new values in its number and in its reference slots.
pub(super) fn redefined(
    doc: &PartDocument,
    current: &PartFeatureDefinition,
    req: &RedefineWorkPlaneArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let display = req.auto_resize.is_some() || req.grounded.is_some() || req.size.is_some();
    if display {
        let subject = format!("{REDEFINE} autoResize, grounded, or size");
        return Err(wire_err(subject, "no value; a plane has no display size"));
    }
    let picked = with_slots(current, req)?;
    with_number(doc, picked, req)
}

fn with_slots(
    current: &PartFeatureDefinition,
    req: &RedefineWorkPlaneArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let repicks = req.repick.as_deref().unwrap_or_default();
    if repicks.is_empty() {
        return Ok(current.clone());
    }
    let mut refs = slot_refs(current);
    for repick in repicks {
        apply_repick_slot(&mut refs, repick.slot, &repick.ref_)?;
    }
    from_slots(current, &refs)
}

fn apply_repick_slot(refs: &mut [String], slot_idx: i64, ref_val: &str) -> Result<(), DomainError> {
    let slot = usize::try_from(slot_idx).ok().and_then(|i| refs.get_mut(i));
    let Some(slot) = slot else {
        let subj = format!("{REDEFINE} slot {slot_idx}");
        return Err(wire_err(subj, "a slot of the plane"));
    };
    ref_val.clone_into(slot);
    Ok(())
}

fn slot_refs(plane: &PartFeatureDefinition) -> Vec<String> {
    use PartFeatureDefinition as Def;
    match plane {
        Def::Offset { base, .. } => vec![format_plane_ref(base)],
        Def::ParallelThroughPoint(d) => vec![format_plane_ref(&d.base), format_point_ref(d.point)],
        Def::ThroughThreePoints(pts) => pts.iter().copied().map(format_point_ref).collect(),
        Def::LineThroughPoint(d) | Def::NormalToAxis(d) => {
            vec![format_axis_ref(d.line), format_point_ref(d.point)]
        }
        Def::AtAngleAboutAxis(d) => vec![format_axis_ref(d.line), format_plane_ref(&d.base)],
        Def::ThroughTwoAxes(axes) => axes.iter().copied().map(format_axis_ref).collect(),
        _ => linked::slots(plane),
    }
}

fn angle_from_slots(
    d: &WorkPlaneLineAngle,
    line: &str,
    base: &str,
) -> Result<PartFeatureDefinition, DomainError> {
    Ok(PartFeatureDefinition::AtAngleAboutAxis(
        WorkPlaneLineAngle {
            line: axis_ref(line)?,
            base: plane_ref(base)?,
            angle: d.angle,
        },
    ))
}

fn from_slots(
    current: &PartFeatureDefinition,
    refs: &[String],
) -> Result<PartFeatureDefinition, DomainError> {
    use PartFeatureDefinition as Def;
    match (current, refs) {
        (Def::Offset { distance, .. }, [base]) => Ok(Def::Offset {
            base: plane_ref(base)?,
            distance: *distance,
        }),
        (Def::AtAngleAboutAxis(d), [line, base]) => angle_from_slots(d, line, base),
        (Def::ParallelThroughPoint(_), _) => parse_parallel(refs),
        (Def::ThroughThreePoints(_), _) => parse_three_points(refs),
        (Def::LineThroughPoint(_), _) => parse_line_point(refs, false),
        (Def::NormalToAxis(_), _) => parse_normal(refs),
        (Def::ThroughTwoAxes(_), _) => parse_two_lines(refs),
        (Def::WorkPlaneExtended(_), _) => linked::parse(&linked::described(current).0, refs),
        _ => Err(wire_err(REDEFINE, "a plane with reference slots")),
    }
}

fn with_number(
    doc: &PartDocument,
    plane: PartFeatureDefinition,
    req: &RedefineWorkPlaneArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let Some(number) = single_scalar_value(req)? else {
        return Ok(plane);
    };
    let refs = slot_refs(&plane);
    match plane {
        PartFeatureDefinition::Offset { .. } => parse_offset(doc, &refs, number),
        PartFeatureDefinition::AtAngleAboutAxis(_) => parse_angle(doc, &refs, number),
        _ => Err(wire_err(
            format!("{REDEFINE} scalar {number:?}"),
            "an offset plane or an angle plane",
        )),
    }
}

fn single_scalar_value(req: &RedefineWorkPlaneArgs) -> Result<Option<&str>, DomainError> {
    match req.scalars.as_deref().unwrap_or_default() {
        [] => Ok(None),
        [only] if only.index == 0 => Ok(Some(only.value.as_str())),
        other => Err(wire_err(
            format!("{REDEFINE} scalars {other:?}"),
            "one scalar with index 0",
        )),
    }
}
