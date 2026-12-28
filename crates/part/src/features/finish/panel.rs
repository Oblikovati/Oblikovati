// SPDX-License-Identifier: GPL-2.0-only
//! The fields of the Finish panel, and its `features.add` request.
use super::KIND_FINISH;
use crate::features::{
    field::{choice, note, picks, toggle},
    panel_input::{PanelInput, PanelRequest},
    spec::{open_section, prelude::*},
};
use serde_json::json;

pub(super) const TYPES: &[&str] = &[
    "Paint",
    "Appearance",
    "Material Coating",
    "Heat Treatment",
    "Surface Texture",
];

/// The appearances that have a color in the viewport.
pub(crate) const APPEARANCES: &[&str] = &[
    "Red",
    "Turquoise",
    "Teal",
    "Blue",
    "Green",
    "Yellow",
    "Black",
    "Black Oxide",
    "Chrome - Polished",
    "Silver",
    "Gold",
    "Barrel Finished",
    "Satin",
    "Natural",
];

/// The text fields and the arguments that they give.
const NOTES: [(&str, &str); 7] = [
    ("process", "process"),
    ("thickness", "thickness"),
    ("hardness", "hardness"),
    ("depth", "depth"),
    ("description", "description"),
    ("short_description", "shortDescription"),
    ("comment", "comment"),
];

pub(super) const SECTIONS: &[SectionBlueprint] = &[
    open_section(
        "input",
        "Input Geometry",
        &[
            picks("faces", "Faces", SelectorKind::Face, 1, None),
            picks("excluded", "Excluded Faces", SelectorKind::Face, 0, None),
            choice("type", "Type", TYPES, "Paint"),
            choice("appearance", "Appearance", APPEARANCES, "Red"),
            note("process", "Process"),
        ],
    ),
    open_section(
        "properties",
        "Properties",
        &[
            note("thickness", "Thickness"),
            note("hardness", "Hardness"),
            note("depth", "Depth"),
            note("description", "Description"),
            note("short_description", "Short Description"),
            note("comment", "Comment"),
            toggle(
                "export_all_parameters",
                "Export all Finish Parameters",
                false,
            ),
        ],
    ),
];

pub(super) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let excluded = match input.picks("excluded")?.is_empty() {
        true => Vec::new(),
        false => input.faces("excluded")?,
    };
    let mut args = json!({
        "faceRefs": input.faces("faces")?,
        "excludedFaceRefs": excluded,
        "type": input.choice("type")?,
        "appearance": input.choice("appearance")?,
        "exportAllParameters": input.toggle("export_all_parameters")?,
    });
    for (field, key) in NOTES {
        args[key] = json!(input.note(field)?);
    }
    Ok(PanelRequest::feature(KIND_FINISH, args))
}
