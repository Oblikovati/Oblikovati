// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of Edit Curve.
use super::{
    super::{
        curve_input::CurveInputs,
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
            TOOLS[6].name,
        ],
    )],
    ..NO_ARGS
};

/// Make a curve from a selected curve; `operation` names how.
pub(crate) fn add_edited_curve(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let kind = KIND_EDIT_CURVE;
    let source = SourceArgs { args, kind };
    let tool = named_tool(source)?;
    source.only(tool.args)?;
    let mut refs = place_references(doc, eval, source, tool)?;
    let mut curves = CurveInputs::new(doc, eval, args, kind);
    let curve = curves.curve("curve")?;
    if tool.args.contains(&"second") {
        curves.curve("second")?;
    }
    refs.sketch_curve_refs = curves.references()?.sketch_curve_refs;
    if refs.sketch_curve_refs.is_empty() {
        let expected = "a reference to a curve of the part";
        return Err(wire_err(source.label("curve"), expected));
    }
    let (curve_kind, recipe) = recipe(doc, source, tool)?;
    let operation = SurfacingOperation::Curve3D {
        kind: curve_kind,
        curve,
    };
    let options = SurfacingEvalOptions::default();
    finalize_from_sources(doc, kind, operation, refs, (recipe, options))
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

fn recipe(
    doc: &PartDocument,
    source: SourceArgs<'_>,
    tool: &CurveTool,
) -> Result<Recipe, DomainError> {
    use SurfacingCurveKind as Kind;
    Ok(match tool.name {
        "reverse" => (Kind::ReverseCurve, None),
        "rebuild" => (Kind::RebuildCurve, Some(rebuild(source)?)),
        "fair" => (Kind::FairCurve, Some(fair(source)?)),
        "planarize" => (Kind::PlanarizeCurve, Some(BEST_FIT)),
        "offset" => {
            source.required("plane")?;
            let distance = source.length(doc, "distance")?;
            (
                Kind::OffsetCurve,
                Some(CurveEditRecipe::Offset { distance }),
            )
        }
        "fillet" => {
            let radius = source.length(doc, "radius")?;
            (Kind::CurveFillet, Some(CurveEditRecipe::Fillet { radius }))
        }
        _ => {
            let project = CurveEditRecipe::Project { direction: None };
            (Kind::ProjectedCurve, Some(project))
        }
    })
}

/// Without a work plane, a curve becomes flat in the plane that is nearest to it.
const BEST_FIT: CurveEditRecipe = CurveEditRecipe::Planarize {
    plane_origin: None,
    plane_normal: None,
};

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
