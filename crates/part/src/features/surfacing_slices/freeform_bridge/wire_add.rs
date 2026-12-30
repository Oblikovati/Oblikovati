// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of Freeform Bridge.
use super::{
    super::source_args::{SourceArgs, finalize_from_sources, selected_body},
    FACES, KIND_FREEFORM_BRIDGE, SIDES, TWISTS,
};
use crate::{
    feature::surfacing_feature::{CageBridge, CurveEditRecipe, SurfacingEvalOptions},
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, NO_ARGS},
        spec::prelude::*,
        wire_surfacing_refs::{live_sources, single_body_refs, surface_reference},
    },
};
use serde_json::Value;

/// The number of faces along the bridge when the request gives none.
const DEFAULT_ROWS: usize = 2;

pub(crate) const FREEFORM_BRIDGE_ARGS: ArgTable = ArgTable {
    text: &["body"],
    integer: &[FACES],
    number: &[TWISTS],
    list: &SIDES,
    ..NO_ARGS
};

/// Connect two sides of a subdivision body. The result replaces the body and follows it.
pub(crate) fn add_bridged_cage(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let source = SourceArgs {
        args,
        kind: KIND_FREEFORM_BRIDGE,
    };
    let bridge = read_bridge(source)?;
    let selector = selected_body(source.required("body")?);
    let body = surface_reference(doc, eval, &selector, &source.label("body"))?;
    let sources = live_sources(doc, eval)?;
    let made = bridge.operation(&sources, &body, doc.first_rolled_back());
    let made = made.map_err(|cause| wire_err(KIND_FREEFORM_BRIDGE, cause))?;
    let recipe = Some(CurveEditRecipe::CageBridge { bridge });
    let opts = (recipe, SurfacingEvalOptions::default());
    let refs = single_body_refs(Some(body));
    finalize_from_sources((doc, eval), KIND_FREEFORM_BRIDGE, made, refs, opts)
}

fn read_bridge(source: SourceArgs<'_>) -> Result<CageBridge, DomainError> {
    Ok(CageBridge {
        sides: [side(source, SIDES[0])?, side(source, SIDES[1])?],
        rows: source.count(FACES, DEFAULT_ROWS)?,
        twists: twists(source)?,
    })
}

fn twists(source: SourceArgs<'_>) -> Result<f64, DomainError> {
    let given = source.args.get(TWISTS).filter(|given| !given.is_null());
    let read = |given: &Value| {
        let number = given.as_f64();
        number.ok_or_else(|| wire_err(format!("{} {given}", source.label(TWISTS)), "a number"))
    };
    given.map_or(Ok(0.0), read)
}

/// The numbers of the cage faces of one side.
fn side(source: SourceArgs<'_>, key: &str) -> Result<Vec<usize>, DomainError> {
    let given = source.args.get(key).cloned().unwrap_or_default();
    let label = format!("{} {given}, expected face numbers", source.label(key));
    serde_json::from_value(given).map_err(|cause| wire_err(label, cause))
}
