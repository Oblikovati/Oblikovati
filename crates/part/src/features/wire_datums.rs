// SPDX-License-Identifier: GPL-2.0-only
//! Typed wire create, redefine, edit, and list handlers for all 7 WorkPlane constructors,
//! 2 WorkAxis constructors, and 2 WorkPoint constructors.

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        work_axis::{WorkAxisLine, WorkAxisReference},
        work_geometry::{
            DatumAngle, DatumLength, WorkAxisPoints, WorkPlaneLineAngle, WorkPlaneLinePoint,
            WorkPlaneThroughPoint, WorkPointReference,
        },
        work_plane::{WorkPlaneDistance, WorkPlaneReference},
    },
    features::{
        wire_add::wire_err,
        wire_edit::{first_scalar_f64, parse_leading_f64, scalar},
    },
};
use oblikovati_api::{
    types::{
        WORK_AXIS_LINE, WORK_AXIS_TWO_POINTS, WORK_PLANE_LINE_AND_POINT,
        WORK_PLANE_LINE_PLANE_ANGLE, WORK_PLANE_NORMAL_TO_CURVE, WORK_PLANE_OFFSET,
        WORK_PLANE_PLANE_AND_POINT, WORK_PLANE_THREE_POINTS, WORK_PLANE_TWO_LINES,
        WORK_POINT_ON_POINT, WORK_POINT_POSITION, WORK_REF_CENTER, WORK_REF_X_AXIS,
        WORK_REF_XY_PLANE, WORK_REF_XZ_PLANE, WORK_REF_Y_AXIS, WORK_REF_YZ_PLANE, WORK_REF_Z_AXIS,
    },
    wire::{
        CreateWorkAxisArgs, CreateWorkAxisResult, CreateWorkPlaneArgs, CreateWorkPlaneResult,
        CreateWorkPointArgs, CreateWorkPointResult, EditFeatureArgs, FeatureScalar,
        ListWorkAxesResult, ListWorkPlanesResult, ListWorkPointsResult, RedefineWorkPlaneArgs,
        RedefineWorkPlaneResult, WorkAxisInfo, WorkPlaneInfo, WorkPointInfo,
    },
};
use oblikovati_foundation::DomainError;
use oblikovati_sketch::WorkPlaneOrigin;

/// Report whether `def` is a datum feature (work plane, axis, or point).
pub(crate) fn is_datum(def: &PartFeatureDefinition) -> bool {
    matches!(def.kind(), "work-plane" | "work-axis" | "work-point")
}

/// Handle `METHOD_WORK_PLANES_CREATE` for all 7 WorkPlane constructors.
pub(crate) fn create_work_plane(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    req: &CreateWorkPlaneArgs,
) -> Result<CreateWorkPlaneResult, DomainError> {
    let def = parse_work_plane_def(req)?;
    let name = format!("Work Plane {}", doc.features().features().len() + 1);
    let id = doc.append_feature(&name, def)?;
    let evaluated = eval.evaluate(doc)?;
    let healthy = evaluated.datum_plane(id).is_ok();
    Ok(CreateWorkPlaneResult {
        index: id.0 as i64,
        ref_: format!("plane/{}", id.0),
        name,
        healthy,
    })
}

/// Handle `METHOD_WORK_PLANES_REDEFINE` updating distance/angle on an existing WorkPlane.
pub(crate) fn redefine_work_plane(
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
    let val = redefine_scalar(req)?;
    doc.replace_feature(id, apply_plane_scalar(&current, val)?)?;
    let evaluated = eval.evaluate(doc)?;
    Ok(RedefineWorkPlaneResult {
        plane: work_plane_info(doc, &evaluated, id)?,
    })
}

fn redefine_scalar(req: &RedefineWorkPlaneArgs) -> Result<f64, DomainError> {
    req.scalars
        .as_deref()
        .and_then(|s| s.first())
        .and_then(|s| parse_leading_f64(&s.value))
        .ok_or_else(|| wire_err("redefine work plane", "numeric scalar"))
}

/// Handle `METHOD_WORK_AXES_CREATE` for `WorkAxis.Line` and `WorkAxis.ThroughPoints`.
pub(crate) fn create_work_axis(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    req: &CreateWorkAxisArgs,
) -> Result<CreateWorkAxisResult, DomainError> {
    let def = parse_work_axis_def(req)?;
    let name = format!("Work Axis {}", doc.features().features().len() + 1);
    let id = doc.append_feature(&name, def)?;
    let _ = eval.evaluate(doc)?;
    Ok(CreateWorkAxisResult {
        index: id.0 as i64,
        ref_: format!("axis/{}", id.0),
        name,
        healthy: true,
        reason: String::new(),
    })
}

