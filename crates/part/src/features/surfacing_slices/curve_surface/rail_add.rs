// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of the rail surface (#4405).
use super::{super::curve_input::CurveInputs, KIND_RAIL, rail_options, wire_add::crown};
use crate::{
    feature::surfacing_feature::{
        SquareBoundaryConstraint, SquareBoundaryOptions, SurfacingEvalOptions, SurfacingOperation,
        rail_side,
    },
    features::{
        add_registry::AddedFeature,
        spec::prelude::*,
        wire_surfacing_refs::{finalize_with_eval_options, parse_continuity_str},
        wire_surfacing_side::resolve_side,
    },
    surfacing::{
        ContinuityOrder, primary_surfaces::NurbsSurfacePatch, symmetry::SurfaceBoundaryEdge,
    },
};
use serde_json::Value;

/// Move one or more generation curves along one rail, or between two rails.
pub(crate) fn add_rail(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let mut curves = CurveInputs::new(doc, eval, args, KIND_RAIL);
    let operation = operation(&mut curves)?;
    let refused = |cause| wire_err(KIND_RAIL, format!("curves that make a surface: {cause}"));
    let patch = operation.build_patch().map_err(refused)?;
    let constraints = constraints(&mut curves, &patch, &operation)?;
    let (references, options) = (curves.references()?, eval_options(constraints));
    finalize_with_eval_options(curves.doc, KIND_RAIL, operation, references, options)
}

fn eval_options(constraints: Vec<SquareBoundaryConstraint>) -> SurfacingEvalOptions {
    let boundary_options = (!constraints.is_empty()).then(|| SquareBoundaryOptions {
        constraints,
        ..Default::default()
    });
    SurfacingEvalOptions {
        boundary_options,
        ..Default::default()
    }
}

/// The recompute reads the references in the sequence of these curves.
fn operation(curves: &mut CurveInputs<'_>) -> Result<SurfacingOperation, DomainError> {
    let (profile, rail_1) = (curves.curve("profile")?, curves.curve("rail1")?);
    let rail_2 = curves.optional_curve("rail2")?;
    Ok(SurfacingOperation::Rail {
        profile,
        more_profiles: curves.listed_curves("moreProfiles")?,
        rail_1,
        rail_2,
        crown: crown(curves)?,
        continuity: None,
        parallel: false,
        shape: rail_options::read_shape(curves.source(), curves.doc)?,
    })
}

/// The continuity on each rail that is more than a common place.
fn constraints(
    curves: &mut CurveInputs<'_>,
    patch: &NurbsSurfacePatch,
    operation: &SurfacingOperation,
) -> Result<Vec<SquareBoundaryConstraint>, DomainError> {
    let SurfacingOperation::Rail { rail_1, rail_2, .. } = operation else {
        return Ok(Vec::new());
    };
    let rails = [("rail1", Some(rail_1)), ("rail2", rail_2.as_ref())];
    let mut made = Vec::new();
    for (key, rail) in rails {
        let (label, order) = order_on(curves, key)?;
        if order != ContinuityOrder::G0Position {
            let rail = rail.ok_or_else(|| wire_err(label, "a second rail"))?;
            let side = rail_side(patch, rail);
            made.push(side_constraint(curves, (key, order), side)?);
        }
    }
    Ok(made)
}

/// The continuity that the request gives for the rail `key`, with the name of its argument.
fn order_on(curves: &CurveInputs<'_>, key: &str) -> Result<(String, ContinuityOrder), DomainError> {
    let (source, argument) = (curves.source(), format!("{key}Continuity"));
    let label = source.label(&argument);
    let order = match source.text(&argument) {
        None => ContinuityOrder::G0Position,
        Some(text) => parse_continuity_str(text, &label)?,
    };
    Ok((label, order))
}

/// The edge of a surface that the argument `key` names.
fn edge_key<'a>(curves: &CurveInputs<'a>, key: &str, label: &str) -> Result<&'a str, DomainError> {
    let given = curves.args.get(key).and_then(|it| it.get("referenceKey"));
    given.and_then(Value::as_str).ok_or_else(|| {
        let subject = format!("{label} with a continuity");
        wire_err(subject, "an edge of a surface; a free curve has only G0")
    })
}

/// Only the edge of a surface has tangents that the new surface can continue.
pub(super) fn side_constraint(
    curves: &mut CurveInputs<'_>,
    (key, continuity): (&str, ContinuityOrder),
    slave_edge: SurfaceBoundaryEdge,
) -> Result<SquareBoundaryConstraint, DomainError> {
    let label = format!("{}.{key}", curves.kind);
    let edge = edge_key(curves, key, &label)?;
    let (surface, side, _) = resolve_side(curves.doc, curves.eval, edge, &label)?;
    Ok(SquareBoundaryConstraint {
        slave_edge,
        master_surface: surface.patch,
        master_edge: side,
        continuity,
        tangent_scale: 1.0,
        param_range: None,
        master_param_range: None,
        master_ref: surface.geom_ref,
    })
}

#[cfg(test)]
#[path = "rail_tests.rs"]
mod tests;
