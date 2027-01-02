// SPDX-License-Identifier: GPL-2.0-only
//! The requests of the tools that change, copy, or cut a curve (#4405).
use super::{
    super::keep_source::KEEP_ORIGINALS,
    CurveTool, ENDS, KEPT_PARTS, KIND_EDIT_CURVE, TARGET_CURVES,
    division_args::{CRITERIA, MODES, SLICES, TRIM},
    reshape_args::{FIXED_ENDS, TRANSFORMS},
    tangent_args::{ALIGNS, REGIONS, TURNS},
    tool_fields::{
        CONTROL, CONTROLS, KEEP_SOURCE, POINTS, changes_in_place, only_adds, takes_many,
    },
};
use crate::features::{
    panel_input::{PanelInput, PanelRequest},
    spec::prelude::*,
};
use serde_json::{Value, json};

/// The request of `tool`, or none for a tool of the first section of the panel.
pub(super) fn request(
    input: &mut PanelInput<'_>,
    tool: &CurveTool,
) -> Result<Option<PanelRequest>, DomainError> {
    if takes_many(tool.label) {
        return many(input, tool).map(Some);
    }
    let Some(mut args) = one_curve(input, tool)? else {
        return Ok(None);
    };
    input.single_pick("curve")?;
    args["curve"] = input.curves("curve")?.remove(0);
    args["operation"] = json!(tool.name);
    args[KEEP_ORIGINALS] = json!(keeps_source(input, tool)?);
    Ok(Some(PanelRequest::feature(KIND_EDIT_CURVE, args)))
}

/// The panel shows one of the two fields, because their first values are different.
fn keeps_source(input: &mut PanelInput<'_>, tool: &CurveTool) -> Result<bool, DomainError> {
    input.not_applicable(&[KEEP_ORIGINALS, KEEP_SOURCE]);
    let only_adds = tool.name == "section" && only_adds(input.values());
    match changes_in_place(tool.label) {
        true => Ok(only_adds || input.toggle(KEEP_SOURCE)?),
        false => input.toggle(KEEP_ORIGINALS),
    }
}

/// The arguments of a tool that changes one curve.
fn one_curve(input: &mut PanelInput<'_>, tool: &CurveTool) -> Result<Option<Value>, DomainError> {
    let args = match tool.label {
        "Add Points" => added_points(input)?,
        "Stretch" => stretch(input)?,
        "Fit" => fit(input)?,
        "Transform to Rails" => transform(input)?,
        "Project Tangent" => tangent(input)?,
        _ => return Ok(None),
    };
    Ok(Some(args))
}

/// One feature for each curve. One undo removes all of them.
fn many(input: &mut PanelInput<'_>, tool: &CurveTool) -> Result<PanelRequest, DomainError> {
    let args = match tool.label {
        "Section" => {
            let mut args = section(input)?;
            args[KEEP_ORIGINALS] = json!(keeps_source(input, tool)?);
            args
        }
        // A copy always keeps its source.
        "Duplicate" => json!({ "operation": tool.name }),
        _ => breaks(input, tool)?,
    };
    let mut features = input.curves("curves")?.into_iter().map(|curve| {
        let mut args = args.clone();
        args["curve"] = curve;
        PanelRequest::feature(KIND_EDIT_CURVE, args)
    });
    let first = features.next();
    let first = first.ok_or_else(|| input.refuse("curves", "one curve or more"))?;
    Ok(first.and(features.collect()))
}

/// The cutting curves are in the panel only for the crossings.
fn breaks(input: &mut PanelInput<'_>, tool: &CurveTool) -> Result<Value, DomainError> {
    let keeps = keeps_source(input, tool)?;
    let mut args = json!({ "operation": tool.name, KEEP_ORIGINALS: keeps });
    if tool.args.contains(&"cutters") {
        args["cutters"] = json!(listed(input, "cutters")?);
    }
    Ok(args)
}

