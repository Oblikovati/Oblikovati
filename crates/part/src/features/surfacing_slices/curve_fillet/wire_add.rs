// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of Curve Fillet.
use super::{
    super::{
        curve_input::followed_curves,
        source_args::{SourceArgs, finalize_from_sources},
    },
    KIND_CURVE_FILLET, NORMALS, PLANES, SECTIONS, TRIMS,
};
use crate::{
    feature::surfacing_feature::{
        CurveEditRecipe, SurfacingCurveKind, SurfacingEvalOptions, SurfacingFeatureDefinition,
        SurfacingGeometryRef, SurfacingOperation,
    },
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, contract::fields_of},
        spec::prelude::*,
    },
};
use oblikovati_api::wire::featureargs;
use serde_json::Value;

pub(crate) const CURVE_FILLET_ARGS: ArgTable = ArgTable {
    choice: &[
        ("section", &[SECTIONS[0].1, SECTIONS[1].1]),
        (
            "filletPlane",
            &[PLANES[0].1, PLANES[1].1, PLANES[2].1, PLANES[3].1],
        ),
        ("trim", &[TRIMS[0].1, TRIMS[1].1]),
    ],
    limited: &[
        ("constructionType", &["radius"]),
        ("chordMode", &[]),
        ("chordalWidth", &[]),
        ("specify", &["centerRadius"]),
        ("tangentOffset", &[]),
        ("explicitControl", &["false"]),
        ("degree", &["0"]),
        ("spans", &["0"]),
    ],
    ..ArgTable::of(fields_of::<featureargs::CurveFillet>)
};

/// Make a round between two curves of the part.
pub(crate) fn add_curve_fillet(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let source = SourceArgs {
        args,
        kind: KIND_CURVE_FILLET,
    };
    let recipe = recipe(doc, source)?;
    let (curve, refs) = followed_curves(doc, eval, source, ("curve", &["second"]))?;
    let kind = SurfacingCurveKind::CurveFillet;
    let op = SurfacingOperation::Curve3D { kind, curve };
    let opts = (Some(recipe), SurfacingEvalOptions::default());
    let made = finalize_from_sources((doc, eval), KIND_CURVE_FILLET, op, refs, opts)?;
    refuse_kept_curves(doc, source, &made.1)?;
    Ok(made)
}

fn recipe(doc: &PartDocument, source: SourceArgs<'_>) -> Result<CurveEditRecipe, DomainError> {
    let plane = source.choice_or_first("filletPlane", &PLANES)?;
    let normal = PLANES.iter().position(|(_, name)| *name == plane);
    Ok(CurveEditRecipe::Fillet {
        radius: source.length(doc, "radius")?,
        trim: source.choice_or_first("trim", &TRIMS)? == "both",
        form_factor: form_factor(source)?,
        plane_normal: normal.and_then(|at| NORMALS[at]),
    })
}

/// The form factor of a tangent section. A circular section has none, and refuses one.
fn form_factor(source: SourceArgs<'_>) -> Result<Option<f64>, DomainError> {
    let given = source.args.get("formFactor").and_then(Value::as_f64);
    match (source.choice_or_first("section", &SECTIONS)?, given) {
        ("tangent", given) => Ok(Some(given.unwrap_or(1.0))),
        (_, None) => Ok(None),
        (section, Some(factor)) => Err(wire_err(
            format!("{} {factor}", source.label("formFactor")),
            format!("no form factor for the section {section:?}"),
        )),
    }
}

/// A sketch and a solid always keep their curves, thus the round cannot trim them.
fn refuse_kept_curves(
    doc: &PartDocument,
    source: SourceArgs<'_>,
    made: &PartFeatureDefinition,
) -> Result<(), DomainError> {
    let PartFeatureDefinition::Surfacing(round) = made else {
        return Ok(());
    };
    let kept = round
        .replacements()
        .find(|(_, curve)| !can_trim(doc, round, curve));
    let Some((_, curve)) = kept else {
        return Ok(());
    };
    let subject = format!("{} \"both\" for {curve:?}", source.label("trim"));
    let expected = "curves that a surface tool made; a sketch or a solid keeps its curves";
    Err(wire_err(subject, expected))
}

fn can_trim(
    doc: &PartDocument,
    round: &SurfacingFeatureDefinition,
    curve: &SurfacingGeometryRef,
) -> bool {
    let feature = curve.bound_feature_id();
    let feature = feature.and_then(|id| doc.features().get(id).ok());
    feature.is_some_and(|feature| round.can_replace(feature.definition()))
}
