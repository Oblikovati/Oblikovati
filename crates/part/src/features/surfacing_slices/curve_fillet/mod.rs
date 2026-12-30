// SPDX-License-Identifier: GPL-2.0-only
//! Curve Fillet: a round between two curves, which can also trim both of them (#4405).
//! The round follows the two curves in each recompute.
mod panel;
mod wire_add;

use super::{SurfacingSliceConfig, surfacing_slice_spec};
use crate::{
    feature::surfacing_feature::{CurveEditRecipe, SurfacingFeatureDefinition},
    features::{
        arg_edit::{ScalarArg, edit_with_args, scalar_list},
        spec::prelude::*,
    },
};
pub(crate) use panel::disabled;
pub(crate) use wire_add::{CURVE_FILLET_ARGS, add_curve_fillet};

pub(crate) const KIND_CURVE_FILLET: &str = "curveFillet";
pub(crate) const COMMAND: &str = "Surface.CurveFillet";

/// Panel text and API name of the shape of the round.
const SECTIONS: [(&str, &str); 2] = [("G1 Tangent", "tangent"), ("G1 Circular", "circular")];

/// Panel text and API name of what gives the plane of the round, in the order of [`NORMALS`].
const PLANES: [(&str, &str); 4] = [
    ("Automatic", "automatic"),
    ("X", "x"),
    ("Y", "y"),
    ("Z", "z"),
];
const NORMALS: [Option<[f64; 3]>; 4] = [
    None,
    Some([1.0, 0.0, 0.0]),
    Some([0.0, 1.0, 0.0]),
    Some([0.0, 0.0, 1.0]),
];

/// Panel text and API name of what the feature does with the two curves.
const TRIMS: [(&str, &str); 2] = [("Off", "off"), ("Both Curves", "both")];

const SCALARS: [ScalarArg; 1] = [ScalarArg {
    key: "radius",
    label: "Radius",
    unit: "cm",
}];

pub(crate) const CURVE_FILLET_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: COMMAND,
    label: "Curve Fillet",
    tab: "Surface",
    category: "Modify",
    alias: "SCFI",
    primary_word: "CURVEFILLET",
    aliases: &[],
    syntax: "CURVEFILLET (curve) (curve) [Radius]",
    prompt: "Select curve on the fillet side.",
    options: &[],
    button_style: SMALL_ICON_BUTTON,
    min_picks: 2,
    sections: panel::SECTION,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit: panel::show,
    scalars,
    apply_edit: |doc, eval, _, request| edit_with_args(doc, eval, request, &SCALARS),
    panel_request: panel::request,
});

fn scalars(def: &PartFeatureDefinition, _: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Surfacing(round) = def else {
        return Vec::new();
    };
    scalar_list(&SCALARS, [radius(round)])
}

fn radius(round: &SurfacingFeatureDefinition) -> Option<f64> {
    match round.curve_edit_recipe() {
        Some(CurveEditRecipe::Fillet { radius, .. }) => Some(*radius),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
