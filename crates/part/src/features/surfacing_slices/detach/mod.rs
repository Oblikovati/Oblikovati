// SPDX-License-Identifier: GPL-2.0-only
//! Detach: divide a curve or a surface at one parameter into two bodies (#4405).
//! The pieces follow their source in each recompute.
mod panel;
mod wire_add;

use super::{SurfacingSliceConfig, surfacing_slice_spec};
use crate::features::{arg_edit::edit_with_args, spec::prelude::*};
pub(crate) use panel::{disabled, refusal};
pub(crate) use wire_add::{DETACH_ARGS, add_detach};

pub(crate) const KIND_DETACH: &str = "detach";
pub(crate) const COMMAND: &str = "Surface.Detach";
/// A place on the curve, in cm, in place of the parameter.
pub(crate) const AT_POINT: &str = "atPoint";

/// Panel text and API name of the direction in which the parameter of a surface goes.
const DIRECTIONS: [(&str, &str); 2] = [("U", "u"), ("V", "v")];

pub(crate) const DETACH_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: COMMAND,
    label: "Detach",
    tab: "Surface",
    category: "Modify",
    alias: "SDET",
    primary_word: "DETACH",
    aliases: &[],
    syntax: "DETACH (curve or surface) [U|V] [Parameter]",
    prompt: "Select a curve or a surface to divide",
    options: &["U", "V"],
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
