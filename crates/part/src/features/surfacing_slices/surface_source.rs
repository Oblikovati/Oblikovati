// SPDX-License-Identifier: GPL-2.0-only
//! The source surfaces of the tools that divide or join (#4405).
use super::{keep_source::KEEP_ORIGINALS, source_args::SourceArgs};
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{SurfacingFeatureDefinition, SurfacingGeometryRef, SurfacingOperation},
    },
    features::{
        wire_ext::body_key_and_topo, wire_helpers::wire_err, wire_surfacing_refs::surface_reference,
    },
};
use oblikovati_api::wire::featureargs::SurfacingEntityRef;
use oblikovati_foundation::DomainError;

/// The surface in argument `key`. The surface tools cannot divide or join a subdivision body.
pub(super) fn selected_surface(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    source: SourceArgs<'_>,
    key: &str,
) -> Result<SurfacingGeometryRef, DomainError> {
    let label = source.label(key);
    let selector = SurfacingEntityRef {
        reference_key: source.required(key)?.to_owned(),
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

/// The result cannot take the place of a side of a solid, which would then be open. A sketch and a
/// solid always keep their curves. The other surfaces of a surface body stay in it.
pub(super) fn refuse_kept_source(
    (doc, eval): (&mut PartDocument, &mut PartEvaluationService),
    source: SourceArgs<'_>,
    made: &SurfacingFeatureDefinition,
) -> Result<(), DomainError> {
    for (_, replaced) in made.replacements() {
        let made_by = replaced.bound_feature_id();
        let made_by = made_by.and_then(|id| doc.features().get(id).ok());
        let is_replaceable = made_by.is_some_and(|by| made.can_replace(by.definition()));
        if !is_replaceable || is_solid(doc, eval, replaced)? {
            let subject = format!("{} false", source.label(KEEP_ORIGINALS));
            let expected =
                "a curve of a surface tool or a surface; a sketch and a solid stay in the part";
            return Err(wire_err(subject, expected));
        }
    }
    Ok(())
}

/// Whether the body that `reference` names is a solid.
fn is_solid(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    reference: &SurfacingGeometryRef,
) -> Result<bool, DomainError> {
    let evaluated = eval.evaluate(doc)?;
    let place: (&crate::history::DocumentEditHistory, _) =
        (evaluated.scope(), evaluated.document_guid());
    let feature = reference.bound_feature_id();
    let mut slots = evaluated.evaluation().ordered_body_slots();
    let body = slots.find(|((made_by, _), body)| {
        Some(*made_by) == feature && reference.names_body(body, place)
    });
    let Some((_, body)) = body else {
        return Ok(false);
    };
    let (_, shape) = body_key_and_topo(body, &evaluated, "body of the source")?;
    Ok(shape.solid)
}