fn added_points(input: &mut PanelInput<'_>) -> Result<Value, DomainError> {
    input.required_picks("points")?;
    Ok(json!({
        "points": input.points("points")?,
        "end": input.choice_as("extendedEnd", &ENDS)?,
    }))
}

fn stretch(input: &mut PanelInput<'_>) -> Result<Value, DomainError> {
    input.single_pick("position")?;
    Ok(json!({
        "movedEnd": input.choice_as("movedEnd", &ENDS)?,
        "position": input.points("position")?.remove(0),
        "fixedEnd": input.choice_as("fixedEnd", &FIXED_ENDS)?,
    }))
}

/// The selected curves, or nothing for a field without a selection.
fn listed(
    input: &mut PanelInput<'_>,
    field: &'static str,
) -> Result<Option<Vec<Value>>, DomainError> {
    match input.picks(field)?.is_empty() {
        true => Ok(None),
        false => input.curves(field).map(Some),
    }
}

fn section(input: &mut PanelInput<'_>) -> Result<Value, DomainError> {
    let mut args = match input.choice("sectionMode")?.as_str() {
        TRIM => trim_side(input)?,
        mode => section_mode(input, mode == MODES[1].0)?,
    };
    let rule = input.choice_as("criterion", &CRITERIA)?;
    if args["operation"] == json!("section") {
        args["criterion"] = json!(rule);
    } else if rule != CRITERIA[0].1 {
        let expected = "Geometry, because Trim has no function for it; or the mode Segment";
        return Err(input.refuse("criterion", expected));
    }
    add_cuts(input, rule, &mut args)?;
    Ok(args)
}

fn trim_side(input: &mut PanelInput<'_>) -> Result<Value, DomainError> {
    input.not_applicable(&["sliceOutput", "keep"]);
    let pieces = input.note("keptPieces")?;
    let pieces = pieces.map(|text| numbers::<usize>(input, "keptPieces", &text));
    Ok(match pieces.transpose()? {
        Some(pieces) => json!({ "operation": "trim", "keptPieces": pieces }),
        None => json!({ "operation": "trim", "keep": input.choice_as("keep", &KEPT_PARTS)? }),
    })
}

fn section_mode(input: &mut PanelInput<'_>, is_slice: bool) -> Result<Value, DomainError> {
    input.not_applicable(&["keep", "keptPieces", "sliceOutput"]);
    if !is_slice {
        return Ok(json!({ "operation": "section", "sectionMode": MODES[0].1 }));
    }
    if input.choice("sliceOutput")? == POINTS {
        return Err(input.refuse("sliceOutput", "Create Curve or Insert Edit Points"));
    }
    let made = input.choice_as("sliceOutput", &SLICES)?;
    Ok(json!({ "operation": "section", "sectionMode": MODES[1].1, "sliceOutput": made }))
}

fn add_cuts(input: &mut PanelInput<'_>, rule: &str, args: &mut Value) -> Result<(), DomainError> {
    input.not_applicable(&["cutters", "plane", "cutParameter"]);
    input.not_applicable(&["count", "distance", "repeat"]);
    match rule {
        "geometry" => {
            args["cutters"] = json!(listed(input, "cutters")?);
            args["plane"] = json!(input.optional_pick("plane")?);
        }
        "parameter" => add_parameters(input, args)?,
        _ => {
            args["distance"] = json!(input.expression("distance")?);
            args["repeat"] = json!(input.count("repeat")?);
        }
    }
    Ok(())
}

/// One cut is at the parameter. The API counts the parts, and the panel counts the cuts.
fn add_parameters(input: &mut PanelInput<'_>, args: &mut Value) -> Result<(), DomainError> {
    match input.count("count")? {
        1 => args["parameters"] = json!(cut_parameters(input)?),
        cuts => args["count"] = json!(cuts + 1),
    }
    Ok(())
}

