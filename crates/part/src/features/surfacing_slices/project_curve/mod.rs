// SPDX-License-Identifier: GPL-2.0-only
//! Project: put a curve on surfaces or on a subdivision body, along a vector or along the normals
//! of the surfaces (#4405). The result follows the curve, the target, and the selected axis.
mod panel;
mod vector_lines;
mod wire_add;

use super::{SurfacingSliceConfig, surfacing_slice_spec};
use crate::features::{arg_edit::edit_with_args, spec::prelude::*};
pub(crate) use panel::{disabled, is_shown, refusal, take_word};
pub(crate) use vector_lines::vector_lines;
pub(crate) use wire_add::{PROJECT_CURVE_ARGS, add_projected_curves};

pub(crate) const KIND_PROJECT_CURVE: &str = "projectCurve";
pub(crate) const COMMAND: &str = "Surface.ProjectCos";

/// Panel text and API name of what the tool makes.
const OUTPUTS: [(&str, &str); 2] = [
    ("Curves On Surfaces", "curvesOnSurfaces"),
    ("Curves", "curves"),
];

/// Panel text and API name of what gives the direction.
const VECTORS: [(&str, &str); 6] = [
    ("X", "x"),
    ("Y", "y"),
    ("Z", "z"),
    ("View", "view"),
    ("Picked", "picked"),
    ("Normal", "normal"),
];

const CURVE: &str = "curve";
const SURFACE: &str = "surface";
const CREATE: &str = "create";
const VECTOR_OPTIONS: &str = "vectorOptions";
const VIEW_DIRECTION: &str = "viewDirection";
const VECTOR: &str = "vector";
const LIMIT: &str = "limitProjection";
const POSITIVE: &str = "positiveDistance";
const NEGATIVE: &str = "negativeDistance";

pub(crate) const PROJECT_CURVE_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: COMMAND,
    label: "Project",
    tab: "Surface",
    category: "Create",
    alias: "SCPJ",
    primary_word: "PROJECTCOS",
    aliases: &["COS"],
    syntax: "PROJECTCOS (curve) (surface) [X|Y|Z|View|Normal]",
    prompt: "Select a curve. Select surface(s) or projection vector. Enter X, Y or Z for axis.",
    options: &["X", "Y", "Z", "View", "Normal"],
    button_style: SMALL_ICON_BUTTON,
    min_picks: 2,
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
