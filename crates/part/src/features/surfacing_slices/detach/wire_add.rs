// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of Detach.
use super::{
    super::{
        curve_input::followed_curves,
        keep_source::KEEP_ORIGINALS,
        source_args::SourceArgs,
        surface_source::{refuse_kept_source, selected_surface},
    },
    AT_POINT, DIRECTIONS, KIND_DETACH,
};
use crate::{
    feature::surfacing_feature::{
        DetachRecipe, SurfacingEvalOptions, SurfacingFeatureDefinition, SurfacingInputRefs,
        SurfacingOperation, surface_and_trim,
    },
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, NO_ARGS},
        spec::prelude::*,
        wire_surfacing_refs::{finalize_surfacing_def, live_sources, single_body_refs},
    },
    surfacing::{NurbsCurve3D, align_rebuild::closest_param_on_curve_norm},
    tolerances::PLANARITY_SEW_TOL,
    vec3::dist,
};
use serde_json::Value;

const NAME: &str = "Detach";
/// The place in the parameter range when the request gives none.
const MIDDLE: f64 = 0.5;

pub(crate) const DETACH_ARGS: ArgTable = ArgTable {
    number: &["at"],
    text: &["surface"],
    boolean: &[KEEP_ORIGINALS],
    object: &["curve"],
    list: &[AT_POINT],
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
    refuse_kept_source((doc, eval), source, &made)?;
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
    let mut detach = recipe(source)?;
    let keeps = source.switch(KEEP_ORIGINALS, false)?;
    let curve = source.args.get("curve");
    let (first, refs) = match curve.is_some_and(|curve| !curve.is_null()) {
        true => curve_piece(doc, eval, source, &mut detach)?,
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

/// The place in the parameter range of the curve, from 0 to 1.
fn parameter_of(curve: &NurbsCurve3D, place: [f64; 3]) -> Result<f64, String> {
    let at = closest_param_on_curve_norm(curve, place);
    let (start, end) = curve.domain();
    let gap = dist(curve.eval(start + at * (end - start)), place);
    match gap <= PLANARITY_SEW_TOL {
        true => Ok(at),
        false => Err(format!(
            "{place:?} is {gap} cm away: expected a place on the curve"
        )),
    }
}

fn curve_piece(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    source: SourceArgs<'_>,
    detach: &mut DetachRecipe,
) -> Result<FirstPiece, DomainError> {
    source.only(&["curve", "at", AT_POINT, KEEP_ORIGINALS])?;
    let (curve, refs) = followed_curves(doc, eval, source, ("curve", &[]))?;
    if let Some(place) = source.vector(AT_POINT)? {
        let at = parameter_of(&curve, place);
        detach.at = at.map_err(|cause| wire_err(source.label(AT_POINT), cause))?;
    }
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
    let surface = selected_surface(doc, eval, source, "surface")?;
    let sources = live_sources(doc, eval, [&surface])?;
    let found = surface_and_trim(&sources, &surface, doc.first_rolled_back());
    let (patch, trimmed) = found.map_err(|cause| wire_err(label, cause))?;
    let pieces = detach.patches((&patch, trimmed.as_deref()));
    let mut pieces = pieces.map_err(|cause| wire_err(source.label("at"), cause))?;
    Ok((pieces.remove(0), single_body_refs(Some(surface))))
}
