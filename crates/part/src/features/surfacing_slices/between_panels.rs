// SPDX-License-Identifier: GPL-2.0-only
//! The panels of the offset and bridge surfaces as API arguments (#4308).
use super::panel_parts::{continuity, operation, shown_continuity, shown_surfaces, surfaces};
use crate::{
    feature::surfacing_feature::SurfacingOperation,
    features::{
        panel_input::{PanelInput, PanelRequest},
        spec::prelude::*,
    },
};
use oblikovati_api::wire::featureargs::{KIND_BRIDGE_SURFACE, KIND_SURFACE_OFFSET};
use serde_json::json;

pub(super) const BRIDGE_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "bridge_surface",
    title: "Bridge Surface",
    collapsed: false,
    fields: &[
        surfaces("Surfaces", 2, 2),
        continuity("continuityA", "Continuity A", "G2"),
        continuity("continuityB", "Continuity B", "G2"),
    ],
}];

pub(super) const OFFSET_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "surface_offset",
    title: "Surface Offset",
    collapsed: false,
    fields: &[
        surfaces("Surface", 1, 1),
        FieldBlueprint::Quantity {
            id: "distance",
            label: "Distance",
            dimension: Dimension::Length,
            default_expr: "1.0 cm",
        },
    ],
}];

pub(super) fn bridge_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let args = json!({
        "surfaceKeys": input.surfaces("surfaces")?,
        "continuityA": input.choice("continuityA")?.to_lowercase(),
        "continuityB": input.choice("continuityB")?.to_lowercase(),
    });
    Ok(PanelRequest::feature(KIND_BRIDGE_SURFACE, args))
}

pub(super) fn offset_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let args = json!({
        "surfaceKeys": input.surfaces("surfaces")?,
        "distance": input.expression("distance")?,
    });
    Ok(PanelRequest::feature(KIND_SURFACE_OFFSET, args))
}

pub(super) fn hydrate_bridge(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some(SurfacingOperation::FreeformBlend { spec }) = operation(def) else {
        return InitialPanelValues::new();
    };
    panel_map([
        ("surfaces", shown_surfaces(def)),
        ("continuityA", shown_continuity(spec.continuity_a)),
        ("continuityB", shown_continuity(spec.continuity_b)),
    ])
}

pub(super) fn hydrate_offset(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some(SurfacingOperation::SurfaceOffset { distance, .. }) = operation(def) else {
        return InitialPanelValues::new();
    };
    panel_map([
        ("surfaces", shown_surfaces(def)),
        ("distance", expr_val(*distance, "cm")),
    ])
}
