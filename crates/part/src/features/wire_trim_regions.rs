// SPDX-License-Identifier: GPL-2.0-only
//! The region pins, the later stages and the projection limit of a `trim` request (#4405).
use super::{
    wire_helpers::wire_err,
    wire_surfacing_refs::eval_length_expr_or,
    wire_surfacing_trim::{projection_direction, resolve_tool_ref},
};
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::surfacing_feature::{SurfaceTrimTool, SurfacingGeometryRef, TrimRegions, TrimStage},
    surfacing::trim_extend::{RegionAction, RegionPin},
};
use oblikovati_api::wire::featureargs;
use oblikovati_foundation::DomainError;

type Part<'a> = (&'a mut PartDocument, &'a mut PartEvaluationService);

/// The names of the actions; the panel shows the fields of the points in the same sequence.
pub(crate) const ACTIONS: [(RegionAction, &str); 3] = [
    (RegionAction::Keep, "keep"),
    (RegionAction::Discard, "discard"),
    (RegionAction::Divide, "divide"),
];

/// 1000 mm, the largest limit that the feature specification permits.
const LARGEST_LIMIT: f64 = 100.0;

/// What the request has in addition to the first tool, and the references of the later tools.
pub(super) fn trim_regions(
    (doc, eval): Part<'_>,
    args: &featureargs::Trim,
    first: &SurfaceTrimTool,
) -> Result<(TrimRegions, Vec<SurfacingGeometryRef>), DomainError> {
    let pins = region_pins(args.region_pins.as_deref(), "trim.regionPins")?;
    refuse_two_choices(args, &pins)?;
    let stages = args.stages.iter().flatten().enumerate();
    let stages =
        stages.map(|(number, stage)| trim_stage((&mut *doc, &mut *eval), args, (stage, number)));
    let (stages, references): (_, Vec<_>) = stages.collect::<Result<(Vec<_>, Vec<_>), _>>()?;
    let regions = TrimRegions {
        pins,
        stages,
        limit_projection: projection_limit(doc, &args.limit_projection)?,
    };
    require_projection(&regions, first)?;
    Ok((regions, references.concat()))
}

fn refuse_two_choices(args: &featureargs::Trim, pins: &[RegionPin]) -> Result<(), DomainError> {
    let has_side = !args.trim_mode.trim().is_empty() || args.keep_positive;
    match has_side && !pins.is_empty() {
        true => Err(wire_err(
            format!("trim.regionPins with trimMode {:?}", args.trim_mode),
            "region pins, or trimMode or keepPositive, and not the two",
        )),
        false => Ok(()),
    }
}

fn trim_stage(
    (doc, eval): Part<'_>,
    args: &featureargs::Trim,
    (stage, number): (&featureargs::TrimStage, usize),
) -> Result<(TrimStage, Vec<SurfacingGeometryRef>), DomainError> {
    let label = format!("trim.stages[{number}]");
    let pins = region_pins(stage.region_pins.as_deref(), &format!("{label}.regionPins"))?;
    let tools = stage.tool_refs.as_deref().unwrap_or_default();
    if pins.is_empty() || tools.is_empty() {
        let expected = "at least one cutting tool and at least one region pin";
        return Err(wire_err(label, expected));
    }
    let (direction, label) = (projection_direction(args)?, format!("{label}.toolRefs"));
    let found = tools
        .iter()
        .map(|tool| stage_tool((&mut *doc, &mut *eval), (tool, direction), &label));
    let (tools, references) = found.collect::<Result<(Vec<_>, Vec<_>), DomainError>>()?;
    Ok((TrimStage { tools, pins }, references))
}

fn stage_tool(
    (doc, eval): Part<'_>,
    tool: (&str, Option<[f64; 3]>),
    label: &str,
) -> Result<(SurfaceTrimTool, SurfacingGeometryRef), DomainError> {
    let (tool, references) = resolve_tool_ref(doc, eval, tool, label)?;
    let reference = references.into_iter().next();
    let reference = reference.ok_or_else(|| wire_err(label, "a plane or a curve"))?;
    Ok((tool, reference))
}

/// The pins in the sequence of [`ACTIONS`]: two requests with the same regions are the same trim.
fn region_pins(
    pins: Option<&[featureargs::RegionPin]>,
    label: &str,
) -> Result<Vec<RegionPin>, DomainError> {
    let pins = pins.unwrap_or_default().iter();
    let mut pins = pins
        .map(|pin| region_pin(pin, label))
        .collect::<Result<Vec<_>, _>>()?;
    pins.sort_by_key(|pin| pin.action);
    Ok(pins)
}

fn region_pin(pin: &featureargs::RegionPin, label: &str) -> Result<RegionPin, DomainError> {
    let uv = pin.uv.as_deref().unwrap_or_default();
    let place = <[f64; 2]>::try_from(uv)
        .ok()
        .filter(|uv| uv.iter().all(|value| value.is_finite()));
    let uv = place.ok_or_else(|| wire_err(format!("{label}.uv {uv:?}"), "two finite numbers"))?;
    let named = ACTIONS.iter().find(|(_, name)| *name == pin.action);
    let (action, _) = named.ok_or_else(|| {
        let given = format!("{label}.action {:?}", pin.action);
        wire_err(given, "keep, discard or divide")
    })?;
    Ok(RegionPin {
        uv,
        action: *action,
    })
}

fn projection_limit(doc: &PartDocument, text: &str) -> Result<f64, DomainError> {
    let limit = eval_length_expr_or(doc, text, 0.0, "trim.limitProjection")?;
    match (0.0..=LARGEST_LIMIT).contains(&limit) {
        true => Ok(limit),
        false => Err(wire_err(
            format!("trim.limitProjection {text:?}"),
            "a length from 0 mm (no limit) to 1000 mm",
        )),
    }
}

/// A plane cuts the surface where it is, thus a limit has no effect on it.
fn require_projection(regions: &TrimRegions, first: &SurfaceTrimTool) -> Result<(), DomainError> {
    let later = regions.stages.iter().flat_map(|stage| &stage.tools);
    let mut tools = std::iter::once(first).chain(later);
    let is_curve = |tool: &SurfaceTrimTool| matches!(tool, SurfaceTrimTool::Curve3D { .. });
    match regions.limit_projection > 0.0 && !tools.any(is_curve) {
        true => Err(wire_err(
            "trim.limitProjection",
            "a curve or an edge as cutting tool",
        )),
        false => Ok(()),
    }
}

#[cfg(test)]
#[path = "wire_trim_regions_tests.rs"]
mod tests;
