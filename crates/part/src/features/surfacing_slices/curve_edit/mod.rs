// SPDX-License-Identifier: GPL-2.0-only
//! Edit Curve: reverse, rebuild, fair, planarize, offset, fillet, or project a curve (#4395).
//!
//! The API has no kind for it. The new curve follows its sources in each recompute.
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
pub(crate) use wire_add::{EDIT_CURVE_ARGS, add_edited_curve};

pub(crate) const KIND_EDIT_CURVE: &str = "editCurve";

/// One operation: panel text, API name, and the arguments that it reads.
struct CurveTool {
    label: &'static str,
    name: &'static str,
    args: &'static [&'static str],
}

const TOOLS: [CurveTool; 7] = [
    tool("Reverse", "reverse", &["curve", "operation"]),
    tool(
        "Rebuild",
        "rebuild",
        &["curve", "operation", "degree", "spans"],
    ),
    tool(
        "Fair",
        "fair",
        &["curve", "operation", "smoothing", "iterations", "lockEnds"],
    ),
    tool("Planarize", "planarize", &["curve", "operation", "plane"]),
    tool(
        "Offset",
        "offset",
        &["curve", "operation", "plane", "distance"],
    ),
    tool(
        "Fillet",
        "fillet",
        &["curve", "operation", "second", "radius"],
    ),
    tool(
        "Project",
        "project",
        &["curve", "operation", "surface", "plane"],
    ),
];

const fn tool(label: &'static str, name: &'static str, args: &'static [&'static str]) -> CurveTool {
    CurveTool { label, name, args }
}

const SCALARS: [ScalarArg; 2] = [
    ScalarArg {
        key: "distance",
        label: "Distance",
        unit: "cm",
    },
    ScalarArg {
        key: "radius",
        label: "Radius",
        unit: "cm",
    },
];

pub(crate) const EDIT_CURVE_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Surface.EditCurve",
    label: "Edit Curve",
    tab: "Surface",
    category: "Modify",
    alias: "SEC",
    primary_word: "SURFEDITCURVE",
    aliases: &[],
    syntax: "SURFEDITCURVE (curve) [Reverse|Rebuild|Fair|Planarize|Offset|Fillet|Project]",
    prompt: "Select a curve and an operation",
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

fn edited_curve(def: &PartFeatureDefinition) -> Option<&SurfacingFeatureDefinition> {
    match def {
        PartFeatureDefinition::Surfacing(surface) => Some(surface),
        _ => None,
    }
}

fn scalars(def: &PartFeatureDefinition, _: &ParameterSheet) -> Vec<FeatureScalar> {
    let recipe = edited_curve(def).and_then(SurfacingFeatureDefinition::curve_edit_recipe);
    let values = match recipe {
        Some(CurveEditRecipe::Offset { distance }) => [Some(*distance), None],
        Some(CurveEditRecipe::Fillet { radius }) => [None, Some(*radius)],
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
