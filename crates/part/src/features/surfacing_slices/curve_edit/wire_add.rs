// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of Edit Curve.
use super::{
    super::{
        curve_input::followed_curves,
        keep_source::{KEEP_ORIGINALS, with_kept_source},
        source_args::{SourceArgs, finalize_from_sources, selected_body},
    },
    AXES, CURVE_LISTS, CurveTool, DUPLICATE, ENDS, KEPT_PARTS, KIND_EDIT_CURVE, OTHER_CURVES,
    REBUILD, TARGET_CURVES, TOOLS,
    division_args::{division, is_division},
    refit,
    reshape_args::{reshape, resolve_iso_curve},
};
use crate::{
    feature::surfacing_feature::{
        CurveEditRecipe, SurfacingCurveKind, SurfacingEvalOptions, SurfacingGeometryRef,
        SurfacingInputRefs, SurfacingOperation,
    },
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, contract::fields_of},
        spec::prelude::*,
        wire_surfacing_refs::resolve_canonical_surface,
    },
    surfacing::NurbsCurve3D,
};
use oblikovati_api::wire::featureargs;
use serde_json::Value;

const TOOL_NAMES: &[&str] = &{
    let mut names = [""; TOOLS.len()];
    let mut place = 0;
    while place < TOOLS.len() {
        names[place] = TOOLS[place].name;
        place += 1;
    }
    names
};
const END_NAMES: &[&str] = &[ENDS[0].1, ENDS[1].1];

pub(crate) const EDIT_CURVE_ARGS: ArgTable = ArgTable {
    choice: &[
        ("operation", TOOL_NAMES),
        (refit::TYPE, refit::TYPE_NAMES),
        ("direction1", &[AXES[0].1, AXES[1].1, AXES[2].1]),
        ("direction2", &[AXES[0].1, AXES[1].1, AXES[2].1]),
        ("keep", &[KEPT_PARTS[0].1, KEPT_PARTS[1].1]),
        ("end", END_NAMES),
        ("movedEnd", END_NAMES),
        ("fixedEnd", &["locked", "floating"]),
        ("sectionMode", &["segment", "slice"]),
        ("criterion", &["geometry", "parameter", "distance"]),
        ("transform", &["translate", "rotate", "rotateScale"]),
        ("tangentAlign", &["normal", "u", "v"]),
        ("region", &["local", "global"]),
    ],
    limited: &[
        ("offsetMode", &["automatic"]),
        ("offsetMeasure", &["arcLength"]),
        ("deviationTolerance", &[]),
        ("minimumSpanLength", &[]),
        ("bothSides", &["false"]),
        ("attach", &["false"]),
        ("restoreConnection", &["false"]),
        ("blendContinuity", &["none"]),
        ("startCondition", &["free"]),
        ("endCondition", &["free"]),
        ("trimType", &[]),
        ("rangeStart", &["0"]),
        ("rangeEnd", &["1"]),
        ("sliceOutput", &["curve", "editPoints"]),
    ],
    ..ArgTable::of(fields_of::<featureargs::EditCurve>)
};

fn resolve_curve_refs(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    source: SourceArgs<'_>,
    tool: &CurveTool,
) -> Result<(NurbsCurve3D, SurfacingInputRefs), DomainError> {
    if tool.name == DUPLICATE
        && let Some(found) = resolve_iso_curve(doc, eval, source)?
    {
        return Ok(found);
    }
    let mut refs = place_references(doc, eval, source, tool)?;
    let is_given = |key: &&str| tool.args.contains(key) && !is_left_out(source, tool, key);
    let others: Vec<&str> = OTHER_CURVES.into_iter().filter(is_given).collect();
    let (curve, followed) = followed_curves(doc, eval, source, ("curve", &others))?;
    refs.sketch_curve_refs = followed.sketch_curve_refs;
    refuse_same_curve(source, &others, &refs.sketch_curve_refs)?;
    Ok((curve, refs))
}

