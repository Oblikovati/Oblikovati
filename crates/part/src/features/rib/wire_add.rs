// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of a Rib.
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        sketch_rib::{
            RibDirection, RibThickenSide, RibThicknessPlane, SketchRibDefinition, SketchRibRecipe,
        },
        work_geometry::DatumLength,
    },
    features::{
        add_registry::AddedFeature,
        feature_args::{
            contract_args, datum_length, flag_arg, index_arg, named_arg, optional_index_arg,
            positive_length, require_choice, sole_solid_key, tilt_angle,
        },
        wire_helpers::{json_name, sketch_at_index, wire_err},
    },
    sketch::SketchEntityId,
};
use oblikovati_api::wire::featureargs::{self, Rib};
use oblikovati_foundation::DomainError;
use oblikovati_sketch::DocumentSketchId;
use serde_json::Value;

const SUBJECT: &str = "rib";

fn build_rib_recipe(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<SketchRibRecipe, DomainError> {
    let sketch = sketch_at_index(doc, index_arg(v, "sketchIndex")?)?;
    let depth = rib_depth(doc, v)?;
    Ok(SketchRibRecipe {
        version: 1,
        sketch,
        profile_curves: vec![profile_line(doc, sketch, v)?],
        thickness: positive_length(doc, v, "thickness", SUBJECT)?,
        depth,
        to_next: depth.is_none(),
        direction: direction(v)?,
        flip_direction: flag_arg(v, "flipDirection", SUBJECT)?,
        thicken_side: thicken_side(v)?,
        extend_profile: flag_arg(v, "extendProfile", SUBJECT)?,
        draft: tilt_angle(doc, v, "draft", SUBJECT)?,
        thickness_plane: thickness_plane(v)?,
        target_body: sole_solid_key(doc, eval, SUBJECT)?,
    })
}

/// Make a Rib that joins the only solid body of the part.
pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> AddedFeature {
    let _: Rib = contract_args(v, featureargs::KIND_RIB)?;
    require_choice(v, "operation", "join", SUBJECT)?;
    let recipe = build_rib_recipe(doc, eval, v)?;
    let rib = SketchRibDefinition::from_recipe(&recipe).map_err(|c| wire_err(SUBJECT, c))?;
    Ok((
        json_name(v, "Rib"),
        PartFeatureDefinition::SketchRib(Box::new(rib)),
    ))
}

/// No depth means that the rib goes to the body.
fn rib_depth(doc: &PartDocument, args: &Value) -> Result<Option<DatumLength>, DomainError> {
    let to_next = flag_arg(args, "toNext", SUBJECT)?;
    match (to_next, datum_length(doc, args, "depth")?) {
        (_, None) => Ok(None),
        (false, Some(_)) => positive_length(doc, args, "depth", SUBJECT).map(Some),
        (true, Some(_)) => Err(wire_err(
            format!("rib depth {} with toNext", args["depth"]),
            "a depth, or toNext, but not the two together",
        )),
    }
}

fn direction(args: &Value) -> Result<RibDirection, DomainError> {
    let names = [
        ("normalToSketchPlane", RibDirection::NormalToSketchPlane),
        ("parallelToSketchPlane", RibDirection::ParallelToSketchPlane),
    ];
    named_arg(args, "direction", &names, SUBJECT)
}

fn thicken_side(args: &Value) -> Result<RibThickenSide, DomainError> {
    let names = [
        ("symmetric", RibThickenSide::Symmetric),
        ("side1", RibThickenSide::Side1),
        ("side2", RibThickenSide::Side2),
    ];
    named_arg(args, "thickenSide", &names, SUBJECT)
}

fn thickness_plane(args: &Value) -> Result<RibThicknessPlane, DomainError> {
    let names = [
        ("sketch", RibThicknessPlane::AtTop),
        ("atTop", RibThicknessPlane::AtTop),
        ("root", RibThicknessPlane::AtRoot),
        ("atRoot", RibThicknessPlane::AtRoot),
    ];
    named_arg(args, "thicknessPlane", &names, SUBJECT)
}

fn profile_line(
    doc: &PartDocument,
    sketch: DocumentSketchId,
    args: &Value,
) -> Result<SketchEntityId, DomainError> {
    let index = optional_index_arg(args, "profileIndex")?.unwrap_or(0);
    let lines = open_lines(doc, sketch)?;
    let line = usize::try_from(index)
        .ok()
        .and_then(|index| lines.get(index));
    line.copied().ok_or_else(|| {
        let expected = format!("the number of one of {} sketch lines", lines.len());
        wire_err(format!("rib profileIndex {index}"), expected)
    })
}

/// The lines of a sketch that are not construction lines, in the order of the sketch.
pub(super) fn open_lines(
    doc: &PartDocument,
    sketch: DocumentSketchId,
) -> Result<Vec<SketchEntityId>, DomainError> {
    let placed = doc
        .sketches()
        .get(sketch)
        .map_err(|cause| wire_err("rib sketch", cause))?;
    let geometry = placed.geometry();
    let is_profile = |line: &SketchEntityId| !geometry.is_construction(*line).unwrap_or(false);
    Ok(geometry
        .lines()
        .iter()
        .map(|line| line.id)
        .filter(is_profile)
        .collect())
}
