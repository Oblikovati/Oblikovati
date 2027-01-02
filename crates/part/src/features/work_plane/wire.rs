// SPDX-License-Identifier: GPL-2.0-only
//! Typed wire create, redefine, list, scalar, and edit handlers for all 7 WorkPlane constructors.

use super::linked;
use super::{
    wire_add::{parse_plane_def, redefine_plane},
    wire_display::{editable_scalars, new_settings, require_rectangle, set_lengths, with_display},
};
use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        work_geometry::{DatumAngle, WorkPlaneLineAngle},
    },
    features::{
        linked_args::SizeLinks,
        new_datum::DatumLabel,
        sized_datum::{size_text, with_sizes},
        wire_ext::{decode_json, encode_json},
        wire_helpers::{scalar, wire_err},
        wire_index::WorkList,
    },
};
use oblikovati_api::{
    types::{
        WORK_PLANE_FIXED, WORK_PLANE_LINE_AND_POINT, WORK_PLANE_LINE_PLANE_ANGLE,
        WORK_PLANE_NORMAL_TO_CURVE, WORK_PLANE_OFFSET, WORK_PLANE_PLANE_AND_POINT,
        WORK_PLANE_THREE_POINTS, WORK_PLANE_TWO_LINES,
    },
    wire::{
        CreateWorkPlaneArgs, CreateWorkPlaneResult, FeatureScalar, FlipWorkPlaneArgs,
        FlipWorkPlaneResult, ListWorkPlanesResult, METHOD_WORK_PLANES_CREATE,
        RedefineWorkPlaneArgs, RedefineWorkPlaneResult, WorkPlaneInfo,
    },
};
use oblikovati_foundation::{Dimension, DomainError};
use oblikovati_parameters::ParameterSheet;
use serde_json::{Value, json};

/// Create a datum work plane from any of the 7 `WorkPlane` constructors and return its evaluated health.
pub(crate) fn create(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    req: &CreateWorkPlaneArgs,
) -> Result<CreateWorkPlaneResult, DomainError> {
    create_sized(doc, eval, req, SizeLinks::Make)
}

/// Answer the request of the panel of a work plane.
pub(crate) fn create_from_json(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    body: &Value,
    links: SizeLinks,
) -> Result<String, DomainError> {
    let req = decode_json(METHOD_WORK_PLANES_CREATE, &body.to_string())?;
    encode_json(&create_sized(doc, eval, &req, links)?)
}

fn create_sized(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    req: &CreateWorkPlaneArgs,
    links: SizeLinks,
) -> Result<CreateWorkPlaneResult, DomainError> {
    let sizes = json!({
        "offset": size_text(doc, &req.offset, Dimension::Length),
        "angle": size_text(doc, &req.angle, Dimension::Angle),
    });
    let def = with_sizes(doc, &sizes, links, |doc, sizes| {
        sized_plane(doc, req, sizes)
    })?;
    let size = req.size.as_deref().unwrap_or_default();
    place(doc, eval, def, label_of(req), size)
}

fn label_of(req: &CreateWorkPlaneArgs) -> DatumLabel<'_> {
    DatumLabel {
        name: &req.name,
        shows_name: req.show_name,
        visible: req.visible.as_deref().copied(),
    }
}

/// The plane of `req` with the texts in `sizes` for its numbers.
fn sized_plane(
    doc: &PartDocument,
    req: &CreateWorkPlaneArgs,
    sizes: &Value,
) -> Result<PartFeatureDefinition, DomainError> {
    let text = |key: &str| sizes[key].as_str().unwrap_or_default().to_owned();
    let mut sized = req.clone();
    (sized.offset, sized.angle) = (text("offset"), text("angle"));
    parse_plane_def(doc, &sized)
}

