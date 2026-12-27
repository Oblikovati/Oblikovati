// SPDX-License-Identifier: GPL-2.0-only
//! The fields of the Fit Mesh Face panel, and its `features.add` request.
use super::{FACE_TYPES, KIND_FIT_MESH_FACE};
use crate::features::{
    field::{choice, picks, quantity, size},
    panel_input::{PanelInput, PanelRequest},
    spec::{open_section, prelude::*},
};
use serde_json::json;

const TYPE_LABELS: &[&str] = &["Automatic", "Plane", "Cylinder", "Cone", "Sphere"];

pub(super) const SECTIONS: &[SectionBlueprint] = &[open_section(
    "fit_mesh_face",
    "Fit Mesh Face",
    &[
        picks("facets", "Mesh Facets", SelectorKind::Face, 1, None),
        choice("face_type", "Face Type", TYPE_LABELS, "Automatic"),
        quantity("brush_size", "Brush Size", Dimension::Unitless, "25"),
        size("tolerance", "Tolerance", Dimension::Length, "0.0484 mm"),
    ],
)];

pub(super) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let args = json!({
        "facetRefs": input.faces("facets")?,
        "faceType": input.choice_as("face_type", FACE_TYPES)?,
        "brushSize": input.count("brush_size")?,
        "tolerance": input.expression("tolerance")?,
    });
    Ok(PanelRequest::feature(KIND_FIT_MESH_FACE, args))
}
