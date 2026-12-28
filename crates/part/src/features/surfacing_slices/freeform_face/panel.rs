// SPDX-License-Identifier: GPL-2.0-only
//! The panels of Freeform Face and Convert to Freeform, and their requests.
use super::{
    super::panel_parts::{number, shown_surfaces, surfaces},
    KIND_CONVERT, KIND_FACE, face_corners, grid_faces,
};
use crate::features::{
    field::{picks, quantity},
    panel_input::{PanelInput, PanelRequest, point_text},
    spec::{open_section, prelude::*},
};
use serde_json::json;

pub(super) const FACE: &[SectionBlueprint] = &[open_section(
    "freeform_face",
    "Freeform Face",
    &[
        FieldBlueprint::Choice {
            id: "mode",
            label: "Mode",
            options: &["Simple", "Edge"],
            default_selected: "Simple",
            radio: true,
        },
        FieldBlueprint::Choice {
            id: "sides",
            label: "Sides",
            options: &["Four", "Multiple"],
            default_selected: "Four",
            radio: true,
        },
        picks("corners", "Corners", SelectorKind::Vertex, 4, Some(4)),
    ],
)];

pub(super) const CONVERT: &[SectionBlueprint] = &[open_section(
    "freeform_convert",
    "Convert to Freeform",
    &[
        surfaces("Face", 1, 1),
        quantity("length_faces", "Length Faces", Dimension::Unitless, "4"),
        quantity("width_faces", "Width Faces", Dimension::Unitless, "4"),
    ],
)];

pub(super) fn face_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    input.not_applicable(&["mode", "sides"]);
    let args = json!({ "corners": input.points("corners")? });
    Ok(PanelRequest::feature(KIND_FACE, args))
}

pub(super) fn convert_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    input.single_pick("surfaces")?;
    let args = json!({
        "surface": input.surfaces("surfaces")?.remove(0),
        "facesLength": input.count("length_faces")?,
        "facesWidth": input.count("width_faces")?,
    });
    Ok(PanelRequest::feature(KIND_CONVERT, args))
}

pub(super) fn show_face(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let corners = face_corners(def).unwrap_or_default();
    let corners = corners.iter().map(|corner| point_text(*corner));
    panel_map([
        ("mode", choice_value("Simple")),
        ("sides", choice_value("Four")),
        ("corners", sel_val(corners.collect())),
    ])
}

pub(super) fn show_converted(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some([length, width]) = grid_faces(def) else {
        return InitialPanelValues::new();
    };
    panel_map([
        ("surfaces", shown_surfaces(def)),
        ("length_faces", number(length as f64)),
        ("width_faces", number(width as f64)),
    ])
}