/// Handle `METHOD_WORK_POINTS_CREATE` for `WorkPoint.Coordinates` and `WorkPoint.AtReference`.
pub(crate) fn create_work_point(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    req: &CreateWorkPointArgs,
) -> Result<CreateWorkPointResult, DomainError> {
    let def = parse_work_point_def(req)?;
    let name = format!("Work Point {}", doc.features().features().len() + 1);
    let id = doc.append_feature(&name, def)?;
    let _ = eval.evaluate(doc)?;
    Ok(CreateWorkPointResult {
        index: id.0 as i64,
        ref_: format!("point/{}", id.0),
        name,
        healthy: true,
        reason: String::new(),
    })
}

/// Handle `METHOD_FEATURES_EDIT` when targeting any datum feature.
pub(crate) fn edit_datum(
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    match def {
        PartFeatureDefinition::Offset { .. } | PartFeatureDefinition::AtAngleAboutAxis(_) => {
            apply_plane_scalar(def, first_scalar_f64(req)?)
        }
        PartFeatureDefinition::Axis(line) => edit_work_axis(line, first_scalar_f64(req)?),
        PartFeatureDefinition::Point(coords) => Ok(PartFeatureDefinition::Point([
            DatumLength::Constant(first_scalar_f64(req)?),
            coords[1],
            coords[2],
        ])),
        d if is_datum(d) => Ok(d.clone()),
        _ => Err(wire_err("edit datum", "datum feature definition")),
    }
}

fn edit_work_axis(line: &WorkAxisLine, x: f64) -> Result<PartFeatureDefinition, DomainError> {
    let mut o = line.origin();
    o[0] = x;
    WorkAxisLine::new(o, line.direction())
        .map(PartFeatureDefinition::Axis)
        .map_err(|e| wire_err("edit work axis", e))
}

/// Extract scalars for `METHOD_FEATURES_GET` on datum features.
pub(crate) fn datum_scalars(doc: &PartDocument, def: &PartFeatureDefinition) -> Vec<FeatureScalar> {
    let p = doc.parameters();
    let item = match def {
        PartFeatureDefinition::Offset { distance, .. } => {
            scalar(0, "Offset", "cm", distance.resolve(p).unwrap_or(0.0))
        }
        PartFeatureDefinition::AtAngleAboutAxis(a) => scalar(
            0,
            "Angle",
            "deg",
            a.angle.resolve(p).unwrap_or(0.0).to_degrees(),
        ),
        PartFeatureDefinition::Axis(line) => scalar(0, "Origin X", "cm", line.origin()[0]),
        PartFeatureDefinition::Point(c) => scalar(0, "X", "cm", c[0].resolve(p).unwrap_or(0.0)),
        _ => return Vec::new(),
    };
    vec![item]
}

/// Handle `METHOD_WORK_PLANES_LIST`.
pub(crate) fn list_work_planes(
    doc: &PartDocument,
    eval: &crate::eval::EvaluatedPart,
) -> Result<ListWorkPlanesResult, DomainError> {
    let mut planes = Vec::new();
    for feat in doc.features().features() {
        if feat.definition().kind() == "work-plane" {
            planes.push(work_plane_info(doc, eval, feat.id())?);
        }
    }
    Ok(ListWorkPlanesResult {
        planes: Some(planes),
    })
}

/// Handle `METHOD_WORK_AXES_LIST`.
pub(crate) fn list_work_axes(doc: &PartDocument) -> ListWorkAxesResult {
    let axes = doc
        .features()
        .features()
        .iter()
        .filter(|f| f.definition().kind() == "work-axis")
        .map(|f| WorkAxisInfo {
            index: f.id().0 as i64,
            name: f.name().into(),
            ref_: format!("axis/{}", f.id().0),
            kind: WORK_AXIS_LINE.0.into_owned(),
            origin: Some(vec![0.0, 0.0, 0.0]),
            direction: Some(vec![0.0, 0.0, 1.0]),
            is_origin: false,
            ..WorkAxisInfo::default()
        })
        .collect();
    ListWorkAxesResult { axes: Some(axes) }
}

/// Handle `METHOD_WORK_POINTS_LIST`.
pub(crate) fn list_work_points(doc: &PartDocument) -> ListWorkPointsResult {
    let points = doc
        .features()
        .features()
        .iter()
        .filter(|f| f.definition().kind() == "work-point")
        .map(|f| WorkPointInfo {
            index: f.id().0 as i64,
            name: f.name().into(),
            ref_: format!("point/{}", f.id().0),
            position: Some(vec![0.0, 0.0, 0.0]),
            is_origin: false,
            visible: true,
            healthy: true,
            ..WorkPointInfo::default()
        })
        .collect();
    ListWorkPointsResult {
        points: Some(points),
    }
}

