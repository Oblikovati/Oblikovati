// SPDX-License-Identifier: GPL-2.0-only
//! The numbers of a surface offset and `features.edit` with them or with other arguments.
use super::{
    super::{edits::rebuild_surfacing, panel_parts::operation},
    CORNER_LABELS, MIN_SPAN, MODE, STRUCTURE, TOLERANCE,
};
use crate::{
    feature::surfacing_feature::SurfacingOperation,
    features::{arg_edit::edit_with_args, spec::prelude::*, wire_helpers::scalar_f64_at},
};
use serde_json::Map;

const LABEL: &str = "surfaceOffset.edit";

/// The distance, or the distances of the four corners.
pub(in super::super) fn offset_scalars(
    def: &PartFeatureDefinition,
    _: &ParameterSheet,
) -> Vec<FeatureScalar> {
    let Some(SurfacingOperation::SurfaceOffset {
        distance, recipe, ..
    }) = operation(def)
    else {
        return Vec::new();
    };
    let Some(corners) = recipe.corners else {
        return vec![scalar(0, "Distance", "cm", *distance)];
    };
    let corners = (0..).zip(CORNER_LABELS).zip(corners);
    let corners = corners.map(|((index, label), distance)| scalar(index, label, "cm", distance));
    corners.collect()
}

/// The arguments of `features.add`, for example another surface, or the numbers.
pub(in super::super) fn offset_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    current: &PartFeatureDefinition,
    request: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    if !request.args.is_empty() {
        return edit_arguments(doc, eval, request);
    }
    let PartFeatureDefinition::Surfacing(surface) = current else {
        return Err(wire_err(LABEL, "SurfaceOffset definition"));
    };
    let mut operation = surface.operation().clone();
    edit_numbers(&mut operation, request)?;
    rebuild_surfacing(surface, operation, LABEL)
}

fn edit_numbers(
    operation: &mut SurfacingOperation,
    request: &EditFeatureArgs,
) -> Result<(), DomainError> {
    let SurfacingOperation::SurfaceOffset {
        distance, recipe, ..
    } = operation
    else {
        return Err(wire_err(LABEL, "SurfaceOffset definition"));
    };
    match &mut recipe.corners {
        None => *distance = first_scalar_f64(request)?,
        Some(corners) => edit_corners(corners, request)?,
    }
    Ok(())
}

fn edit_corners(corners: &mut [f64; 4], request: &EditFeatureArgs) -> Result<(), DomainError> {
    let numbers = (0..).zip(corners);
    let given: Vec<_> = numbers
        .filter_map(|(index, corner)| Some((corner, scalar_f64_at(request, index)?)))
        .collect();
    if given.is_empty() {
        return Err(wire_err(LABEL, "a number for one of the scalars 0 to 3"));
    }
    given
        .into_iter()
        .for_each(|(corner, number)| *corner = number);
    Ok(())
}

/// Another mode does not keep the sizes of the mode before it, which the client possibly never gave.
fn edit_arguments(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    request: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let mut request = request.clone();
    let changes = request.args.0.as_mut().and_then(Value::as_object_mut);
    let has_mode = |changes: &&mut Map<String, Value>| changes.contains_key(MODE);
    if let Some(changes) = changes.filter(has_mode) {
        for key in [TOLERANCE, MIN_SPAN, STRUCTURE] {
            changes.entry(key).or_insert(Value::Null);
        }
    }
    edit_with_args(doc, eval, &request, &[])
}
