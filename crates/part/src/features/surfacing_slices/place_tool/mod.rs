// SPDX-License-Identifier: GPL-2.0-only
//! Place Tool: move one object so that its points go to other points of the model (#4405).
//! The result is a feature of Move Bodies, and the user edits it in that panel.
mod motion;
mod panel;

use super::{SurfacingSliceConfig, surfacing_slice_spec};
use crate::features::{arg_edit::edit_with_args, spec::prelude::*};
pub(crate) use panel::{
    SHOWN_POINTS, follow_edit, is_shown, prompt, refusal, show_points, store_pivot,
};

pub(crate) const COMMAND: &str = "Surface.PlaceTool";

pub(crate) const SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: COMMAND,
    label: "Place Tool",
    tab: "Surface",
    category: "Modify",
    alias: "PLT",
    primary_word: "PLACETOOL",
    aliases: &[],
    syntax: "PLACETOOL (object)",
    prompt: panel::SELECT_OBJECT,
    options: &[],
    button_style: SMALL_ICON_BUTTON,
    min_picks: 3,
    sections: panel::SECTIONS,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit: |_, _| InitialPanelValues::new(),
    scalars: |_, _| Vec::new(),
    apply_edit: |doc, eval, _, request| edit_with_args(doc, eval, request, &[]),
    panel_request: panel::request,
});

#[cfg(test)]
mod tests;
