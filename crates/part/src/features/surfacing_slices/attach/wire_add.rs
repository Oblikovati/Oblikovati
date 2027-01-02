// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of Attach.
use super::{
    super::{
        curve_input::{CurveInputs, no_reference},
        keep_source::KEEP_ORIGINALS,
        source_args::SourceArgs,
        surface_source::{refuse_kept_source, selected_surface},
    },
    KIND_ATTACH, TYPES,
};
use crate::{
    feature::surfacing_feature::{
        SurfacingEvalOptions, SurfacingFeatureDefinition, SurfacingGeometryRef, SurfacingInputRefs,
        SurfacingOperation, surface_and_trim,
    },
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, NO_ARGS},
        spec::prelude::*,
        wire_surfacing_refs::{finalize_surfacing_def, live_sources},
    },
    surfacing::align_rebuild::AttachRecipe,
};
use serde_json::Value;

const NAME: &str = "Attach";
const BLEND_ONLY: [&str; 2] = ["blendBias", "insertSpans"];
/// The largest gap when the request gives none.
const DEFAULT_POSITION_CM: f64 = 0.01;

pub(crate) const ATTACH_ARGS: ArgTable = ArgTable {
    number: &[BLEND_ONLY[0]],
    text: &["position", "surface", "secondSurface"],
    boolean: &[BLEND_ONLY[1], KEEP_ORIGINALS],
    object: &["curve", "secondCurve"],
    choice: &[("type", &[TYPES[0].1, TYPES[1].1])],
    ..NO_ARGS
};

/// Join two curves or two surfaces of the part. The result replaces them, or the part keeps them.
pub(crate) fn add_attach(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let source = SourceArgs {
        args,
        kind: KIND_ATTACH,
    };
    let made = attached(doc, eval, source)?;
    refuse_kept_source((doc, eval), source, &made)?;
    Ok((
        NAME.into(),
        PartFeatureDefinition::Surfacing(Box::new(made)),
    ))
}

fn attached(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    source: SourceArgs<'_>,
) -> Result<SurfacingFeatureDefinition, DomainError> {
    let attach = recipe(doc, source)?;
    let keeps = source.switch(KEEP_ORIGINALS, false)?;
    let has = |key| source.args.get(key).is_some_and(|value| !value.is_null());
    let (joined, refs) = match (has("curve"), has("surface")) {
        (true, false) => joined_curves(doc, eval, source, attach)?,
        (false, true) => joined_surfaces(doc, eval, source, attach)?,
        _ => return Err(wire_err(KIND_ATTACH, "two curves or two surfaces")),
    };
    let opts = SurfacingEvalOptions::default();
    let (_, made) = finalize_surfacing_def(doc, KIND_ATTACH, joined, refs, None, opts)?;
    let PartFeatureDefinition::Surfacing(made) = made else {
        return Err(wire_err(KIND_ATTACH, "a surfacing feature"));
    };
    Ok(made.with_attach(attach).with_kept_source(keeps))
}

fn recipe(doc: &PartDocument, source: SourceArgs<'_>) -> Result<AttachRecipe, DomainError> {
    let is_blend = source.text("type").is_none() || source.choice("type", &TYPES)? == TYPES[0].1;
    let given = |key: &&str| source.args.get(*key).is_some_and(|value| !value.is_null());
    if let Some(key) = BLEND_ONLY.iter().find(|key| !is_blend && given(key)) {
        return Err(wire_err(source.label(key), "no value for the type connect"));
    }
    let position = match source.text("position") {
        None => DEFAULT_POSITION_CM,
        Some(_) => source.length(doc, "position")?,
    };
    let bias = source.args.get(BLEND_ONLY[0]).and_then(Value::as_f64);
    Ok(AttachRecipe {
        position,
        blend_bias: is_blend.then(|| bias.unwrap_or(0.0)),
        insert_spans: source.switch(BLEND_ONLY[1], false)?,
    })
}

type Joined = (SurfacingOperation, SurfacingInputRefs);

fn joined_curves(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    source: SourceArgs<'_>,
    attach: AttachRecipe,
) -> Result<Joined, DomainError> {
    refuse_other_sources(source, ["surface", "secondSurface"])?;
    let mut curves = CurveInputs::new(doc, eval, source.args, source.kind);
    let (first, second) = (curves.curve("curve")?, curves.curve("secondCurve")?);
    let refs = curves.references()?;
    match refs.sketch_curve_refs.as_slice() {
        [] => return Err(no_reference(source, "curve")),
        [a, b] if a == b => return Err(same_source(source, "secondCurve")),
        _ => {}
    }
    let joined = attach.joined_curves([&first, &second]);
    Ok((joined.map_err(|cause| wire_err(KIND_ATTACH, cause))?, refs))
}

fn joined_surfaces(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    source: SourceArgs<'_>,
    attach: AttachRecipe,
) -> Result<Joined, DomainError> {
    refuse_other_sources(source, ["curve", "secondCurve"])?;
    let first = selected_surface(doc, eval, source, "surface")?;
    let second = selected_surface(doc, eval, source, "secondSurface")?;
    if first == second {
        return Err(same_source(source, "secondSurface"));
    }
    let joined = joined_live_surfaces((doc, eval), [&first, &second], attach);
    let joined = joined.map_err(|cause| wire_err(KIND_ATTACH, cause))?;
    let refs = SurfacingInputRefs {
        body_refs: vec![first, second],
        ..Default::default()
    };
    Ok((joined, refs))
}

fn joined_live_surfaces(
    (doc, eval): (&mut PartDocument, &mut PartEvaluationService),
    [first, second]: [&SurfacingGeometryRef; 2],
    attach: AttachRecipe,
) -> Result<SurfacingOperation, String> {
    let sources = live_sources(doc, eval, [first, second]).map_err(|cause| cause.to_string())?;
    let read = |surface| surface_and_trim(&sources, surface, doc.first_rolled_back());
    attach.joined_patches(&[read(first)?, read(second)?])
}

fn refuse_other_sources(source: SourceArgs<'_>, keys: [&str; 2]) -> Result<(), DomainError> {
    let given = |key: &&str| source.args.get(*key).is_some_and(|value| !value.is_null());
    match keys.iter().find(|key| given(key)) {
        Some(key) => Err(wire_err(source.label(key), "two curves or two surfaces")),
        None => Ok(()),
    }
}

fn same_source(source: SourceArgs<'_>, key: &str) -> DomainError {
    wire_err(source.label(key), "another object than the first one")
}
