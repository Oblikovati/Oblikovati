// SPDX-License-Identifier: GPL-2.0-only
//! Curve Planarize: make a curve flat in the nearest plane, or in a plane that the user gives
//! (#4405). The flat curve follows its source in each recompute.
mod panel;
mod stored_plane;
mod wire_add;

use super::{SurfacingSliceConfig, surfacing_slice_spec};
use crate::features::{arg_edit::edit_with_args, spec::prelude::*};
pub(crate) use panel::{disabled, is_shown, refusal};
pub(crate) use wire_add::{PLANARIZE_ARGS, add_flat_curve};

pub(crate) const KIND_PLANARIZE: &str = "planarizeCurve";
pub(crate) const COMMAND: &str = "Surface.PlanarizeCurve";

/// Panel text and API name of what gives the plane.
const PROJECTIONS: [(&str, &str); 4] = [
    ("Best", "best"),
    ("Axis", "axis"),
    ("User Defined Plane", "plane"),
    ("View", "view"),
];

/// Panel text and API name of the principal planes, in the order of [`NORMALS`].
const PRINCIPAL_PLANES: [(&str, &str); 3] = [("XY", "xy"), ("YZ", "yz"), ("XZ", "xz")];
const NORMALS: [[f64; 3]; 3] = [[0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];

pub(crate) const PLANARIZE_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: COMMAND,
    label: "Curve Planarize",
    tab: "Surface",
    category: "Modify",
    alias: "SCPL",
    primary_word: "PLANARIZECURVE",
    aliases: &["PLANARIZE"],
    syntax: "PLANARIZECURVE (curve) [Best|Axis|View]",
    prompt: "Select a curve to make flat",
    options: &["Best", "Axis", "View"],
    button_style: SMALL_ICON_BUTTON,
    min_picks: 1,
    sections: panel::SECTIONS,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit: panel::show,
    scalars: |_, _| Vec::new(),
    apply_edit: |doc, eval, _, request| edit_with_args(doc, eval, request, &[]),
    panel_request: panel::request,
});

#[cfg(test)]
mod tests;
