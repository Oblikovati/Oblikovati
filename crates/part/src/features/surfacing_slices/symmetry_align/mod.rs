// SPDX-License-Identifier: GPL-2.0-only
//! Symmetry Plane Align: make a surface or a free curve continue in its image at a symmetry plane
//! (#4405).
mod curve_target;
mod panel;
mod wire_add;

use super::{SurfacingSliceConfig, surfacing_slice_spec};
use crate::{
    features::{arg_edit::edit_with_args, spec::prelude::*},
    surfacing::symmetry::SurfaceBoundaryEdge,
};
pub(super) use curve_target::end_name;
pub(crate) use panel::{is_shown, refusal};
pub(super) use wire_add::symmetry_plane;
pub(crate) use wire_add::{SYMMETRY_ALIGN_ARGS, add_symmetry_align};

/// The arguments, which are also the panel fields.
const TARGET: &str = "target";
/// The panel has a field for each type of target.
const CURVE: &str = "curve";
const EDGE: &str = "edgeKey";
const CURVE_END: &str = "curveEnd";
const PLANE: &str = "planeRef";
const CONTINUITY: &str = "continuity";
const PROJECT: &str = "projectForPosition";
const SCALE: &str = "tangentScale";

/// The panel text for the side that is nearest to the plane.
const NEAREST: &str = "Nearest";
/// Panel text and API name.
const EDGES: [(&str, &str); 4] = [
    ("UMin", "uMin"),
    ("UMax", "uMax"),
    ("VMin", "vMin"),
    ("VMax", "vMax"),
];

/// Panel text and API name of the ends of a curve.
const ENDS: [(&str, &str); 2] = [("Start", "start"), ("End", "end")];

/// The API name of a side.
pub(super) const fn edge_name(edge: SurfaceBoundaryEdge) -> &'static str {
    match edge {
        SurfaceBoundaryEdge::UMin => EDGES[0].1,
        SurfaceBoundaryEdge::UMax => EDGES[1].1,
        SurfaceBoundaryEdge::VMin => EDGES[2].1,
        SurfaceBoundaryEdge::VMax => EDGES[3].1,
    }
}

pub(crate) const COMMAND: &str = "Surface.SymmetryPlaneAlign";

pub(crate) const SYMMETRY_ALIGN_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: COMMAND,
    label: "Symmetry Plane Align",
    tab: "Surface",
    category: "Modify",
    alias: "SYPA",
    primary_word: "SYMMETRYPLANEALIGN",
    aliases: &[],
    syntax: "SYMMETRYPLANEALIGN (surface or curve)",
    prompt: "Select a surface or a curve near the symmetry plane",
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
