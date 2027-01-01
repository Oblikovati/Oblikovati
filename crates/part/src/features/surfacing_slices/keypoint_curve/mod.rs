// SPDX-License-Identifier: GPL-2.0-only
//! Keypoint Curve: a line, an arc, a circle, or an ellipse from points in space (#4395).
//!
//! The API has no kind for it.
mod drag;
mod panel;
mod wire_add;

use super::{SurfacingSliceConfig, surfacing_slice_spec};
use crate::{
    feature::surfacing_feature::{CurveEditRecipe, KeypointShape},
    features::{
        arg_edit::{ScalarArg, edit_with_args, scalar_list},
        spec::prelude::*,
    },
};
pub(crate) use panel::is_shown;
pub(crate) use wire_add::{KEYPOINT_CURVE_ARGS, add_keypoint_curve};

pub(crate) const COMMAND: &str = "Surface.KeypointCurve";
pub(crate) const KIND_KEYPOINT_CURVE: &str = "keypointCurve";

/// Panel text and API name of each shape.
const SHAPES: &[(&str, &str)] = &[
    ("Line", "line"),
    ("Arc", "arc"),
    ("Circle", "circle"),
    ("Ellipse", "ellipse"),
];
/// Panel text and API name of what the two points of an ellipse are.
const DEFINITIONS: [(&str, &str); 2] = [
    ("Center And End Point", "centerAndEnd"),
    ("Axis Endpoints", "axisEndpoints"),
];

const SCALARS: [ScalarArg; 2] = [
    ScalarArg {
        key: "radius",
        label: "Radius",
        unit: "cm",
    },
    ScalarArg {
        key: "sweep",
        label: "Sweep",
        unit: "deg",
    },
];

pub(crate) const KEYPOINT_CURVE_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: COMMAND,
    label: "Keypoint Curve",
    tab: "Surface",
    category: "Create",
    alias: "SKC",
    primary_word: "SURFKEYPOINT",
    aliases: &[],
    syntax: "SURFKEYPOINT [Line|Arc|Circle|Ellipse] (points)",
    prompt: "Select the points of the curve",
    options: &[],
    button_style: SMALL_ICON_BUTTON,
    min_picks: 1,
    sections: panel::SECTIONS,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit: panel::show,
    scalars,
    apply_edit,
    panel_request: panel::request,
});

fn keypoint_shape(def: &PartFeatureDefinition) -> Option<KeypointShape> {
    let PartFeatureDefinition::Surfacing(surface) = def else {
        return None;
    };
    match surface.curve_edit_recipe()? {
        CurveEditRecipe::Keypoint { shape } => Some(*shape),
        _ => None,
    }
}

fn scalars(def: &PartFeatureDefinition, _: &ParameterSheet) -> Vec<FeatureScalar> {
    let values = match keypoint_shape(def) {
        Some(KeypointShape::Circle { radius, .. }) => [Some(radius), None],
        Some(KeypointShape::Ellipse { sweep, .. }) => [None, Some(sweep)],
        _ => [None, None],
    };
    scalar_list(&SCALARS, values)
}

fn apply_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    _: &PartFeatureDefinition,
    request: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    edit_with_args(doc, eval, request, &SCALARS)
}

#[cfg(test)]
mod tests;