/// A click near the end of the curve can select it a second time. A list can have it, because a
/// curve can also meet itself.
fn refuse_same_curve(
    source: SourceArgs<'_>,
    others: &[&str],
    references: &[SurfacingGeometryRef],
) -> Result<(), DomainError> {
    let is_first = |reference| references.first() == Some(reference);
    let mut single = others.iter().zip(references.iter().skip(1));
    match single.find(|(key, reference)| !CURVE_LISTS.contains(key) && is_first(reference)) {
        Some((key, _)) => Err(wire_err(
            source.label(key),
            "a curve that is different from the changed curve",
        )),
        None => Ok(()),
    }
}

/// A rebuild has a second curve only for the knots of it, and no list of curves is necessary for
/// all uses of a tool.
fn is_left_out(source: SourceArgs<'_>, tool: &CurveTool, key: &str) -> bool {
    let is_optional = [REBUILD, "trim"].contains(&tool.name) || CURVE_LISTS.contains(&key);
    is_optional && source.args.get(key).is_none_or(Value::is_null)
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
    let op = operation(kind, curve, recipe.as_ref());
    let opts = (recipe, SurfacingEvalOptions::default());
    let made = finalize_from_sources((doc, eval), KIND_EDIT_CURVE, op, refs, opts)?;
    keep_or_replace(doc, source, tool, made)
}

/// Only a division can have more than one curve.
fn operation(
    kind: SurfacingCurveKind,
    curve: NurbsCurve3D,
    recipe: Option<&CurveEditRecipe>,
) -> SurfacingOperation {
    match recipe {
        Some(CurveEditRecipe::Divide { .. }) => SurfacingOperation::CurvePieces {
            kind,
            curves: vec![curve],
            parents: Vec::new(),
        },
        _ => SurfacingOperation::Curve3D { kind, curve },
    }
}

fn keep_or_replace(
    doc: &PartDocument,
    source: SourceArgs<'_>,
    tool: &CurveTool,
    made: (String, PartFeatureDefinition),
) -> AddedFeature {
    match tool.args.contains(&KEEP_ORIGINALS) {
        // A rebuild without this argument replaces its curve, as before the argument existed.
        true if tool.name != REBUILD || source.args.get(KEEP_ORIGINALS).is_some() => {
            with_kept_source(doc, source, made)
        }
        _ => Ok(made),
    }
}

/// The surface and the plane that the tool uses.
fn place_references(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    source: SourceArgs<'_>,
    tool: &CurveTool,
) -> Result<SurfacingInputRefs, DomainError> {
    let mut refs = SurfacingInputRefs::default();
    if needs_surface(source, tool)? {
        let key = source.required("surface")?;
        let body = selected_body(key);
        let (id, key) = (body.feature_id, body.reference_key);
        let surface = resolve_canonical_surface(doc, eval, id, &key, "", source.kind)?;
        refs.body_refs.extend(surface.geom_ref);
    }
    refs.face_refs.extend(source.plane(doc, "plane")?);
    Ok(refs)
}

/// Two crossing curves can take the place of the surface in the tool that reads them.
fn needs_surface(source: SourceArgs<'_>, tool: &CurveTool) -> Result<bool, DomainError> {
    let targets = source.args.get(TARGET_CURVES).and_then(Value::as_array);
    match targets.filter(|targets| !targets.is_empty()) {
        None => Ok(tool.args.contains(&"surface")),
        Some(targets) if targets.len() != 2 || source.text("surface").is_some() => Err(wire_err(
            format!("{} ({})", source.label(TARGET_CURVES), targets.len()),
            "a surface, or two curves that cross",
        )),
        Some(_) => Ok(false),
    }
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
    let recipe = CurveEditRecipe::Offset {
        distance: source.length(doc, "distance")?,
        cut_loops: source.switch("cutLoops", false)?,
    };
    Ok((SurfacingCurveKind::OffsetCurve, Some(recipe)))
}

