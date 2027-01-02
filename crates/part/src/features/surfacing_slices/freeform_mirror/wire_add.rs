// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of Freeform Mirror.
use super::{
    super::source_args::{SourceArgs, finalize_from_sources, selected_body},
    KIND_FREEFORM_MIRROR, PLANE, TOLERANCE, WELD,
};
use crate::{
    feature::surfacing_feature::{
        CageMirror, MirrorSource, SurfacingEvalOptions, SurfacingGeometryRef,
    },
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, contract::fields_of},
        spec::prelude::*,
        wire_surfacing_refs::{live_sources, single_body_refs, surface_reference},
    },
};
use oblikovati_api::wire::featureargs;
use serde_json::Value;

/// The weld distance when the request gives none.
const DEFAULT_WELD_CM: f64 = 0.001;

pub(crate) const FREEFORM_MIRROR_ARGS: ArgTable =
    ArgTable::of(fields_of::<featureargs::FreeformMirror>);

/// Mirror a subdivision body. A weld that finds a common border replaces the body with the joined
/// body; in all other cases the image is a new body.
pub(crate) fn add_mirrored_cage(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let kind = KIND_FREEFORM_MIRROR;
    let source = SourceArgs { args, kind };
    let weld_cm = weld(doc, source)?;
    let refs = references(doc, eval, source)?;
    let sources = live_sources(doc, eval, [&refs.0, &refs.1])?;
    let from = MirrorSource::new(&refs.0, &refs.1, doc.first_rolled_back());
    let refuse = |cause: String| wire_err(kind, cause);
    let mirror = CageMirror::new(weld_cm, &sources, from).map_err(refuse)?;
    let made = mirror.operation(&sources, from).map_err(refuse)?;
    let opts = (Some(mirror.into()), SurfacingEvalOptions::default());
    let mut inputs = single_body_refs(Some(refs.0));
    inputs.face_refs.push(refs.1);
    let made = finalize_from_sources((doc, eval), kind, made, inputs, opts)?;
    Ok(keep_source(made, !mirror.is_joined))
}

/// One body and one mirror plane.
fn references(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    source: SourceArgs<'_>,
) -> Result<(SurfacingGeometryRef, SurfacingGeometryRef), DomainError> {
    let missing = || wire_err(source.label(PLANE), "a plane: it is missing");
    let plane = source.plane(doc, PLANE)?.ok_or_else(missing)?;
    let selector = selected_body(source.required("body")?);
    let body = surface_reference(doc, eval, &selector, &source.label("body"))?;
    Ok((body, plane))
}

fn weld(doc: &PartDocument, source: SourceArgs<'_>) -> Result<Option<f64>, DomainError> {
    let has_tolerance = source.text(TOLERANCE).is_some();
    match source.switch(WELD, true)? {
        true if has_tolerance => match source.length(doc, TOLERANCE)? {
            length if length >= 0.0 => Ok(Some(length)),
            length => Err(wire_err(
                format!("{} {length} cm", source.label(TOLERANCE)),
                "0 or more",
            )),
        },
        true => Ok(Some(DEFAULT_WELD_CM)),
        false if has_tolerance => Err(wire_err(source.label(TOLERANCE), "no value without a weld")),
        false => Ok(None),
    }
}

fn keep_source(
    (name, made): (String, PartFeatureDefinition),
    keeps: bool,
) -> (String, PartFeatureDefinition) {
    let PartFeatureDefinition::Surfacing(definition) = made else {
        return (name, made);
    };
    let definition = definition.with_kept_source(keeps);
    (name, PartFeatureDefinition::Surfacing(Box::new(definition)))
}
