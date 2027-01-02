// SPDX-License-Identifier: GPL-2.0-only
//! `features.edit` of `networkSurface` with other curves (#4405).
use super::edits::{mutate_network_op, network_scalar_value, rebuild_surfacing};
use crate::{
    feature::{
        FeatureId,
        surfacing_feature::{SurfacingFeatureDefinition, SurfacingInputRefs, SurfacingOperation},
    },
    features::{
        arg_edit::{edit_with_args, make_again, replace_args},
        spec::prelude::*,
    },
    surfacing::NurbsCurve3D,
};
use oblikovati_api::{json::JsonValue, wire::featureargs::KIND_NETWORK_SURFACE};
use serde_json::{Value, json};

/// A list of points, and the list of selected curves that takes its place.
const SETS: [[&str; 2]; 2] = [["uCurves", "uCurveRefs"], ["vCurves", "vCurveRefs"]];

/// Give the surface the curves of the request. The panel has only selected curves, thus the
/// definition gives the curves that came as points.
pub(super) fn edit_network_curves(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    definition: &SurfacingFeatureDefinition,
    request: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let changes = with_one_source(request.args.0.as_ref());
    let Some(linked) = point_args(definition) else {
        let mut request = request.clone();
        request.args = JsonValue(Some(changes));
        return edit_with_args(doc, eval, &request, &[]);
    };
    let mut args = linked.clone();
    replace_args(&mut args, Some(&changes))?;
    let id = FeatureId(request.id);
    let made = make_again(doc, eval, id, (KIND_NETWORK_SURFACE, &linked, args))?;
    keep_crown(definition, made)
}

/// The crown is not an argument of a new surface, thus the edit takes it from the surface.
fn keep_crown(
    before: &SurfacingFeatureDefinition,
    made: PartFeatureDefinition,
) -> Result<PartFeatureDefinition, DomainError> {
    let crown = network_scalar_value(before.operation());
    let PartFeatureDefinition::Surfacing(surface) = &made else {
        return Ok(made);
    };
    if crown == 0.0 {
        return Ok(made);
    }
    let mut operation = surface.operation().clone();
    mutate_network_op(&mut operation, crown);
    rebuild_surfacing(surface, operation, "networkSurface.edit")
}

/// New points take the place of selected curves, and selected curves take the place of points.
fn with_one_source(changes: Option<&Value>) -> Value {
    let mut changes = changes.cloned().unwrap_or_default();
    let Some(args) = changes.as_object_mut() else {
        return changes;
    };
    for [points, selected] in SETS {
        for (given, other) in [(points, selected), (selected, points)] {
            if args.get(given).is_some_and(|value| !value.is_null()) && !args.contains_key(other) {
                args.insert(other.into(), Value::Null);
            }
        }
    }
    changes
}

/// The arguments of a surface whose curves came as points: these are the control points.
fn point_args(definition: &SurfacingFeatureDefinition) -> Option<Value> {
    if *definition.input_refs() != SurfacingInputRefs::default() {
        return None;
    }
    let points = |curves: &[NurbsCurve3D]| -> Vec<_> {
        let curves = curves.iter();
        curves.map(|curve| curve.control_points.clone()).collect()
    };
    match definition.operation() {
        SurfacingOperation::Skin { sections, .. } => Some(json!({ "uCurves": points(sections) })),
        SurfacingOperation::Network {
            u_curves, v_curves, ..
        } => Some(json!({ "uCurves": points(u_curves), "vCurves": points(v_curves) })),
        _ => None,
    }
}