fn trim(source: SourceArgs<'_>) -> Result<CurveEditRecipe, DomainError> {
    source.only(&["curve", "operation", "cutter", "keep", KEEP_ORIGINALS])?;
    let keep = source.choice("keep", &KEPT_PARTS)?;
    Ok(CurveEditRecipe::Trim {
        keep_end: keep == KEPT_PARTS[1].1,
    })
}

fn recipe(
    doc: &PartDocument,
    source: SourceArgs<'_>,
    tool: &CurveTool,
) -> Result<Recipe, DomainError> {
    use SurfacingCurveKind as Kind;
    Ok(match tool.name {
        "reverse" => (Kind::ReverseCurve, None),
        REBUILD => (Kind::RebuildCurve, Some(rebuild(doc, source)?)),
        "fair" => (Kind::FairCurve, Some(fair(source)?)),
        "offset" => {
            source.required("plane")?;
            return offset_recipe(doc, source);
        }
        "offsetOnSurface" => return offset_recipe(doc, source),
        "trim" if is_division(source, tool.name) => return changed_curve(doc, source, tool),
        "trim" | "combine" | "tangentLine" => return from_two_curves(source, tool),
        _ => return changed_curve(doc, source, tool),
    })
}

fn cut(
    doc: &PartDocument,
    source: SourceArgs<'_>,
    tool: &CurveTool,
) -> Result<(SurfacingCurveKind, CurveEditRecipe), DomainError> {
    let division = division(doc, source, tool.name)?;
    Ok((
        SurfacingCurveKind::BrokenCurve,
        CurveEditRecipe::Divide { division },
    ))
}

fn changed_curve(
    doc: &PartDocument,
    source: SourceArgs<'_>,
    tool: &CurveTool,
) -> Result<Recipe, DomainError> {
    let (kind, recipe) = match tool.name {
        "project" => (
            SurfacingCurveKind::ProjectedCurve,
            CurveEditRecipe::Project { direction: None },
        ),
        "trim" | "section" | "breakAtInflections" | "breakAtCrossings" => cut(doc, source, tool)?,
        name => {
            let (kind, reshape) = reshape(doc, source, name)?;
            (kind, CurveEditRecipe::Reshape { reshape })
        }
    };
    Ok((kind, Some(recipe)))
}

/// Each curve is seen along its direction. The usual direction is square to the plane of the curve.
fn combine(source: SourceArgs<'_>) -> Result<CurveEditRecipe, DomainError> {
    if source.switch("automaticDirection", true)? {
        source.only(&["curve", "operation", "second", "automaticDirection"])?;
        return Ok(CurveEditRecipe::Combine { directions: None });
    }
    let directions = [axis(source, "direction1")?, axis(source, "direction2")?];
    Ok(CurveEditRecipe::Combine {
        directions: Some(directions),
    })
}

fn axis(source: SourceArgs<'_>, key: &str) -> Result<[f64; 3], DomainError> {
    let name = source.choice(key, &AXES)?;
    Ok(AXES.map(|(_, axis)| f64::from(u8::from(axis == name))))
}

fn tangent_line(source: SourceArgs<'_>) -> Result<CurveEditRecipe, DomainError> {
    Ok(CurveEditRecipe::TangentLine {
        solution: source.count("solution", 1)?,
    })
}

fn from_two_curves(source: SourceArgs<'_>, tool: &CurveTool) -> Result<Recipe, DomainError> {
    use SurfacingCurveKind as Kind;
    Ok(match tool.name {
        "combine" => (Kind::CombinedCurve, Some(combine(source)?)),
        "tangentLine" => (Kind::TangentLine, Some(tangent_line(source)?)),
        _ => (Kind::TrimmedCurve, Some(trim(source)?)),
    })
}

fn rebuild(doc: &PartDocument, source: SourceArgs<'_>) -> Result<CurveEditRecipe, DomainError> {
    if source.args.get(refit::TYPE).is_some() {
        return refit::recipe(doc, source);
    }
    source.only(&["curve", "operation", "degree", "spans", KEEP_ORIGINALS])?;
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
