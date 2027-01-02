// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of Freeform Thicken.
use super::{
    super::source_args::{SourceArgs, finalize_from_sources, selected_body},
    KIND_FREEFORM_THICKEN, TYPE_NAMES, TYPES,
};
use crate::{
    feature::surfacing_feature::{CageThicken, CurveEditRecipe, SurfacingEvalOptions},
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, contract::fields_of},
        spec::prelude::*,
        wire_surfacing_refs::{live_sources, single_body_refs, surface_reference},
    },
};
use oblikovati_api::wire::featureargs;
use serde_json::Value;

pub(crate) const FREEFORM_THICKEN_ARGS: ArgTable = ArgTable {
    choice: &[("type", &[TYPE_NAMES[0].1, TYPE_NAMES[1].1, TYPE_NAMES[2].1])],
    ..ArgTable::of(fields_of::<featureargs::FreeformThicken>)
};

/// Give a subdivision sheet a thickness. The result replaces the sheet and follows it.
pub(crate) fn add_thick_cage(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let source = SourceArgs {
        args,
        kind: KIND_FREEFORM_THICKEN,
    };
    let thicken = read_thicken(doc, source)?;
    let selector = selected_body(source.required("body")?);
    let body = surface_reference(doc, eval, &selector, &source.label("body"))?;
    let sources = live_sources(doc, eval, [&body])?;
    let made = thicken.operation(&sources, &body, doc.first_rolled_back());
    let made = made.map_err(|cause| wire_err(source.label("body"), cause))?;
    let recipe = Some(CurveEditRecipe::CageThicken { thicken });
    let opts = (recipe, SurfacingEvalOptions::default());
    let refs = single_body_refs(Some(body));
    finalize_from_sources((doc, eval), KIND_FREEFORM_THICKEN, made, refs, opts)
}

fn read_thicken(doc: &PartDocument, source: SourceArgs<'_>) -> Result<CageThicken, DomainError> {
    let name = match source.text("type") {
        None => TYPE_NAMES[0].1,
        Some(_) => source.choice("type", &TYPE_NAMES)?,
    };
    let place = TYPE_NAMES.iter().position(|(_, known)| *known == name);
    Ok(CageThicken {
        thickness_cm: source.length(doc, "thickness")?,
        border: TYPES[place.unwrap_or_default()],
        axis: source.vector("axis")?,
        flip: source.switch("flip", false)?,
    })
}
