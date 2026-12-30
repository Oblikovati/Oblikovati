// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of Freeform Thicken.
use super::{
    super::source_args::{SourceArgs, finalize_from_sources},
    KIND_FREEFORM_THICKEN, TYPE_NAMES, TYPES,
};
use crate::{
    feature::surfacing_feature::{CageThicken, CurveEditRecipe, SurfacingEvalOptions},
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, NO_ARGS},
        spec::prelude::*,
        wire_surfacing_refs::{live_sources, single_body_refs, surface_reference},
    },
};
use oblikovati_api::wire::featureargs::SurfacingEntityRef;
use serde_json::Value;

pub(crate) const FREEFORM_THICKEN_ARGS: ArgTable = ArgTable {
    text: &["body", "thickness"],
    boolean: &["flip"],
    list: &["axis"],
    choice: &[("type", &[TYPE_NAMES[0].1, TYPE_NAMES[1].1, TYPE_NAMES[2].1])],
    ..NO_ARGS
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
    let sources = live_sources(doc, eval)?;
    let made = thicken.operation(&sources, &body, doc.first_rolled_back());
    let made = made.map_err(|cause| wire_err(source.label("body"), cause))?;
    let recipe = Some(CurveEditRecipe::CageThicken { thicken });
    let opts = (recipe, SurfacingEvalOptions::default());
    let refs = single_body_refs(Some(body));
    finalize_from_sources((doc, eval), KIND_FREEFORM_THICKEN, made, refs, opts)
}

/// The body with this reference key, or the body of a feature for `#<id>`.
fn selected_body(text: &str) -> SurfacingEntityRef {
    let id = text.strip_prefix('#').and_then(|id| id.parse().ok());
    SurfacingEntityRef {
        feature_id: id.unwrap_or_default(),
        reference_key: if id.is_some() {
            String::new()
        } else {
            text.to_owned()
        },
        ..Default::default()
    }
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
