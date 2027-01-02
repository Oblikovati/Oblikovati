// SPDX-License-Identifier: GPL-2.0-only
//! The displayed size of a work plane: Auto-Resize, two corners, and the grounded flag (#1851).
use crate::{
    document::PartDocument,
    eval::EvaluatedPart,
    feature::{FeatureId, part::PartFeatureDefinition, work_geometry::WorkPlaneDisplaySettings},
    features::wire_helpers::{vec3_from, wire_err},
};
use oblikovati_api::wire::{
    METHOD_WORK_PLANES_REDEFINE as REDEFINE, RedefineWorkPlaneArgs, WorkPlaneInfo, WorkPlaneScalar,
};
use oblikovati_foundation::DomainError;
use oblikovati_parameters::ParameterSheet;

use super::wire::{angle_scalars, offset_scalars};

type Corners = [[f64; 3]; 2];

/// The settings that the plane gets from `req`, or nothing when `req` does not change them.
pub(super) fn new_settings(
    current: &WorkPlaneDisplaySettings,
    req: &RedefineWorkPlaneArgs,
) -> Result<Option<WorkPlaneDisplaySettings>, DomainError> {
    let corners = req.size.as_deref().filter(|size| !size.is_empty());
    let corners = corners.map(corners_from).transpose()?;
    let flag = |value: &Option<Box<bool>>| value.as_deref().copied();
    let (auto_resize, grounded) = (flag(&req.auto_resize), flag(&req.grounded));
    if corners.is_some() && auto_resize == Some(true) {
        let subject = format!("{REDEFINE} size with autoResize true");
        return Err(wire_err(subject, "a size or an automatic size"));
    }
    if corners.is_none() && auto_resize.is_none() && grounded.is_none() {
        return Ok(None);
    }
    let next = current.edited(auto_resize, grounded, corners);
    next.map(Some).map_err(|cause| wire_err(REDEFINE, cause))
}

fn corners_from(size: &[Option<Vec<f64>>]) -> Result<Corners, DomainError> {
    let [Some(first), Some(second)] = size else {
        let subject = format!("{REDEFINE} size {size:?}");
        return Err(wire_err(subject, "two corners [x, y, z] in cm"));
    };
    let corner = |values: &Vec<f64>| vec3_from(Some(values), [0.0; 3]);
    Ok([corner(first)?, corner(second)?])
}

/// The view cannot show a plane whose two corners are on one line of its directions.
pub(super) fn require_rectangle(
    doc: &PartDocument,
    eval: &EvaluatedPart,
    id: FeatureId,
) -> Result<(), DomainError> {
    if eval.datum_plane(id).is_ok() && eval.plane_size(doc, id).is_none() {
        let subject = format!("{REDEFINE} size of plane/{}", id.0);
        return Err(wire_err(subject, "opposite corners of a rectangle"));
    }
    Ok(())
}

pub(super) fn with_display(
    info: WorkPlaneInfo,
    doc: &PartDocument,
    eval: &EvaluatedPart,
    (id, settings): (FeatureId, &WorkPlaneDisplaySettings),
) -> WorkPlaneInfo {
    let size = eval.plane_size(doc, id);
    WorkPlaneInfo {
        auto_resize: settings.auto_resize(),
        grounded: settings.grounded(),
        size: size.map(|corners| corners.map(|it| Some(it.to_vec())).to_vec()),
        ..info
    }
}

/// The values that `workPlanes.redefine` can change; `None` for a plane without a distance or
/// an angle.
pub(super) fn editable_scalars(
    def: &PartFeatureDefinition,
    params: &ParameterSheet,
) -> Option<Vec<WorkPlaneScalar>> {
    let scalars = offset_scalars(def, params).into_iter();
    let scalars = scalars.chain(angle_scalars(def, params));
    let scalars: Vec<_> = scalars
        .map(|scalar| WorkPlaneScalar {
            index: scalar.index,
            label: scalar.label,
            unit: scalar.unit,
            value: scalar.value,
        })
        .collect();
    (!scalars.is_empty()).then_some(scalars)
}
