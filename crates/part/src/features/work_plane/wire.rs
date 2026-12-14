// SPDX-License-Identifier: GPL-2.0-only
//! Typed wire create, redefine, list, scalar, and edit handlers for all 7 WorkPlane constructors.

use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        work_geometry::{
            DatumAngle, WorkPlaneLineAngle, WorkPlaneLinePoint, WorkPlaneThroughPoint,
        },
        work_plane::WorkPlaneDistance,
    },
    features::wire_helpers::{
        axis_ref, first_scalar_f64, json_str_list, parse_leading_f64, plane_ref, point_ref, scalar,
        wire_err,
    },
};
use oblikovati_api::{
    types::{
        WORK_PLANE_LINE_AND_POINT, WORK_PLANE_LINE_PLANE_ANGLE, WORK_PLANE_NORMAL_TO_CURVE,
        WORK_PLANE_OFFSET, WORK_PLANE_PLANE_AND_POINT, WORK_PLANE_THREE_POINTS,
        WORK_PLANE_TWO_LINES, WORK_REF_XY_PLANE,
    },
    wire::{
        CreateWorkPlaneArgs, CreateWorkPlaneResult, EditFeatureArgs, FeatureScalar,
        FlipWorkPlaneArgs, FlipWorkPlaneResult, ListWorkPlanesResult, RedefineWorkPlaneArgs,
        RedefineWorkPlaneResult, WorkPlaneInfo,
    },
};
use oblikovati_foundation::DomainError;
use oblikovati_parameters::ParameterSheet;

/// Create a datum work plane from any of the 7 `WorkPlane` constructors and return its evaluated health.
pub(crate) fn create(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    req: &CreateWorkPlaneArgs,
) -> Result<CreateWorkPlaneResult, DomainError> {
    let def = parse_plane_def(req)?;
    let name = format!("Work Plane {}", doc.features().features().len() + 1);
    let id = doc.append_feature(&name, def)?;
    let evaluated = eval.evaluate(doc)?;
    Ok(CreateWorkPlaneResult {
        index: id.0 as i64,
        ref_: format!("plane/{}", id.0),
        name,
        healthy: evaluated.datum_plane(id).is_ok(),
    })
}

/// Update the driving offset distance or rotation angle on an existing work plane and re-evaluate it.
pub(crate) fn redefine(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    req: &RedefineWorkPlaneArgs,
) -> Result<RedefineWorkPlaneResult, DomainError> {
    let id = FeatureId(req.index as u64);
    let current = doc
        .features()
        .get(id)
        .map_err(|e| wire_err("redefine work plane", e))?
        .definition()
        .clone();
    let val = first_redefine_scalar(req)?;
    doc.replace_feature(id, apply_plane_scalar(&current, val)?)?;
    let evaluated = eval.evaluate(doc)?;
    Ok(RedefineWorkPlaneResult {
        plane: plane_info(doc, &evaluated, id)?,
    })
}

fn first_redefine_scalar(req: &RedefineWorkPlaneArgs) -> Result<f64, DomainError> {
    req.scalars
        .as_deref()
        .and_then(|s| s.first())
        .and_then(|s| parse_length_or_number_cm(&s.value))
        .ok_or_else(|| wire_err("redefine work plane", "numeric scalar"))
}

/// Reverse a placed work plane's normal orientation and return its updated frame.
pub(crate) fn flip_normal(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    req: &FlipWorkPlaneArgs,
) -> Result<FlipWorkPlaneResult, DomainError> {
    let id = FeatureId(req.index as u64);
    doc.flip_work_plane_normal(id)?;
    let evaluated = eval.evaluate(doc)?;
    Ok(FlipWorkPlaneResult {
        plane: plane_info(doc, &evaluated, id)?,
    })
}

/// Collect evaluated frames, constructor kinds, and health status for every work plane in `doc`.
pub(crate) fn list(
    doc: &PartDocument,
    eval: &EvaluatedPart,
) -> Result<ListWorkPlanesResult, DomainError> {
    let mut planes = Vec::new();
    for feat in doc.features().features() {
        if feat.definition().kind() == "work-plane" {
            planes.push(plane_info(doc, eval, feat.id())?);
        }
    }
    Ok(ListWorkPlanesResult {
        planes: Some(planes),
    })
}

pub(crate) fn offset_scalars(
    def: &PartFeatureDefinition,
    params: &ParameterSheet,
) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Offset { distance, .. } = def else {
        return Vec::new();
    };
    vec![scalar(
        0,
        "Offset",
        "cm",
        distance.resolve(params).unwrap_or(0.0),
    )]
}

pub(crate) fn angle_scalars(
    def: &PartFeatureDefinition,
    params: &ParameterSheet,
) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::AtAngleAboutAxis(a) = def else {
        return Vec::new();
    };
    vec![scalar(
        0,
        "Angle",
        "deg",
        a.angle.resolve(params).unwrap_or(0.0).to_degrees(),
    )]
}