/// Without a text the cut is in the middle.
fn cut_parameters(input: &mut PanelInput<'_>) -> Result<Vec<f64>, DomainError> {
    let text = input.note("cutParameter")?;
    let read = text.map(|text| numbers(input, "cutParameter", &text));
    Ok(read.transpose()?.unwrap_or_else(|| vec![0.5]))
}

fn fit(input: &mut PanelInput<'_>) -> Result<Value, DomainError> {
    Ok(json!({
        "moreCurves": listed(input, "moreCurves")?,
        "degree": input.count("degree")?,
        "spans": input.count("spans")?,
        "tolerance": input.note("tolerance")?,
    }))
}

fn transform(input: &mut PanelInput<'_>) -> Result<Value, DomainError> {
    input.single_pick("rail1")?;
    input.single_pick("rail2")?;
    Ok(json!({
        "rail1": input.curves("rail1")?.remove(0),
        "rail2": input.curves("rail2")?.remove(0),
        "param1": rail_place(input, "param1")?,
        "param2": rail_place(input, "param2")?,
        "transform": input.choice_as("transform", &TRANSFORMS)?,
    }))
}

fn rail_place(input: &mut PanelInput<'_>, field: &'static str) -> Result<Option<f64>, DomainError> {
    let text = input.note(field)?;
    let read = text.map(|text| numbers::<f64>(input, field, &text));
    Ok(read
        .transpose()?
        .and_then(|numbers| numbers.first().copied()))
}

/// Numbers with commas between them.
fn numbers<T: std::str::FromStr>(
    input: &PanelInput<'_>,
    field: &str,
    text: &str,
) -> Result<Vec<T>, DomainError> {
    let read = text.split(',').map(|part| part.trim().parse());
    let read = read.collect::<Result<Vec<T>, _>>();
    read.map_err(|_| input.refuse(field, "numbers with commas between them"))
}

fn tangent(input: &mut PanelInput<'_>) -> Result<Value, DomainError> {
    let mut args = json!({
        "targetUv": contact(input)?,
        "end": input.choice_as("end", &ENDS)?,
        "matchCurvature": input.choice(CONTROL)? == CONTROLS[1],
        "tangentAlign": input.choice_as("tangentAlign", &ALIGNS)?,
        "region": input.choice_as("region", &REGIONS)?,
        "parameter": input.number("parameter")?,
    });
    add_sizes(input, &mut args)?;
    add_target(input, &mut args)?;
    Ok(args)
}

/// Without a text the contact is the nearest place of the surface.
fn contact(input: &mut PanelInput<'_>) -> Result<Option<Vec<f64>>, DomainError> {
    let text = input.note("targetUv")?;
    let read = text.map(|text| numbers(input, "targetUv", &text));
    read.transpose()
}

/// The switches and the sizes have the same name in the panel and in the API.
fn add_sizes(input: &mut PanelInput<'_>, args: &mut Value) -> Result<(), DomainError> {
    for field in [
        "matchPosition",
        "matchTangent",
        "keepTangentLength",
        "reverse",
    ] {
        args[field] = json!(input.toggle(field)?);
    }
    for field in ["tangentScale", "contactTolerance"] {
        args[field] = json!(input.expression(field)?);
    }
    let turns = TURNS.map(|field| input.expression(field));
    args["rotation"] = json!(turns.into_iter().collect::<Result<Vec<_>, _>>()?);
    Ok(())
}

fn add_target(input: &mut PanelInput<'_>, args: &mut Value) -> Result<(), DomainError> {
    let curves = listed(input, TARGET_CURVES)?;
    let has_surface = !input.picks("surfaces")?.is_empty();
    match (curves, has_surface) {
        (None, true) => args["surface"] = json!(input.surfaces("surfaces")?.remove(0)),
        (Some(curves), false) => args[TARGET_CURVES] = json!(curves),
        _ => return Err(input.refuse("surfaces", "a surface, or two target curves")),
    }
    Ok(())
}

#[cfg(test)]
#[path = "tool_request_tests.rs"]
mod tests;
