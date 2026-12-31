// SPDX-License-Identifier: GPL-2.0-only
//! Symmetric Fillet: a fillet between two surfaces that starts at a curve on the first one (#4405).
//! It makes the operation of Surface Fillet; only the contact line gives its size.
mod contact_input;
mod panel;
mod wire_add;

use super::{SurfacingSliceConfig, panel_parts::operation, surfacing_slice_spec};
use crate::{
    feature::surfacing_feature::SurfacingOperation,
    features::{
        arg_edit::{ScalarArg, edit_with_args, scalar_list},
        spec::prelude::*,
    },
    surfacing::fillets_blends::{SurfaceFilletMode, SurfaceFilletSpec},
};
pub(in crate::features::surfacing_slices) use contact_input::bounds_a_face;
pub(in crate::features) use contact_input::refused_pick;
pub(in crate::features::surfacing_slices) use contact_input::{curve_edges, free_curves};
pub(crate) use panel::{disabled, is_shown};
pub(crate) use wire_add::{SYMMETRIC_FILLET_ARGS, add_symmetric_fillet};

pub(crate) const COMMAND: &str = "Surface.SymmetricFillet";
/// The panel field and the argument of the contact line.
pub(crate) const CONTACT_CURVES: &str = "contactCurves";

/// Panel text and API name; the first value is the default of the API.
const SECTIONS: [(&str, &str); 4] = [
    ("G1 Circular", "circular"),
    ("G1 Tangent", "g1Tangent"),
    ("G2 Curvature", "g2Curvature"),
    ("G3 Curvature", "g3"),
];
const MODES: [SurfaceFilletMode; 4] = [
    SurfaceFilletMode::Circular,
    SurfaceFilletMode::G1Tangent,
    SurfaceFilletMode::G2Curvature,
    SurfaceFilletMode::G3Curvature,
];
const SIDES: [(&str, &str); 3] = [
    ("Both Sides", "both"),
    ("Side 1", "side1"),
    ("Side 2", "side2"),
];
const TRIMS: [(&str, &str); 3] = [
    ("Automatic", "auto"),
    ("Off", "off"),
    ("Curves on Surface", "curvesOnSurface"),
];
const FLOWS: [(&str, &str); 2] = [("Default", "free"), ("Edge align", "edgeAlign")];

const SCALARS: [ScalarArg; 1] = [ScalarArg {
    key: "formFactor",
    label: "Form Factor",
    unit: "ul",
}];

pub(crate) const SYMMETRIC_FILLET_SPEC: PartSliceSpec =
    surfacing_slice_spec(SurfacingSliceConfig {
        command_id: COMMAND,
        label: "Symmetric Fillet",
        tab: "Surface",
        category: "Blend & Fillet",
        alias: "SYF",
        primary_word: "SYMMETRICFILLET",
        aliases: &[],
        syntax: "SYMMETRICFILLET (curve on surface) (surface)",
        prompt: "Select surface curves on first set of surfaces, then click Accept.",
        options: &[],
        button_style: SMALL_ICON_BUTTON,
        min_picks: 2,
        sections: panel::SECTION,
        primary_quantity_id: None,
        require_positive_primary: false,
        hydrate_edit: panel::show,
        scalars: |def, _| scalar_list(&SCALARS, [fillet(def).map(|spec| spec.form_factor)]),
        apply_edit: |doc, eval, _, request| edit_with_args(doc, eval, request, &SCALARS),
        panel_request: panel::request,
    });

fn fillet(def: &PartFeatureDefinition) -> Option<&SurfaceFilletSpec> {
    match operation(def)? {
        SurfacingOperation::SurfaceFillet { spec } => Some(spec),
        _ => None,
    }
}

/// The place of `value` in `all`, which has the order of one of the tables above.
fn place<T: PartialEq>(all: &[T], value: &T) -> usize {
    all.iter().position(|it| it == value).unwrap_or_default()
}

#[cfg(test)]
mod tests;