fn place(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    def: PartFeatureDefinition,
    label: DatumLabel<'_>,
    size: &[String],
) -> Result<CreateWorkPlaneResult, DomainError> {
    let (id, name) = label.append(doc, WorkList::Planes, def)?;
    let evaluated = eval.evaluate(doc)?;
    set_lengths(doc, &evaluated, id, size)?;
    Ok(CreateWorkPlaneResult {
        index: WorkList::Planes.index_of(doc, id)?,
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
    if let Some(plane) = super::origin_frame::resized(doc, req) {
        return Ok(RedefineWorkPlaneResult { plane });
    }
    let id = WorkList::Planes.feature_at(doc, req.index)?;
    // A refused value must not change the part.
    let mut edited = doc.clone();
    redefine_inputs(&mut edited, id, req)?;
    let evaluated = eval.evaluate(&mut edited)?;
    require_rectangle(&edited, &evaluated, id)?;
    let plane = plane_info(&edited, &evaluated, id)?;
    *doc = edited;
    Ok(RedefineWorkPlaneResult { plane })
}

fn redefine_inputs(
    doc: &mut PartDocument,
    id: FeatureId,
    req: &RedefineWorkPlaneArgs,
) -> Result<(), DomainError> {
    let placed = doc.features().get(id);
    let placed = placed.map_err(|e| wire_err("redefine work plane", e))?;
    let current = placed.definition().clone();
    let settings = new_settings(placed.plane_display_settings(), req)?;
    if req.scalars.is_some() || req.repick.is_some() {
        redefine_plane(doc, id, &current, req)?;
    }
    settings.map_or(Ok(()), |settings| doc.set_plane_display(id, settings))
}

/// Reverse a placed work plane's normal orientation and return its updated frame.
pub(crate) fn flip_normal(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    req: &FlipWorkPlaneArgs,
) -> Result<FlipWorkPlaneResult, DomainError> {
    let id = WorkList::Planes.feature_at(doc, req.index)?;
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
    let mut planes = super::origin_frame::planes(doc);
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
    let Some(angle) = linked::angle(def) else {
        return Vec::new();
    };
    vec![scalar(
        0,
        "Angle",
        "deg",
        angle.resolve(params).unwrap_or(0.0).to_degrees(),
    )]
}

pub(crate) fn ref_plane_scalars(
    _def: &PartFeatureDefinition,
    _params: &ParameterSheet,
) -> Vec<FeatureScalar> {
    Vec::new()
}

pub(crate) use super::wire_edit::{
    edit_angle_axis, edit_line_point, edit_normal_axis, edit_offset, edit_parallel,
    edit_three_points, edit_two_axes,
};

pub(super) fn update_angle_plane(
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
    let info = WorkPlaneInfo {
        index: WorkList::Planes.index_of(doc, id)?,
        visible: feat.is_visible(),
        show_name: feat.shows_name(),
        scalars: editable_scalars(feat.definition(), doc.parameters()),
        ..build_plane_info(id, feat.name(), feat.definition(), eval)
    };
    let settings = feat.plane_display_settings();
    Ok(with_display(info, doc, eval, (id, settings)))
}

fn build_plane_info(
    id: FeatureId,
    name: &str,
    def: &PartFeatureDefinition,
    eval: &EvaluatedPart,
) -> WorkPlaneInfo {
    WorkPlaneInfo {
        name: name.into(),
        ref_: format!("plane/{}", id.0),
        kind: plane_wire_kind(def),
        ..plane_frame(eval, id)
    }
}

/// The current frame, or why the plane has none.
fn plane_frame(eval: &EvaluatedPart, id: FeatureId) -> WorkPlaneInfo {
    match eval.datum_plane(id) {
        Ok(plane) => {
            let frame = plane.recipe();
            let normal = crate::vec3::cross(frame.x_axis, frame.y_axis);
            WorkPlaneInfo {
                origin: Some(frame.origin.to_vec()),
                normal: Some(normal.to_vec()),
                x_axis: Some(frame.x_axis.to_vec()),
                y_axis: Some(frame.y_axis.to_vec()),
                healthy: true,
                ..WorkPlaneInfo::default()
            }
        }
        Err(cause) => WorkPlaneInfo {
            reason: eval.datum_reason(id, &cause),
            ..WorkPlaneInfo::default()
        },
    }
}

fn plane_wire_kind(def: &PartFeatureDefinition) -> String {
    let kind = match def {
        PartFeatureDefinition::WorkPlaneExtended(_) => return linked::described(def).0,
        PartFeatureDefinition::Fixed(_) => WORK_PLANE_FIXED.0,
        PartFeatureDefinition::ParallelThroughPoint(_) => WORK_PLANE_PLANE_AND_POINT.0,
        PartFeatureDefinition::ThroughThreePoints(_) => WORK_PLANE_THREE_POINTS.0,
        PartFeatureDefinition::LineThroughPoint(_) => WORK_PLANE_LINE_AND_POINT.0,
        PartFeatureDefinition::NormalToAxis(_) => WORK_PLANE_NORMAL_TO_CURVE.0,
        PartFeatureDefinition::AtAngleAboutAxis(_) => WORK_PLANE_LINE_PLANE_ANGLE.0,
        PartFeatureDefinition::ThroughTwoAxes(_) => WORK_PLANE_TWO_LINES.0,
        _ => WORK_PLANE_OFFSET.0,
    };
    kind.into_owned()
}
