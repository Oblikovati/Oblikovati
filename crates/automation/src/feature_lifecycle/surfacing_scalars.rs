// SPDX-License-Identifier: GPL-2.0-only
//! Surfacing scalar extraction (expression-backed `parameter_expressions` + primary scalars)
//! and `args` JSON merge-patch editing for `features.edit` (G4, #4251).

use super::surfacing_detail::RichFeatureScalar;
use oblikovati_api::Error;
use oblikovati_model::{
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        surfacing_feature::{
            SurfacingFeatureDefinition, SurfacingOperation, apply_parameter_expressions,
        },
    },
    history::DocumentSnapshot,
};

pub(super) fn surfacing_scalars(
    def: &SurfacingFeatureDefinition,
    snapshot: &DocumentSnapshot,
) -> Vec<RichFeatureScalar> {
    let mut out = Vec::new();
    let unit = snapshot
        .parameters
        .units()
        .preferred_name(oblikovati_model::quantity::Dimension::Length)
        .to_string();
    let scale = snapshot.parameters.units().working_scale();
    let refs = def.input_refs();

    for (key, expr) in &refs.parameter_expressions {
        let value = snapshot
            .parameters
            .evaluate_expression(expr)
            .map(|q| q.value * scale)
            .unwrap_or(0.0);
        let param_id = snapshot.parameters.find(expr.trim()).unwrap_or(0);
        out.push(RichFeatureScalar {
            index: out.len() as i64,
            label: key.clone(),
            unit: unit.clone(),
            value,
            integer: false,
            expression: expr.clone(),
            parameter_id: param_id,
        });
    }

    let push_if_missing = |out: &mut Vec<RichFeatureScalar>, label: &str, val: f64, u: &str| {
        if !refs.parameter_expressions.contains_key(label) {
            out.push(RichFeatureScalar {
                index: out.len() as i64,
                label: label.into(),
                unit: u.into(),
                value: val,
                integer: false,
                expression: String::new(),
                parameter_id: 0,
            });
        }
    };

    match def.operation() {
        SurfacingOperation::SurfaceOffset { distance, .. } => {
            push_if_missing(&mut out, "distance", *distance, "cm");
        }
        SurfacingOperation::ExtendSurface {
            distance, percent, ..
        } => {
            if let Some(d) = distance {
                push_if_missing(&mut out, "distance", *d, "cm");
            }
            if let Some(p) = percent {
                push_if_missing(&mut out, "percent", *p, "");
            }
        }
        SurfacingOperation::SurfaceFillet { spec } => {
            push_if_missing(&mut out, "radius", spec.radius, "cm");
        }
        SurfacingOperation::Flange { spec } => {
            push_if_missing(&mut out, "length", spec.length, "cm");
        }
        SurfacingOperation::Rail { crown, .. } | SurfacingOperation::Square { crown, .. } => {
            push_if_missing(&mut out, "crown", *crown, "cm");
        }
        SurfacingOperation::PrimitivePlane { width, height, .. } => {
            push_if_missing(&mut out, "width", *width, "cm");
            push_if_missing(&mut out, "height", *height, "cm");
        }
        SurfacingOperation::PrimitiveCylinder { radius, height, .. } => {
            push_if_missing(&mut out, "radius", *radius, "cm");
            push_if_missing(&mut out, "height", *height, "cm");
        }
        SurfacingOperation::PrimitiveSphere { radius, .. } => {
            push_if_missing(&mut out, "radius", *radius, "cm");
        }
        SurfacingOperation::FairSurface {
            smoothing_factor, ..
        } => {
            push_if_missing(&mut out, "smoothingFactor", *smoothing_factor, "");
        }
        SurfacingOperation::DeformSurface { magnitude, .. } => {
            push_if_missing(&mut out, "magnitude", *magnitude, "cm");
        }
        SurfacingOperation::CvSculpt { offsets, .. } => {
            for (i, off) in offsets.iter().enumerate() {
                out.push(RichFeatureScalar {
                    index: out.len() as i64,
                    label: format!("offset[{i}].dn"),
                    unit: "cm".into(),
                    value: off.delta_uvn[2],
                    integer: false,
                    expression: String::new(),
                    parameter_id: 0,
                });
            }
        }
        _ => {}
    }
    out
}

/// Apply an optional JSON merge-patch `args` object onto an existing `Surfacing` feature (G4).
pub(super) fn apply_surfacing_args_patch(
    snapshot: &mut DocumentSnapshot,
    feature_id: u64,
    patch: &serde_json::Value,
) -> Result<(), Error> {
    let fid = FeatureId(feature_id);
    let feature = snapshot
        .work_geometry
        .get(fid)
        .map_err(|e| Error(e.to_string()))?;
    let PartFeatureDefinition::Surfacing(def) = feature.definition() else {
        return Err(Error(format!(
            "features.edit id {feature_id} args: args merge-patch is supported on surfacing features"
        )));
    };
    let mut recipe = def.recipe();
    let Some(patch_obj) = patch.as_object() else {
        return Err(Error(format!(
            "features.edit id {feature_id} args: expected a JSON object"
        )));
    };
    if let Some(exprs) = patch_obj.get("parameterExpressions")
        && let Some(map) = exprs.as_object()
    {
        for (k, v) in map {
            if let Some(s) = v.as_str() {
                recipe
                    .input_refs
                    .parameter_expressions
                    .insert(k.clone(), s.to_string());
            }
        }
    }
    let mut op_val = serde_json::to_value(&recipe.operation)
        .map_err(|e| Error(format!("features.edit id {feature_id}: {e}")))?;
    if let Some(params) = op_val.get_mut("params").and_then(|v| v.as_object_mut()) {
        for (k, v) in patch_obj {
            if k == "parameterExpressions" {
                continue;
            }
            params.insert(k.clone(), v.clone());
        }
    }
    recipe.operation = serde_json::from_value(op_val).map_err(|e| {
        Error(format!(
            "features.edit id {feature_id} args merge-patch invalid: {e}"
        ))
    })?;
    if !recipe.input_refs.parameter_expressions.is_empty() {
        apply_parameter_expressions(
            &mut recipe.operation,
            &recipe.input_refs.parameter_expressions,
            &snapshot.parameters,
        )
        .map_err(Error)?;
    }
    recipe.input_refs.bind_ids(snapshot);
    let updated =
        SurfacingFeatureDefinition::new_with_refs(recipe.operation, recipe.input_refs)
            .map_err(Error)?;
    snapshot
        .edit_surfacing_feature(fid, updated)
        .map_err(|e| Error(e.to_string()))
}