pub(crate) fn ref_plane_scalars(
    _def: &PartFeatureDefinition,
    _params: &ParameterSheet,
) -> Vec<FeatureScalar> {
    Vec::new()
}

pub(crate) fn edit_offset(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    apply_plane_scalar(def, first_scalar_f64(req)?)
}

pub(crate) fn edit_angle_axis(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    apply_plane_scalar(def, first_scalar_f64(req)?)
}

pub(crate) fn edit_parallel(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    _def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    parse_parallel(&edit_refs(req)?)
}

pub(crate) fn edit_three_points(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    _def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    parse_three_points(&edit_refs(req)?)
}

pub(crate) fn edit_line_point(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    _def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    parse_line_point(&edit_refs(req)?, false)
}

pub(crate) fn edit_normal_axis(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    _def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    parse_line_point(&edit_refs(req)?, true)
}

pub(crate) fn edit_two_axes(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    _def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    parse_two_axes(&edit_refs(req)?)
}

fn edit_refs(req: &EditFeatureArgs) -> Result<Vec<String>, DomainError> {
    let args = req
        .args
        .0
        .as_ref()
        .filter(|v| !v.is_null())
        .ok_or_else(|| wire_err("edit workPlane", "args with refs array"))?;
    json_str_list(args, "refs")
}

fn parse_plane_def(req: &CreateWorkPlaneArgs) -> Result<PartFeatureDefinition, DomainError> {
    let refs = req.refs.as_deref().unwrap_or_default();
    match req.kind.as_str() {
        "fixed-frame" | "fixed" => parse_fixed_frame(req),
        k if k == WORK_PLANE_OFFSET.0 => parse_offset(refs, &req.offset),
        k if k == WORK_PLANE_PLANE_AND_POINT.0 => parse_parallel(refs),
        k if k == WORK_PLANE_THREE_POINTS.0 => parse_three_points(refs),
        k if k == WORK_PLANE_LINE_AND_POINT.0 => parse_line_point(refs, false),
        k if k == WORK_PLANE_NORMAL_TO_CURVE.0 => parse_line_point(refs, true),
        k if k == WORK_PLANE_LINE_PLANE_ANGLE.0 => parse_angle(refs, &req.angle),
        k if k == WORK_PLANE_TWO_LINES.0 => parse_two_axes(refs),
        other => Err(wire_err(
            "create plane kind",
            format!("supported kind, got {other:?}"),
        )),
    }
}

fn parse_fixed_frame(req: &CreateWorkPlaneArgs) -> Result<PartFeatureDefinition, DomainError> {
    let origin = slice_vec3(req.origin.as_deref()).unwrap_or([0.0, 0.0, 0.0]);
    let x_axis = slice_vec3(req.x_axis.as_deref()).unwrap_or([1.0, 0.0, 0.0]);
    let y_axis = slice_vec3(req.y_axis.as_deref()).unwrap_or([0.0, 1.0, 0.0]);
    let plane = oblikovati_sketch::SketchPlane::from_axis_directions(
        origin,
        x_axis,
        y_axis,
        oblikovati_sketch::SketchPlaneOptions::default(),
    )
    .map_err(|e| wire_err("fixed-frame workPlane", e))?;
    Ok(PartFeatureDefinition::Fixed(plane))
}

fn slice_vec3(raw: Option<&[f64]>) -> Option<[f64; 3]> {
    let s = raw?;
    (s.len() == 3).then(|| [s[0], s[1], s[2]])
}

fn parse_length_or_number_cm(raw: &str) -> Option<f64> {
    let mut parts = raw.split_whitespace();
    let num = parts
        .next()?
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())?;
    let unit = parts.next().unwrap_or("cm");
    match unit.to_ascii_lowercase().as_str() {
        "mm" => Some(num * 0.1),
        "m" => Some(num * 100.0),
        "in" => Some(num * 2.54),
        "ft" => Some(num * 30.48),
        _ => Some(num),
    }
}

fn parse_offset(refs: &[String], offset: &str) -> Result<PartFeatureDefinition, DomainError> {
    let base = plane_ref(
        refs.first()
            .map(String::as_str)
            .unwrap_or(WORK_REF_XY_PLANE),
    )?;
    let dist = parse_length_or_number_cm(offset).unwrap_or(1.0);
    Ok(PartFeatureDefinition::Offset {
        base,
        distance: WorkPlaneDistance::Constant(dist),
    })
}