fn parse_work_plane_def(req: &CreateWorkPlaneArgs) -> Result<PartFeatureDefinition, DomainError> {
    let refs = req.refs.as_deref().unwrap_or_default();
    match req.kind.as_str() {
        k if k == WORK_PLANE_OFFSET.0 => parse_offset_plane(refs, &req.offset),
        k if k == WORK_PLANE_PLANE_AND_POINT.0 => parse_parallel_plane(refs),
        k if k == WORK_PLANE_THREE_POINTS.0 => parse_three_points_plane(refs),
        k if k == WORK_PLANE_LINE_AND_POINT.0 => parse_line_point_plane(refs, false),
        k if k == WORK_PLANE_NORMAL_TO_CURVE.0 => parse_line_point_plane(refs, true),
        k if k == WORK_PLANE_LINE_PLANE_ANGLE.0 => parse_angle_plane(refs, &req.angle),
        k if k == WORK_PLANE_TWO_LINES.0 => parse_two_axes_plane(refs),
        other => Err(wire_err(
            "workPlanes.create kind",
            format!("supported kind, got {other:?}"),
        )),
    }
}

fn parse_offset_plane(refs: &[String], offset: &str) -> Result<PartFeatureDefinition, DomainError> {
    let base = plane_ref(
        refs.first()
            .map(String::as_str)
            .unwrap_or(WORK_REF_XY_PLANE),
    )?;
    let dist = parse_leading_f64(offset).unwrap_or(1.0);
    Ok(PartFeatureDefinition::Offset {
        base,
        distance: WorkPlaneDistance::Constant(dist),
    })
}

fn parse_parallel_plane(refs: &[String]) -> Result<PartFeatureDefinition, DomainError> {
    let [p, pt] = refs else {
        return Err(wire_err(
            "workPlanes.create parallel",
            "2 refs [plane, point]",
        ));
    };
    Ok(PartFeatureDefinition::ParallelThroughPoint(
        WorkPlaneThroughPoint {
            base: plane_ref(p)?,
            point: point_ref(pt)?,
        },
    ))
}

fn parse_three_points_plane(refs: &[String]) -> Result<PartFeatureDefinition, DomainError> {
    let [p1, p2, p3] = refs else {
        return Err(wire_err("workPlanes.create threePoints", "3 point refs"));
    };
    Ok(PartFeatureDefinition::ThroughThreePoints([
        point_ref(p1)?,
        point_ref(p2)?,
        point_ref(p3)?,
    ]))
}

