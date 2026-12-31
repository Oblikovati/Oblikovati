// SPDX-License-Identifier: GPL-2.0-only
//! Reverse Surface UV: reverse or exchange the U and V directions of a surface (#4405). The shape,
//! the trims, and the names of the edges stay.
mod panel;
mod wire_add;

use super::{SurfacingSliceConfig, surfacing_slice_spec};
use crate::{
    features::{arg_edit::edit_with_args, spec::prelude::*},
    surfacing::uv_directions::UvChange,
};
pub(crate) use wire_add::{REVERSE_UV_ARGS, add_reverse_uv};

/// Panel text and API name.
const OPERATIONS: [(&str, &str); 3] = [
    ("Reverse U", "reverseU"),
    ("Reverse V", "reverseV"),
    ("Swap UV", "swapUv"),
];
const CHANGES: [UvChange; 3] = [UvChange::ReverseU, UvChange::ReverseV, UvChange::SwapUv];
/// The panel field and the argument of the surface, and of the change.
const TARGET: &str = "target";
const OPERATION: &str = "operation";

pub(crate) const REVERSE_UV_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Surface.ReverseUv",
    label: "Reverse Surface UV",
    tab: "Surface",
    category: "Modify",
    alias: "RVUV",
    primary_word: "REVERSEUV",
    aliases: &[],
    syntax: "REVERSEUV (surface)",
    prompt: "Select a surface to change its U and V directions",
    options: &[],
    button_style: SMALL_ICON_BUTTON,
    min_picks: 1,
    sections: panel::SECTION,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit: panel::show,
    scalars: |_, _| Vec::new(),
    apply_edit: |doc, eval, _, request| edit_with_args(doc, eval, request, &[]),
    panel_request: panel::request,
});

#[cfg(test)]
mod tests;
