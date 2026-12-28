// SPDX-License-Identifier: GPL-2.0-only
//! The fields of the Rib panel, and its `features.add` request.
use super::wire_add::open_lines;
use crate::{
    features::{
        field::{choice, one_pick, picks, quantity, size, toggle},
        panel_input::{PanelInput, PanelRequest, PickedSketch},
        spec::{open_section, prelude::*},
    },
    sketch::SketchEntityId,
};
use serde_json::json;

const PROFILE: &str = "one line of a sketch: sketch:<id>/entity/<n>";

pub(super) const SECTIONS: &[SectionBlueprint] = &[
    open_section(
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
    ),
    open_section(
        "draft",
        "Draft",
        &[
            FieldBlueprint::Choice {
                id: "thickness_plane",
                label: "Hold Thickness",
                options: &["At Top", "At Root"],
                default_selected: "At Top",
                radio: true,
            },
            quantity("draft", "Draft Angle", Dimension::Angle, "0 deg"),
        ],
    ),
    open_section(
        "boss",
        "Boss",
        &[
            picks(
                "boss_centers",
                "Centers",
                SelectorKind::SketchEntity,
                0,
                None,
            ),
            toggle("boss_select_all", "Select All", false),
            size("boss_diameter", "Diameter", Dimension::Length, "5 mm"),
            quantity("boss_offset", "Offset", Dimension::Length, "0 mm"),
            quantity("boss_draft", "Draft Angle", Dimension::Angle, "0 deg"),
        ],
    ),
];

const RIB_SIDES: &[(&str, &str)] = &[
    ("Symmetric", "symmetric"),
    ("Side1", "side1"),
    ("Side2", "side2"),
];
const RIB_DIRECTIONS: &[(&str, &str)] = &[
    ("ParallelToSketchPlane", "parallelToSketchPlane"),
    ("NormalToSketchPlane", "normalToSketchPlane"),
];
const RIB_THICKNESS_PLANES: &[(&str, &str)] = &[("At Top", "atTop"), ("At Root", "atRoot")];

const BOSS_FIELDS: &[&str] = &[
    "boss_centers",
    "boss_select_all",
    "boss_diameter",
    "boss_offset",
    "boss_draft",
];

fn rib_depth_arg(input: &mut PanelInput<'_>) -> Result<(bool, Option<String>), DomainError> {
    let to_next = input.choice("extent")? == "ToNext";
    if to_next {
        input.not_applicable(&["depth"]);
        Ok((true, None))
    } else {
        Ok((false, Some(input.expression("depth")?)))
    }
}

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let (sketch, line) = profile_line(input)?;
    let (to_next, depth) = rib_depth_arg(input)?;
    input.not_applicable(BOSS_FIELDS);
    let args = json!({
        "sketchIndex": sketch.index, "profileIndex": line,
        "thickness": input.expression("thickness")?,
        "thickenSide": input.choice_as("side", RIB_SIDES)?,
        "direction": input.choice_as("direction", RIB_DIRECTIONS)?,
        "flipDirection": input.toggle("flip")?, "toNext": to_next,
        "depth": depth, "extendProfile": input.toggle("extend_profile")?,
        "draft": input.expression("draft")?,
        "thicknessPlane": input.choice_as("thickness_plane", RIB_THICKNESS_PLANES)?,
    });
    Ok(PanelRequest::feature(featureargs::KIND_RIB, args))
}

/// The sketch, and the number of the line as the API counts it.
fn profile_line(input: &mut PanelInput<'_>) -> Result<(PickedSketch, usize), DomainError> {
    input.single_pick("profile")?;
    let pick = input.sketch_picks("profile")?.remove(0);
    let Some(("entity", curve)) = pick.item.as_ref().map(|(kind, id)| (kind.as_str(), *id)) else {
        return Err(input.refuse("profile", PROFILE));
    };
    let lines = open_lines(input.doc, pick.sketch.id)?;
    let line = lines.iter().position(|line| *line == SketchEntityId(curve));
    let line = line.ok_or_else(|| input.refuse("profile", PROFILE))?;
    Ok((pick.sketch, line))
}
