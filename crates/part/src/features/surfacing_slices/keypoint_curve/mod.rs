// SPDX-License-Identifier: GPL-2.0-only
//! Keypoint Curve: lines, an arc, a chain of both, a circle, or an ellipse from points in space
//! (#4395, #4405).
//!
//! The API has no kind for it.
mod arc_modes;
mod chain;
mod drag;
mod form_fields;
mod line_at_angle;
mod panel;
mod rectangle;
mod typed;
mod wire_add;

use super::{SurfacingSliceConfig, surfacing_slice_spec};
use crate::{
    feature::surfacing_feature::{CurveEditRecipe, KeypointShape},
    features::{
        arg_edit::{ScalarArg, edit_with_args, scalar_list},
        spec::prelude::*,
    },
};
pub(crate) use form_fields::{disabled, show_used_spans};
pub(crate) use panel::{is_shown, modes_note};
pub(crate) use typed::{number_field, take_word};
pub(crate) use wire_add::{KEYPOINT_CURVE_ARGS, add_keypoint_curve};

pub(crate) const COMMAND: &str = "Surface.KeypointCurve";
pub(crate) const KIND_KEYPOINT_CURVE: &str = "keypointCurve";

/// Panel text and API name of each shape.
const SHAPES: &[(&str, &str)] = &[
    ("Line", "line"),
    ("Arc", "arc"),
    ("Circle", "circle"),
    ("Ellipse", "ellipse"),
    (LINE_ARC, "lineArc"),
    (RECTANGLE, "rectangle"),
];
/// How the tool makes an arc. Panel text and the name for the request.
const ARC_MODES: [(&str, &str); 4] = [
    ("Arc (three point)", "threePoint"),
    ("Arc (two point)", "twoPoint"),
    ("Arc Tangent to Curve", "tangent"),
    ("Concentric Arc", "concentric"),
];
/// Four lines, thus no feature has it.
const RECTANGLE: &str = "Rectangle";
/// This shape makes one feature for each part, thus no feature has it.
const LINE_ARC: &str = "Line-arc";
/// How the tool makes lines. Panel text and the name in the request.
const LINE_MODES: [(&str, &str); 4] = [
    ("Line", "line"),
    ("Polyline", "polyline"),
    ("Parallel Line", "parallel"),
    ("Line at Angle", LINE_AT_ANGLE),
];
const LINE_AT_ANGLE: &str = "lineAtAngle";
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
    syntax: "SURFKEYPOINT [Line|Arc|Line-arc|Circle|Ellipse|Rectangle] (points)",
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
        CurveEditRecipe::Keypoint { shape, .. } => Some(*shape),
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
