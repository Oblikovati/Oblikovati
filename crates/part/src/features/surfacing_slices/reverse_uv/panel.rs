// SPDX-License-Identifier: GPL-2.0-only
//! The panel of Reverse Surface UV.
use super::{
    super::panel_parts::{RESET, choice, operation, shown_surfaces},
    CHANGES, OPERATION, OPERATIONS, TARGET,
};
use crate::{
    feature::surfacing_feature::SurfacingOperation,
    features::{
        field::picks,
        panel_input::{PanelInput, PanelRequest},
        spec::{open_section, prelude::*},
    },
};
use oblikovati_api::wire::featureargs::KIND_REVERSE_SURFACE_UV;
use serde_json::json;

pub(super) const SECTION: &[SectionBlueprint] = &[open_section(
    "reverse_surface_uv",
    "Reverse Surface UV Control",
    &[
        picks(TARGET, "Surface", SelectorKind::Face, 1, Some(1)),
        choice(
            OPERATION,
            "Operation",
            &[OPERATIONS[0].0, OPERATIONS[1].0, OPERATIONS[2].0],
            OPERATIONS[0].0,
        ),
        RESET,
    ],
)];

pub(super) fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let args = json!({
        TARGET: { "referenceKey": input.surfaces(TARGET)?.remove(0) },
        OPERATION: input.choice_as(OPERATION, &OPERATIONS)?,
    });
    Ok(PanelRequest::feature(KIND_REVERSE_SURFACE_UV, args))
}

pub(super) fn show(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some(SurfacingOperation::ReverseUv { change, .. }) = operation(def) else {
        return InitialPanelValues::new();
    };
    let shown = CHANGES.iter().zip(OPERATIONS).find(|(it, _)| *it == change);
    panel_map([
        (TARGET, shown_surfaces(def)),
        (
            OPERATION,
            choice_value(shown.map_or("", |(_, (label, _))| label)),
        ),
    ])
}
