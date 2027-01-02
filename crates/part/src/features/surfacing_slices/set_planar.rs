// SPDX-License-Identifier: GPL-2.0-only
//! Set Planar: a flat surface inside closed curves. It makes a boundary patch that permits only a
//! planar boundary, and the panel of Boundary Patch changes it (#4405).
use super::{
    SurfacingSliceConfig,
    boundary_panel::{CHAIN, EDGES, REQUIRE_PLANAR, edge_arguments},
    edits::{boundary_patch_edit, boundary_patch_scalars},
    panel_parts::{RESET, toggle},
    primary_values::hydrate_boundary,
    surfacing_slice_spec,
};
use crate::features::{
    panel_input::{PanelInput, PanelRequest},
    spec::{open_section, prelude::*},
};
use oblikovati_api::wire::featureargs::KIND_BOUNDARY_PATCH;
use serde_json::json;

const FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: EDGES,
        label: "Curves",
        kind: SelectorKind::AnyEntity,
        min_count: 1,
        max_count: None,
    },
    toggle(CHAIN, "Chain Select", true),
    RESET,
];

pub(crate) const SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Surface.SetPlanar",
    label: "Set Planar",
    tab: "Surface",
    category: "Create",
    alias: "SPLN",
    primary_word: "SETPLANAR",
    aliases: &[],
    syntax: "SETPLANAR (curves)",
    prompt: "Select/Drag-select curve(s).",
    options: &[],
    button_style: SMALL_ICON_BUTTON,
    min_picks: 1,
    sections: &[open_section("set_planar", "Planar Surface Options", FIELDS)],
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit: hydrate_boundary,
    scalars: boundary_patch_scalars,
    apply_edit: boundary_patch_edit,
    panel_request: request,
});

fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let mut args = edge_arguments(input)?;
    args[REQUIRE_PLANAR] = json!(true);
    Ok(PanelRequest::feature(KIND_BOUNDARY_PATCH, args))
}

#[cfg(test)]
#[path = "set_planar_tests.rs"]
mod tests;
