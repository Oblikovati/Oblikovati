// SPDX-License-Identifier: GPL-2.0-only
//! The panels of Freeform Face and Convert to Freeform, and their requests.
use super::{
    super::panel_parts::{number, shown_surfaces, surfaces},
    KIND_CONVERT, KIND_FACE, face_corners, grid_spacing,
};
use crate::features::{
    field::{choice, picks, quantity},
    panel_input::{PanelInput, PanelRequest, point_text},
    spec::{open_section, prelude::*},
};
use serde_json::json;

/// Equal intervals with a given number of faces.
const UNIFORM: &str = "Uniform";
/// As many faces as the curvature of the surface needs for a deviation.
const CURVATURE: &str = "Curvature";
const SPACINGS: &[&str] = &[UNIFORM, CURVATURE];

/// The panel fields and the arguments of one direction.
struct Direction {
    spacing: &'static str,
    faces: &'static str,
    deviation: &'static str,
    faces_arg: &'static str,
    deviation_arg: &'static str,
}

const LENGTH: Direction = Direction {
    spacing: "length_spacing",
    faces: "length_faces",
    deviation: "length_deviation",
    faces_arg: "facesLength",
    deviation_arg: "deviationLength",
};

const WIDTH: Direction = Direction {
    spacing: "width_spacing",
    faces: "width_faces",
    deviation: "width_deviation",
    faces_arg: "facesWidth",
    deviation_arg: "deviationWidth",
};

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
        choice(LENGTH.spacing, "Length Spacing", SPACINGS, UNIFORM),
        quantity(LENGTH.faces, "Length Faces", Dimension::Unitless, "4"),
        quantity(
            LENGTH.deviation,
            "Length Deviation",
            Dimension::Length,
            "1.000 mm",
        ),
        choice(WIDTH.spacing, "Width Spacing", SPACINGS, UNIFORM),
        quantity(WIDTH.faces, "Width Faces", Dimension::Unitless, "4"),
        quantity(
            WIDTH.deviation,
            "Width Deviation",
            Dimension::Length,
            "1.000 mm",
        ),
    ],
)];

pub(super) fn face_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    input.not_applicable(&["mode", "sides"]);
    let args = json!({ "corners": input.points("corners")? });
    Ok(PanelRequest::feature(KIND_FACE, args))
}

pub(super) fn convert_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    input.single_pick("surfaces")?;
    let mut args = json!({ "surface": input.surfaces("surfaces")?.remove(0) });
    for direction in [LENGTH, WIDTH] {
        if input.choice(direction.spacing)? == CURVATURE {
            input.not_applicable(&[direction.faces]);
            args[direction.deviation_arg] = json!(input.expression(direction.deviation)?);
        } else {
            input.not_applicable(&[direction.deviation]);
            args[direction.faces_arg] = json!(input.count(direction.faces)?);
        }
    }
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
    let Some(spacing) = grid_spacing(def) else {
        return InitialPanelValues::new();
    };
    let mut shown = panel_map([("surfaces", shown_surfaces(def))]);
    for (direction, (faces, deviation)) in [LENGTH, WIDTH].into_iter().zip(spacing) {
        shown.extend(match deviation {
            None => panel_map([
                (direction.spacing, choice_value(UNIFORM)),
                (direction.faces, number(faces as f64)),
            ]),
            Some(limit) => panel_map([
                (direction.spacing, choice_value(CURVATURE)),
                (direction.deviation, expr_val(limit, "cm")),
            ]),
        });
    }
    shown
}

/// A direction shows the value that its spacing uses.
pub(crate) fn convert_shows(field: &str, values: &InitialPanelValues) -> bool {
    let is_curvature =
        |direction: &Direction| values.get(direction.spacing) == Some(&choice_value(CURVATURE));
    [LENGTH, WIDTH].iter().all(|direction| {
        let (faces, deviation) = (field == direction.faces, field == direction.deviation);
        !(faces && is_curvature(direction) || deviation && !is_curvature(direction))
    })
}
