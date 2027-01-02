// SPDX-License-Identifier: GPL-2.0-only
//! The fields of the Bend Part panel, and its `features.add` request.
use crate::{
    features::{
        field::{choice, one_pick, picks, size, toggle},
        panel_input::{PanelInput, PanelRequest, PickedSketch, SketchPick},
        spec::{open_section, prelude::*},
    },
    sketch::SketchEntityId,
};
use serde_json::json;

const METHODS: &[&str] = &[
    "Radius and Angle",
    "Radius and Arc Length",
    "Arc Length and Angle",
];

pub(super) const SECTIONS: &[SectionBlueprint] = &[open_section(
    "bend",
    "Bend Part",
    &[
        one_pick("line", "Bend Line", SelectorKind::SketchEntity),
        picks("body", "Solid", SelectorKind::Body, 0, Some(1)),
        choice("method", "Method", METHODS, "Radius and Angle"),
        size("radius", "Bend Radius", Dimension::Length, "10 mm"),
        size("angle", "Bend Angle", Dimension::Angle, "90 deg"),
        size("arc_length", "Arc Length", Dimension::Length, "15 mm"),
        toggle("flip", "Flip Direction", false),
        toggle("bend_minimum", "Bend Minimum", true),
    ],
)];

fn fill_bend_sizes(
    method: &str,
    input: &mut PanelInput<'_>,
    args: &mut serde_json::Value,
) -> Result<(), DomainError> {
    if method != "arcLengthAndAngle" {
        args["radius"] = json!(input.expression("radius")?);
    }
    if method != "radiusAndArcLength" {
        args["angle"] = json!(input.expression("angle")?);
    }
    if method != "radiusAndAngle" {
        args["arcLength"] = json!(input.expression("arc_length")?);
    }
    input.not_applicable(&["radius", "angle", "arc_length"]);
    Ok(())
}

pub(super) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let (sketch, line) = bend_line(input)?;
    let methods = [
        (METHODS[0], "radiusAndAngle"),
        (METHODS[1], "radiusAndArcLength"),
        (METHODS[2], "arcLengthAndAngle"),
    ];
    let method = input.choice_as("method", &methods)?;
    let mut args = json!({
        "sketchIndex": sketch.index,
        "lineIndex": line,
        "bendType": method,
        "flip": input.toggle("flip")?,
    });
    fill_bend_sizes(method, input, &mut args)?;
    input.not_applicable(&["body", "bend_minimum"]);
    Ok(PanelRequest::feature(featureargs::KIND_BEND_PART, args))
}

/// The sketch, and the position of the picked line in the lines of that sketch.
fn bend_line(input: &mut PanelInput<'_>) -> Result<(PickedSketch, usize), DomainError> {
    input.single_pick("line")?;
    let expected = "a line of a 2D sketch (sketch:<id>/entity/<n>)";
    let pick = input.sketch_picks("line")?.remove(0);
    let SketchPick { sketch, item } = pick;
    let entity = match item {
        Some((kind, number)) if kind == "entity" => SketchEntityId(number),
        _ => return Err(input.refuse("line", expected)),
    };
    let placed = input.doc.sketches().get(sketch.id);
    let placed = placed.map_err(|cause| input.refuse("line", cause))?;
    let mut lines = placed.geometry().lines().iter();
    let line = lines.position(|line| line.id == entity);
    let line = line.ok_or_else(|| input.refuse("line", expected))?;
    Ok((sketch, line))
}
