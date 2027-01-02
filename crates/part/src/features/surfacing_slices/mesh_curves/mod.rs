// SPDX-License-Identifier: GPL-2.0-only
//! Mesh curves: source curves that go to meshes, lines in which meshes cross, and the borders of
//! meshes. All curves of one feature are one group, and they follow their sources (#4405).
mod panel;
mod report;
mod wire_add;

use super::{SurfacingSliceConfig, surfacing_slice_spec};
use crate::features::{arg_edit::edit_with_args, spec::prelude::*};
pub(crate) use panel::{is_shown, prompt, refusal};
pub(crate) use report::source_lines;
pub(crate) use wire_add::{MESH_CURVE_ARGS, add_mesh_curves};

pub(crate) const COMMAND: &str = "Surface.MeshCurves";

const ALONG: &str = "projectAlong";
const NORMAL: &str = "projectNormal";
const INTERSECT: &str = "intersect";
const BORDERS: &str = "borders";

/// Panel text and API name of each operation.
const OPERATIONS: [(&str, &str); 4] = [
    ("Project Along Vector", ALONG),
    ("Project Normal", NORMAL),
    ("Intersect", INTERSECT),
    ("Borders", BORDERS),
];

pub(crate) const MESH_CURVES_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: COMMAND,
    label: "Mesh Curves",
    tab: "Surface",
    category: "Create",
    alias: "SMCV",
    primary_word: "MESHCURVES",
    aliases: &[],
    syntax: "MESHCURVES (curves) (meshes) [X|Y|Z|View]",
    prompt: "Select meshes to project onto.",
    options: &["X", "Y", "Z", "View"],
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
