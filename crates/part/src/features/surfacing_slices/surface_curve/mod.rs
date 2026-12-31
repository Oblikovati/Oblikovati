// SPDX-License-Identifier: GPL-2.0-only
//! Curve on Surface: a curve through places on a surface, which stays on that surface (#4405).
mod panel;
pub(crate) mod report;
mod unused;
mod wire_add;

use super::{SurfacingSliceConfig, surfacing_slice_spec};
use crate::{
    feature::surfacing_feature::{SurfaceCurvePoints, SurfaceCurveShape, SurfacingOperation},
    features::{arg_edit::edit_with_args, spec::prelude::*},
};
pub(crate) use wire_add::{SURFACE_CURVE_ARGS, add_surface_curve};

const COMMAND: &str = "Surface.CurveOnSurface";

/// Panel text and API name of what the points are.
const MODES: [(&str, &str); 2] = [
    ("Edit Points", "editPoints"),
    ("Control Points", "controlPoints"),
];

pub(crate) const SURFACE_CURVE_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: COMMAND,
    label: "New Curve on Surface",
    tab: "Surface",
    category: "Curves",
    alias: "SCOS",
    primary_word: "CURVEONSURFACE",
    aliases: &["DRAWCOS"],
    syntax: "CURVEONSURFACE (surface) (points)",
    prompt: "Select a surface, then click points on it",
    options: &[],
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

fn curve_shape(def: &PartFeatureDefinition) -> Option<&SurfaceCurveShape> {
    match super::panel_parts::operation(def)? {
        SurfacingOperation::CurveOnSurface { shape, .. } => Some(shape),
        _ => None,
    }
}

const fn mode_name(mode: SurfaceCurvePoints) -> &'static str {
    match mode {
        SurfaceCurvePoints::EditPoints => MODES[0].1,
        SurfaceCurvePoints::ControlPoints => MODES[1].1,
    }
}

#[cfg(test)]
mod tests;
