// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of Detach.
use super::{
    super::{
        curve_input::followed_curves,
        keep_source::{KEEP_ORIGINALS, replaces_source},
        source_args::SourceArgs,
    },
    DIRECTIONS, KIND_DETACH,
};
use crate::{
    feature::surfacing_feature::{
        DetachRecipe, SurfacingEvalOptions, SurfacingFeatureDefinition, SurfacingGeometryRef,
        SurfacingInputRefs, SurfacingOperation, surface_and_trim,
    },
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, NO_ARGS},
        spec::prelude::*,
        wire_surfacing_refs::{
            finalize_surfacing_def, live_sources, single_body_refs, surface_reference,
        },
    },
};
use oblikovati_api::wire::featureargs::SurfacingEntityRef;
use serde_json::Value;

const NAME: &str = "Detach";
/// The place in the parameter range when the request gives none.
const MIDDLE: f64 = 0.5;

pub(crate) const DETACH_ARGS: ArgTable = ArgTable {
    number: &["at"],
    text: &["surface"],
    boolean: &[KEEP_ORIGINALS],
    object: &["curve"],
    choice: &[("direction", &[DIRECTIONS[0].1, DIRECTIONS[1].1])],
    ..NO_ARGS
};

/// Divide a curve or a surface of the part. The pieces replace it, or the part keeps it.
pub(crate) fn add_detach(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let source = SourceArgs {
        args,
        kind: KIND_DETACH,
    };
    let made = detached(doc, eval, source)?;
    require_replaceable((doc, eval), source, &made)?;
    Ok((
        NAME.into(),
        PartFeatureDefinition::Surfacing(Box::new(made)),
    ))
}

fn detached(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    source: SourceArgs<'_>,
) -> Result<SurfacingFeatureDefinition, DomainError> {
    let detach = recipe(source)?;
    let keeps = source.switch(KEEP_ORIGINALS, false)?;
    let curve = source.args.get("curve");
    let (first, refs) = match curve.is_some_and(|curve| !curve.is_null()) {
        true => curve_piece(doc, eval, source, detach)?,
        false => surface_piece(doc, eval, source, detach)?,
    };
    let opts = SurfacingEvalOptions::default();
    let (_, made) = finalize_surfacing_def(doc, KIND_DETACH, first, refs, None, opts)?;
    let PartFeatureDefinition::Surfacing(made) = made else {
        return Err(wire_err(KIND_DETACH, "a surfacing feature"));
    };
    Ok(made.with_detach(detach).with_kept_source(keeps))
}

fn recipe(source: SourceArgs<'_>) -> Result<DetachRecipe, DomainError> {
    let at = source.args.get("at").and_then(Value::as_f64);
    let direction = match source.text("direction") {
        None => DIRECTIONS[0].1,
        Some(_) => source.choice("direction", &DIRECTIONS)?,
    };
    Ok(DetachRecipe {
        at: at.unwrap_or(MIDDLE),
        in_v: direction == "v",
    })
}

type FirstPiece = (SurfacingOperation, SurfacingInputRefs);

fn curve_piece(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    source: SourceArgs<'_>,
    detach: DetachRecipe,
) -> Result<FirstPiece, DomainError> {
    source.only(&["curve", "at", KEEP_ORIGINALS])?;
    let (curve, refs) = followed_curves(doc, eval, source, ("curve", &[]))?;
    let pieces = detach.curves(&curve);
    let mut pieces = pieces.map_err(|cause| wire_err(source.label("at"), cause))?;
    Ok((pieces.remove(0), refs))
}

fn surface_piece(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    source: SourceArgs<'_>,
    detach: DetachRecipe,
) -> Result<FirstPiece, DomainError> {
    let label = source.label("surface");
    let surface = selected_surface(doc, eval, source)?;
    let sources = live_sources(doc, eval)?;
    let found = surface_and_trim(&sources, &surface, doc.first_rolled_back());
    let (patch, trimmed) = found.map_err(|cause| wire_err(label, cause))?;
    let pieces = detach.patches((&patch, trimmed.as_deref()));
    let mut pieces = pieces.map_err(|cause| wire_err(source.label("at"), cause))?;
    Ok((pieces.remove(0), single_body_refs(Some(surface))))
}

fn selected_surface(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    source: SourceArgs<'_>,
) -> Result<SurfacingGeometryRef, DomainError> {
    let label = source.label("surface");
    let selector = SurfacingEntityRef {
        reference_key: source.required("surface")?.to_owned(),
        ..Default::default()
    };
    let surface = surface_reference(doc, eval, &selector, &label)?;
    refuse_subdivision(doc, &surface, &label)?;
    Ok(surface)
}

/// A subdivision body shows many small patches as one face. The pieces of one of them would replace
/// the complete body.
fn refuse_subdivision(
    doc: &PartDocument,
    surface: &SurfacingGeometryRef,
    label: &str,
) -> Result<(), DomainError> {
    let made_by = surface.bound_feature_id();
    let made_by = made_by.and_then(|id| doc.features().get(id).ok());
    let is_subdivision = made_by.is_some_and(|feature| match feature.definition() {
        PartFeatureDefinition::Freeform(_) => true,
        PartFeatureDefinition::Surfacing(made) => {
            matches!(made.operation(), SurfacingOperation::SubdSurface { .. })
        }
        _ => false,
    });
    match is_subdivision {
        true => Err(wire_err(label, "a NURBS surface, not a subdivision body")),
        false => Ok(()),
    }
}

/// The pieces of one face cannot take the place of a body with more faces. A sketch and a solid
/// always keep their curves.
fn require_replaceable(
    (doc, eval): (&mut PartDocument, &mut PartEvaluationService),
    source: SourceArgs<'_>,
    made: &SurfacingFeatureDefinition,
) -> Result<(), DomainError> {
    let Some(replaced) = made.replaced_source() else {
        return Ok(());
    };
    if replaces_source(made, doc) && face_count(doc, eval, replaced)? <= 1 {
        return Ok(());
    }
    let subject = format!("{} false", source.label(KEEP_ORIGINALS));
    let expected = "a curve of a surface tool or a surface with one face; the part keeps others";
    Err(wire_err(subject, expected))
}

/// The number of faces of the body that `reference` names.
fn face_count(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    reference: &SurfacingGeometryRef,
) -> Result<usize, DomainError> {
    let evaluated = eval.evaluate(doc)?;
    let place: (&crate::history::DocumentEditHistory, _) =
        (evaluated.scope(), evaluated.document_guid());
    let feature = reference.bound_feature_id();
    let mut slots = evaluated.evaluation().ordered_body_slots();
    let body = slots.find(|((made_by, _), body)| {
        Some(*made_by) == feature && reference.names_body(body, place)
    });
    let keys = body.map(|(_, body)| body.face_reference_keys(place.0, place.1));
    let keys = keys.transpose();
    Ok(keys
        .map_err(|cause| wire_err(KIND_DETACH, cause))?
        .map_or(0, |keys| keys.len()))
}
