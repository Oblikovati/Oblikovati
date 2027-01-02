// SPDX-License-Identifier: GPL-2.0-only
//! The subdivision tools: one panel and one kind of feature for all tools that change the cages of
//! subdivision bodies (#4405).
mod align_args;
mod panel;
mod request;
mod show;
mod show_targets;
mod table;
mod target_fields;
mod tool_args;
mod wire_add;

use super::{SurfacingSliceConfig, surfacing_slice_spec};
use crate::features::{arg_edit::edit_with_args, spec::prelude::*};
pub(crate) use table::{disabled, fit_panel, is_shown, prompt};
pub(crate) use wire_add::{ARGS, add};

pub(crate) const COMMAND: &str = "Surface.EditSubdiv";
pub(crate) const KIND: &str = "editSubdiv";

pub(crate) const SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: COMMAND,
    label: "Edit Subdiv",
    tab: "Surface",
    category: "Modify",
    alias: "SES",
    primary_word: "SURFEDITSUBDIV",
    aliases: &[],
    syntax: "SURFEDITSUBDIV (edges, faces, vertices, or bodies) [tool]",
    prompt: "Select the edges to bevel.",
    options: &[],
    button_style: SMALL_ICON_BUTTON,
    min_picks: 1,
    sections: panel::SECTIONS,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit: show::show,
    scalars: |_, _| Vec::new(),
    apply_edit: |doc, eval, _, request| edit_with_args(doc, eval, request, &[]),
    panel_request: request::request,
});

#[cfg(test)]
mod tests;
