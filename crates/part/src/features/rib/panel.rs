// SPDX-License-Identifier: GPL-2.0-only
//! The fields of the Rib panel, and its `features.add` request.
use super::wire_add::open_lines;
use crate::{
    features::{
        field::{choice, one_pick, size, toggle},
        panel_input::{PanelInput, PanelRequest},
        spec::{open_section, prelude::*},
    },
    sketch::SketchEntityId,
};
use oblikovati_sketch::DocumentSketchId;
use serde_json::json;

const PROFILE: &str = "one line of a sketch: sketch:<id>/entity/<n>";

pub(super) const SECTIONS: &[SectionBlueprint] = &[open_section(
    "rib",
    "Rib",
    &[
        one_pick("profile", "Profile", SelectorKind::SketchEntity),
        size("thickness", "Thickness", Dimension::Length, "2 mm"),
        choice(
            "side",
            "Thicken",
            &["Symmetric", "Side1", "Side2"],
            "Symmetric",
        ),
        choice(
            "direction",
            "Direction",
            &["ParallelToSketchPlane", "NormalToSketchPlane"],
            "ParallelToSketchPlane",
        ),
        toggle("flip", "Flip Direction", false),
        choice("extent", "Extent", &["ToNext", "Distance"], "ToNext"),
        size("depth", "Depth", Dimension::Length, "10 mm"),
        toggle("extend_profile", "Extend Profile", true),
    ],
)];

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let (sketch, line) = profile_line(input)?;
    let sides = [
        ("Symmetric", "symmetric"),
        ("Side1", "side1"),
        ("Side2", "side2"),
    ];
    let directions = [
        ("ParallelToSketchPlane", "parallelToSketchPlane"),
        ("NormalToSketchPlane", "normalToSketchPlane"),
    ];
    let to_next = input.choice("extent")? == "ToNext";
    let depth = match to_next {
        true => {
            input.not_applicable(&["depth"]);
            None
        }
        false => Some(input.expression("depth")?),
    };
    let args = json!({
        "sketchIndex": sketch,
        "profileIndex": line,
        "thickness": input.expression("thickness")?,
        "thickenSide": input.choice_as("side", &sides)?,
        "direction": input.choice_as("direction", &directions)?,
        "flipDirection": input.toggle("flip")?,
        "toNext": to_next,
        "depth": depth,
        "extendProfile": input.toggle("extend_profile")?,
    });
    Ok(PanelRequest::feature(featureargs::KIND_RIB, args))
}

/// The sketch, and the number of the line as the API counts it.
fn profile_line(input: &mut PanelInput<'_>) -> Result<(u64, usize), DomainError> {
    input.single_pick("profile")?;
    let pick = input.sketch_picks("profile")?.remove(0);
    let Some(("entity", curve)) = pick.item.as_ref().map(|(kind, id)| (kind.as_str(), *id)) else {
        return Err(input.refuse("profile", PROFILE));
    };
    let lines = open_lines(input.doc, DocumentSketchId(pick.sketch))?;
    let line = lines.iter().position(|line| *line == SketchEntityId(curve));
    let line = line.ok_or_else(|| input.refuse("profile", PROFILE))?;
    Ok((pick.sketch, line))
}
