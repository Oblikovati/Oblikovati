// SPDX-License-Identifier: GPL-2.0-only
//! Typed wire create, redefine, list, scalar, and edit handlers for all 7 WorkPlane constructors.

use super::linked;
use super::wire_add::{parse_plane_def, redefined};
use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        work_geometry::{DatumAngle, WorkPlaneLineAngle},
    },
    features::{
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
        FlipWorkPlaneResult, ListWorkPlanesResult, RedefineWorkPlaneArgs, RedefineWorkPlaneResult,
        WorkPlaneInfo,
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
    let def = parse_plane_def(doc, req)?;
    let name = format!("Work Plane {}", doc.features().features().len() + 1);
    let id = doc.append_feature(&name, def)?;
    if let Some(visible) = req.visible.as_deref() {
        doc.set_datum_visible(id, *visible)?;
    }
    let evaluated = eval.evaluate(doc)?;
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
    let id = WorkList::Planes.feature_at(doc, req.index)?;
    let current = doc
        .features()
        .get(id)
        .map_err(|e| wire_err("redefine work plane", e))?
        .definition()
        .clone();
    let changed = redefined(doc, &current, req)?;
    doc.replace_feature(id, changed)?;
    let evaluated = eval.evaluate(doc)?;
    Ok(RedefineWorkPlaneResult {
        plane: plane_info(doc, &evaluated, id)?,
    })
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
    Ok(WorkPlaneInfo {
        index: WorkList::Planes.index_of(doc, id)?,
        visible: feat.is_visible(),
        ..build_plane_info(id, feat.name(), feat.definition(), eval)
    })
}

fn build_plane_info(
    id: FeatureId,
    name: &str,
    def: &PartFeatureDefinition,
    eval: &EvaluatedPart,
) -> WorkPlaneInfo {
    let (origin, normal, healthy, reason) = plane_eval_fields(eval, id);
    WorkPlaneInfo {
        name: name.into(),
        ref_: format!("plane/{}", id.0),
        origin,
        normal,
        healthy,
        reason,
        kind: plane_wire_kind(def),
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
