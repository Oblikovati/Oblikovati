// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of Edit Curve.
use super::{
    super::{
        curve_input::followed_curves,
        source_args::{SourceArgs, finalize_from_sources},
    },
    CurveTool, KIND_EDIT_CURVE, TOOLS,
};
use crate::{
    feature::surfacing_feature::{
        CurveEditRecipe, SurfacingCurveKind, SurfacingEvalOptions, SurfacingInputRefs,
        SurfacingOperation,
    },
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, NO_ARGS},
        spec::prelude::*,
        wire_surfacing_refs::resolve_canonical_surface,
    },
};
use serde_json::Value;

pub(crate) const EDIT_CURVE_ARGS: ArgTable = ArgTable {
    integer: &["degree", "spans", "iterations"],
    number: &["smoothing"],
    text: &["surface", "plane", "distance", "radius"],
    boolean: &["lockEnds"],
    object: &["curve", "second"],
    choice: &[(
        "operation",
        &[
            TOOLS[0].name,
            TOOLS[1].name,
            TOOLS[2].name,
            TOOLS[3].name,
            TOOLS[4].name,
            TOOLS[5].name,
        ],
    )],
    ..NO_ARGS
};

fn resolve_curve_refs(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    source: SourceArgs<'_>,
    tool: &CurveTool,
) -> Result<(crate::surfacing::NurbsCurve3D, SurfacingInputRefs), DomainError> {
    let mut refs = place_references(doc, eval, source, tool)?;
    let others: &[&str] = match tool.args.contains(&"second") {
        true => &["second"],
        false => &[],
    };
    let (curve, followed) = followed_curves(doc, eval, source, ("curve", others))?;
    refs.sketch_curve_refs = followed.sketch_curve_refs;
    Ok((curve, refs))
}

/// Make a curve from a selected curve; `operation` names how.
pub(crate) fn add_edited_curve(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let source = SourceArgs {
        args,
        kind: KIND_EDIT_CURVE,
    };
    let tool = named_tool(source)?;
    source.only(tool.args)?;
    let (curve, refs) = resolve_curve_refs(doc, eval, source, tool)?;
    let (kind, recipe) = recipe(doc, source, tool)?;
    let op = SurfacingOperation::Curve3D { kind, curve };
    let opts = (recipe, SurfacingEvalOptions::default());
    finalize_from_sources((doc, eval), KIND_EDIT_CURVE, op, refs, opts)
}

/// The surface and the plane that the tool uses.
fn place_references(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    source: SourceArgs<'_>,
    tool: &CurveTool,
) -> Result<SurfacingInputRefs, DomainError> {
    let mut refs = SurfacingInputRefs::default();
    if tool.args.contains(&"surface") {
        let key = source.required("surface")?;
        let surface = resolve_canonical_surface(doc, eval, 0, key, "", source.kind)?;
        refs.body_refs.extend(surface.geom_ref);
    }
    refs.face_refs.extend(source.plane(doc, "plane")?);
    Ok(refs)
}

fn named_tool(source: SourceArgs<'_>) -> Result<&'static CurveTool, DomainError> {
    let given = source.required("operation")?;
    let names = TOOLS.each_ref().map(|tool| tool.name);
    let found = TOOLS.iter().find(|tool| tool.name == given);
    let label = format!("{} {given:?}", source.label("operation"));
    found.ok_or_else(|| wire_err(label, format!("one of {names:?}")))
}

type Recipe = (SurfacingCurveKind, Option<CurveEditRecipe>);

fn offset_recipe(doc: &PartDocument, source: SourceArgs<'_>) -> Result<Recipe, DomainError> {
    source.required("plane")?;
    let distance = source.length(doc, "distance")?;
    Ok((
        SurfacingCurveKind::OffsetCurve,
        Some(CurveEditRecipe::Offset { distance }),
    ))
}

fn fillet_recipe(doc: &PartDocument, source: SourceArgs<'_>) -> Result<Recipe, DomainError> {
    let radius = source.length(doc, "radius")?;
    Ok((
        SurfacingCurveKind::CurveFillet,
        Some(CurveEditRecipe::Fillet {
            radius,
            trim: false,
        }),
    ))
}

fn recipe(
    doc: &PartDocument,
    source: SourceArgs<'_>,
    tool: &CurveTool,
) -> Result<Recipe, DomainError> {
    use SurfacingCurveKind as Kind;
    let project = CurveEditRecipe::Project { direction: None };
    Ok(match tool.name {
        "reverse" => (Kind::ReverseCurve, None),
        "rebuild" => (Kind::RebuildCurve, Some(rebuild(source)?)),
        "fair" => (Kind::FairCurve, Some(fair(source)?)),
        "offset" => return offset_recipe(doc, source),
        "fillet" => return fillet_recipe(doc, source),
        _ => (Kind::ProjectedCurve, Some(project)),
    })
}

fn rebuild(source: SourceArgs<'_>) -> Result<CurveEditRecipe, DomainError> {
    Ok(CurveEditRecipe::Rebuild {
        degree: source.count("degree", 3)?,
        spans: source.count("spans", 4)?,
    })
}

fn fair(source: SourceArgs<'_>) -> Result<CurveEditRecipe, DomainError> {
    let smoothing = source.args.get("smoothing").and_then(Value::as_f64);
    let lock = source.args.get("lockEnds").and_then(Value::as_bool);
    Ok(CurveEditRecipe::Fair {
        smoothing_factor: smoothing.unwrap_or(0.5),
        iterations: source.count("iterations", 10)?,
        lock_end_tangents: lock.unwrap_or(true),
    })
}
