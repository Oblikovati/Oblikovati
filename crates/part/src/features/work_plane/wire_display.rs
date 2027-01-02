// SPDX-License-Identifier: GPL-2.0-only
//! The displayed size of a work plane: Auto-Resize, two corners, and the grounded flag (#1851).
use crate::{
    document::PartDocument,
    eval::EvaluatedPart,
    feature::{FeatureId, part::PartFeatureDefinition, work_geometry::WorkPlaneDisplaySettings},
    features::{
        feature_args::positive_length,
        sized_datum::size_text,
        wire_helpers::{vec3_from, wire_err},
    },
};
use oblikovati_api::wire::{
    METHOD_WORK_PLANES_CREATE as CREATE, METHOD_WORK_PLANES_REDEFINE as REDEFINE,
    RedefineWorkPlaneArgs, WorkPlaneInfo, WorkPlaneScalar,
};
use oblikovati_foundation::{Dimension, DomainError};
use oblikovati_parameters::ParameterSheet;
use oblikovati_sketch::SketchPlaneRecipe;
use serde_json::json;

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

/// Give the shown rectangle the two lengths of `size` around the origin of the plane (#4430).
/// An empty `size` keeps the rectangle.
pub(super) fn set_lengths(
    doc: &mut PartDocument,
    eval: &EvaluatedPart,
    id: FeatureId,
    size: &[String],
) -> Result<(), DomainError> {
    let [width, height] = match size {
        [] => return Ok(()),
        [width, height] => [length_cm(doc, width)?, length_cm(doc, height)?],
        other => return Err(wire_err(format!("{CREATE} size {other:?}"), "two lengths")),
    };
    let plane = eval.datum_plane(id);
    let frame = plane.map_err(|cause| wire_err(format!("{CREATE} size"), cause))?;
    let scale = doc.parameters().units().working_scale();
    let corners = corners_around(frame.recipe(), scale, [width, height]);
    let settings = WorkPlaneDisplaySettings::default().edited(None, None, Some(corners));
    let settings = settings.map_err(|cause| wire_err(format!("{CREATE} size"), cause))?;
    doc.set_plane_display(id, settings)
}

fn length_cm(doc: &PartDocument, text: &str) -> Result<f64, DomainError> {
    let text = size_text(doc, text, Dimension::Length);
    let length = positive_length(doc, &json!({ "size": text }), "size", CREATE)?;
    let length = length.resolve(doc.parameters());
    length.map_err(|cause| wire_err(format!("{CREATE} size {text:?}"), cause))
}

/// Two opposite corners in cm of a rectangle with the origin of `frame` in its center.
fn corners_around(frame: SketchPlaneRecipe, scale: f64, [width, height]: [f64; 2]) -> Corners {
    [-0.5, 0.5].map(|side| {
        std::array::from_fn(|i| {
            let step = frame.x_axis[i] * width + frame.y_axis[i] * height;
            frame.origin[i] * scale + side * step
        })
    })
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

#[cfg(test)]
#[path = "wire_display_tests.rs"]
mod tests;