fn parse_parallel(refs: &[String]) -> Result<PartFeatureDefinition, DomainError> {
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

fn parse_three_points(refs: &[String]) -> Result<PartFeatureDefinition, DomainError> {
    let [p1, p2, p3] = refs else {
        return Err(wire_err("workPlane threePoints", "3 point refs"));
    };
    Ok(PartFeatureDefinition::ThroughThreePoints([
        point_ref(p1)?,
        point_ref(p2)?,
        point_ref(p3)?,
    ]))
}

fn parse_line_point(refs: &[String], normal: bool) -> Result<PartFeatureDefinition, DomainError> {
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

fn parse_angle(refs: &[String], angle_str: &str) -> Result<PartFeatureDefinition, DomainError> {
    let [line, base] = refs else {
        return Err(wire_err("workPlane angle", "2 refs [axis, plane]"));
    };
    let deg = parse_leading_f64(angle_str).unwrap_or(45.0);
    let angle = DatumAngle::constant(deg.to_radians()).map_err(|e| wire_err("plane angle", e))?;
    Ok(PartFeatureDefinition::AtAngleAboutAxis(
        WorkPlaneLineAngle {
            line: axis_ref(line)?,
            base: plane_ref(base)?,
            angle,
        },
    ))
}

fn parse_two_axes(refs: &[String]) -> Result<PartFeatureDefinition, DomainError> {
    let [a1, a2] = refs else {
        return Err(wire_err("workPlane twoLines", "2 axis refs"));
    };
    Ok(PartFeatureDefinition::ThroughTwoAxes([
        axis_ref(a1)?,
        axis_ref(a2)?,
    ]))
}

fn apply_plane_scalar(
    def: &PartFeatureDefinition,
    val: f64,
) -> Result<PartFeatureDefinition, DomainError> {
    match def {
        PartFeatureDefinition::Offset { base, .. } => Ok(PartFeatureDefinition::Offset {
            base: base.clone(),
            distance: WorkPlaneDistance::Constant(val),
        }),
        PartFeatureDefinition::AtAngleAboutAxis(a) => update_angle_plane(a, val),
        _ => Err(wire_err("edit workPlane", "offset or angle work plane")),
    }
}

fn update_angle_plane(
    a: &WorkPlaneLineAngle,
    deg: f64,
) -> Result<PartFeatureDefinition, DomainError> {
    let angle = DatumAngle::constant(deg.to_radians()).map_err(|e| wire_err("plane angle", e))?;
    Ok(PartFeatureDefinition::AtAngleAboutAxis(
        WorkPlaneLineAngle {
            line: a.line,
            base: a.base.clone(),
            angle,
        },
    ))
}

fn plane_info(
    doc: &PartDocument,
    eval: &EvaluatedPart,
    id: FeatureId,
) -> Result<WorkPlaneInfo, DomainError> {
    let feat = doc
        .features()
        .get(id)
        .map_err(|e| wire_err("workPlane", e))?;
    Ok(build_plane_info(id, feat.name(), feat.definition(), eval))
}

fn build_plane_info(
    id: FeatureId,
    name: &str,
    def: &PartFeatureDefinition,
    eval: &EvaluatedPart,
) -> WorkPlaneInfo {
    let (origin, normal, healthy, reason) = plane_eval_fields(eval, id);
    WorkPlaneInfo {
        index: id.0 as i64,
        name: name.into(),
        ref_: format!("plane/{}", id.0),
        origin,
        normal,
        visible: true,
        healthy,
        reason,
        kind: plane_wire_kind(def).into(),
        ..WorkPlaneInfo::default()
    }
}

fn plane_eval_fields(
    eval: &EvaluatedPart,
    id: FeatureId,
) -> (Option<Vec<f64>>, Option<Vec<f64>>, bool, String) {
    match eval.datum_plane(id) {
        Ok(p) => (
            Some(p.recipe().origin.to_vec()),
            Some(crate::vec3::cross(p.recipe().x_axis, p.recipe().y_axis).to_vec()),
            true,
            String::new(),
        ),
        Err(err) => (None, None, false, err.to_string()),
    }
}

fn plane_wire_kind(def: &PartFeatureDefinition) -> &'static str {
    match def {
        PartFeatureDefinition::Offset { .. } => WORK_PLANE_OFFSET.0.as_ref(),
        PartFeatureDefinition::ParallelThroughPoint(_) => WORK_PLANE_PLANE_AND_POINT.0.as_ref(),
        PartFeatureDefinition::ThroughThreePoints(_) => WORK_PLANE_THREE_POINTS.0.as_ref(),
        PartFeatureDefinition::LineThroughPoint(_) => WORK_PLANE_LINE_AND_POINT.0.as_ref(),
        PartFeatureDefinition::NormalToAxis(_) => WORK_PLANE_NORMAL_TO_CURVE.0.as_ref(),
        PartFeatureDefinition::AtAngleAboutAxis(_) => WORK_PLANE_LINE_PLANE_ANGLE.0.as_ref(),
        PartFeatureDefinition::ThroughTwoAxes(_) => WORK_PLANE_TWO_LINES.0.as_ref(),
        _ => WORK_PLANE_OFFSET.0.as_ref(),
    }
}