fn parse_line_point_plane(
    refs: &[String],
    normal: bool,
) -> Result<PartFeatureDefinition, DomainError> {
    let [line, pt] = refs else {
        return Err(wire_err(
            "workPlanes.create linePoint",
            "2 refs [axis, point]",
        ));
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

fn parse_angle_plane(
    refs: &[String],
    angle_str: &str,
) -> Result<PartFeatureDefinition, DomainError> {
    let [line, base] = refs else {
        return Err(wire_err("workPlanes.create angle", "2 refs [axis, plane]"));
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

fn parse_two_axes_plane(refs: &[String]) -> Result<PartFeatureDefinition, DomainError> {
    let [a1, a2] = refs else {
        return Err(wire_err("workPlanes.create twoLines", "2 axis refs"));
    };
    Ok(PartFeatureDefinition::ThroughTwoAxes([
        axis_ref(a1)?,
        axis_ref(a2)?,
    ]))
}

fn parse_work_axis_def(req: &CreateWorkAxisArgs) -> Result<PartFeatureDefinition, DomainError> {
    match req.kind.as_str() {
        k if k == WORK_AXIS_LINE.0 => {
            let o = vec3_from(req.origin.as_deref(), [0.0, 0.0, 0.0])?;
            let d = vec3_from(req.direction.as_deref(), [0.0, 0.0, 1.0])?;
            WorkAxisLine::new(o, d)
                .map(PartFeatureDefinition::Axis)
                .map_err(|e| wire_err("workAxes.create line", e))
        }
        k if k == WORK_AXIS_TWO_POINTS.0 => {
            let refs = req.refs.as_deref().unwrap_or_default();
            let [p1, p2] = refs else {
                return Err(wire_err("workAxes.create twoPoints", "2 point refs"));
            };
            Ok(PartFeatureDefinition::AxisThroughPoints(WorkAxisPoints {
                first: point_ref(p1)?,
                second: point_ref(p2)?,
            }))
        }
        other => Err(wire_err(
            "workAxes.create kind",
            format!("supported kind, got {other:?}"),
        )),
    }
}

fn parse_work_point_def(req: &CreateWorkPointArgs) -> Result<PartFeatureDefinition, DomainError> {
    match req.kind.as_str() {
        "" => parse_point_coords(req.at.as_deref()),
        k if k == WORK_POINT_POSITION.0 => parse_point_coords(req.at.as_deref()),
        k if k == WORK_POINT_ON_POINT.0 => {
            let refs = req.refs.as_deref().unwrap_or_default();
            let [r] = refs else {
                return Err(wire_err("workPoints.create onPoint", "1 point ref"));
            };
            Ok(PartFeatureDefinition::PointAtReference(point_ref(r)?))
        }
        other => Err(wire_err(
            "workPoints.create kind",
            format!("supported kind, got {other:?}"),
        )),
    }
}

fn parse_point_coords(raw: Option<&[f64]>) -> Result<PartFeatureDefinition, DomainError> {
    let coords = vec3_from(raw, [0.0, 0.0, 0.0])?;
    Ok(PartFeatureDefinition::Point(
        coords.map(DatumLength::Constant),
    ))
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
        PartFeatureDefinition::AtAngleAboutAxis(a) => {
            let angle =
                DatumAngle::constant(val.to_radians()).map_err(|e| wire_err("plane angle", e))?;
            Ok(PartFeatureDefinition::AtAngleAboutAxis(
                WorkPlaneLineAngle {
                    line: a.line,
                    base: a.base.clone(),
                    angle,
                },
            ))
        }
        _ => Ok(def.clone()),
    }
}

fn work_plane_info(
    doc: &PartDocument,
    eval: &crate::eval::EvaluatedPart,
    id: FeatureId,
) -> Result<WorkPlaneInfo, DomainError> {
    let feat = doc
        .features()
        .get(id)
        .map_err(|e| wire_err("workPlane", e))?;
    let plane = eval.datum_plane(id).ok();
    let origin = plane.as_ref().map(|p| p.recipe().origin.to_vec());
    let normal = plane
        .as_ref()
        .map(|p| crate::vec3::cross(p.recipe().x_axis, p.recipe().y_axis).to_vec());
    Ok(WorkPlaneInfo {
        index: id.0 as i64,
        name: feat.name().into(),
        ref_: format!("plane/{}", id.0),
        origin,
        normal,
        is_origin: false,
        visible: true,
        healthy: plane.is_some(),
        ..WorkPlaneInfo::default()
    })
}

fn plane_ref(raw: &str) -> Result<WorkPlaneReference, DomainError> {
    match raw {
        WORK_REF_XY_PLANE => Ok(WorkPlaneReference::Origin(WorkPlaneOrigin::XY)),
        WORK_REF_XZ_PLANE => Ok(WorkPlaneReference::Origin(WorkPlaneOrigin::XZ)),
        WORK_REF_YZ_PLANE => Ok(WorkPlaneReference::Origin(WorkPlaneOrigin::YZ)),
        other => parse_datum_id(other, "plane/").map(WorkPlaneReference::Feature),
    }
}

fn axis_ref(raw: &str) -> Result<WorkAxisReference, DomainError> {
    match raw {
        WORK_REF_X_AXIS => Ok(WorkAxisReference::OriginX),
        WORK_REF_Y_AXIS => Ok(WorkAxisReference::OriginY),
        WORK_REF_Z_AXIS => Ok(WorkAxisReference::OriginZ),
        other => parse_datum_id(other, "axis/").map(WorkAxisReference::Feature),
    }
}

fn point_ref(raw: &str) -> Result<WorkPointReference, DomainError> {
    if raw == WORK_REF_CENTER {
        return Ok(WorkPointReference::Origin);
    }
    parse_datum_id(raw, "point/").map(WorkPointReference::Feature)
}

fn parse_datum_id(raw: &str, prefix: &str) -> Result<FeatureId, DomainError> {
    let digits = raw.strip_prefix(prefix).unwrap_or(raw);
    digits
        .parse::<u64>()
        .map(FeatureId)
        .map_err(|_| wire_err(prefix, format!("valid datum ref {raw:?}")))
}

fn vec3_from(raw: Option<&[f64]>, default: [f64; 3]) -> Result<[f64; 3], DomainError> {
    let Some(slice) = raw else {
        return Ok(default);
    };
    let arr = <[f64; 3]>::try_from(slice).map_err(|_| wire_err("vec3", "3 finite f64 values"))?;
    if arr.iter().any(|v| !v.is_finite()) {
        return Err(wire_err("vec3", "finite coordinates"));
    }
    Ok(arr)
}
