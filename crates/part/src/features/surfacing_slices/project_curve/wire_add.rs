// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of Project.
use super::{
    super::source_args::{SourceArgs, selected_body},
    CREATE, CURVE, KIND_PROJECT_CURVE, LIMIT, NEGATIVE, OUTPUTS, POSITIVE, SURFACE, VECTOR,
    VECTOR_OPTIONS, VECTORS, VIEW_DIRECTION,
};
use crate::{
    feature::surfacing_feature::{
        CurveEditRecipe, CurveProjection, ProjectionVector, SurfacingEvalOptions,
        SurfacingInputRefs,
    },
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, NO_ARGS},
        spec::prelude::*,
        surfacing_slices::curve_input::followed_curves,
        wire_helpers::axis_ref,
        wire_surfacing_refs::{finalize_surfacing_def, live_snapshot, surface_reference},
    },
    history::DocumentEditHistory,
};
use serde_json::Value;

pub(crate) const PROJECT_CURVE_ARGS: ArgTable = ArgTable {
    text: &[SURFACE, VECTOR, POSITIVE, NEGATIVE],
    boolean: &[LIMIT],
    list: &[VIEW_DIRECTION],
    object: &[CURVE],
    choice: &[
        (CREATE, &[OUTPUTS[0].1, OUTPUTS[1].1]),
        (
            VECTOR_OPTIONS,
            &[
                VECTORS[0].1,
                VECTORS[1].1,
                VECTORS[2].1,
                VECTORS[3].1,
                VECTORS[4].1,
                VECTORS[5].1,
            ],
        ),
    ],
    ..NO_ARGS
};

/// Project a curve of the part on a surface or on a subdivision body of the part.
pub(crate) fn add_projected_curves(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let source = SourceArgs {
        args,
        kind: KIND_PROJECT_CURVE,
    };
    let projection = read_projection(doc, source)?;
    let (_, mut refs) = followed_curves(doc, eval, source, (CURVE, &[]))?;
    let selector = selected_body(source.required(SURFACE)?);
    let target = surface_reference(doc, eval, &selector, &source.label(SURFACE))?;
    refs.body_refs.push(target);
    finalize_projection(doc, eval, refs, projection)
}

/// The replay path makes the curves, thus a new feature and a later recompute are the same.
fn finalize_projection(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    refs: SurfacingInputRefs,
    projection: CurveProjection,
) -> AddedFeature {
    let evaluated = eval.evaluate(doc)?;
    let sources = live_snapshot(doc, &evaluated, &refs.sketch_curve_refs);
    let scope: &DocumentEditHistory = evaluated.scope();
    let place = (scope, evaluated.document_guid());
    let reader = doc.first_rolled_back();
    let inputs = (&refs, &projection);
    let made = (evaluated.evaluation()).projected_curves(place, &sources, reader, inputs);
    let made = made.map_err(|cause| wire_err(KIND_PROJECT_CURVE, cause))?;
    let recipe = Some(CurveEditRecipe::ProjectOn { projection });
    let options = SurfacingEvalOptions::default();
    finalize_surfacing_def(doc, KIND_PROJECT_CURVE, made, refs, recipe, options)
}

fn read_projection(
    doc: &PartDocument,
    source: SourceArgs<'_>,
) -> Result<CurveProjection, DomainError> {
    let on_surface = match source.text(CREATE) {
        None => true,
        Some(_) => source.choice(CREATE, &OUTPUTS)? == OUTPUTS[0].1,
    };
    let vector = read_vector(source)?;
    let picked = source.text(VECTOR).map(axis_ref).transpose()?;
    if vector == ProjectionVector::Picked && picked.is_none() {
        return Err(wire_err(source.label(VECTOR), "an axis: it is missing"));
    }
    Ok(CurveProjection {
        on_surface,
        vector,
        picked,
        limits: read_limits(doc, source, vector)?,
    })
}

fn read_vector(source: SourceArgs<'_>) -> Result<ProjectionVector, DomainError> {
    Ok(match source.choice(VECTOR_OPTIONS, &VECTORS)? {
        "x" => ProjectionVector::X,
        "y" => ProjectionVector::Y,
        "z" => ProjectionVector::Z,
        "picked" => ProjectionVector::Picked,
        "normal" => ProjectionVector::Normal,
        _ => {
            let direction = source.vector(VIEW_DIRECTION)?;
            let label = source.label(VIEW_DIRECTION);
            let missing = || wire_err(label, "three numbers: it is missing");
            ProjectionVector::View(direction.ok_or_else(missing)?)
        }
    })
}

fn read_limits(
    doc: &PartDocument,
    source: SourceArgs<'_>,
    vector: ProjectionVector,
) -> Result<Option<[f64; 2]>, DomainError> {
    if !source.switch(LIMIT, false)? {
        return Ok(None);
    }
    if vector == ProjectionVector::Normal {
        return Err(wire_err(source.label(LIMIT), "off for a normal projection"));
    }
    let limits = [source.length(doc, POSITIVE)?, source.length(doc, NEGATIVE)?];
    if limits.iter().any(|limit| *limit < 0.0) || limits == [0.0; 2] {
        let subject = format!("{} {limits:?} cm", source.label(LIMIT));
        let expected = "two distances of zero or more, and one of them above zero";
        return Err(wire_err(subject, expected));
    }
    Ok(Some(limits))
}
