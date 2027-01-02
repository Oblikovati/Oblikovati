// SPDX-License-Identifier: GPL-2.0-only
//! Edit Curve: reverse, rebuild, fair, offset, project, or trim a curve, or make one from two curves
//! (#4395, #4405).
//!
//! The API has no kind for it. The new curve follows its sources in each recompute.
mod division_args;
pub(crate) mod fit;
mod panel;
pub(crate) mod rail_gap;
mod rebuild;
mod refit;
mod reshape_args;
mod shown;
mod tangent_args;
mod tool_fields;
mod tool_request;
mod wire_add;

use super::{SurfacingSliceConfig, keep_source::KEEP_ORIGINALS, surfacing_slice_spec};
use crate::{
    feature::surfacing_feature::{CurveEditRecipe, SurfacingFeatureDefinition},
    features::{
        arg_edit::{ScalarArg, edit_with_args, scalar_list},
        spec::prelude::*,
    },
};
pub(crate) use panel::is_shown;
pub(crate) use rebuild::{
    COMMAND as REBUILD_COMMAND, REBUILD_CURVE_SPEC, is_shown as rebuild_shows,
    prompt as rebuild_prompt, title as rebuild_title,
};
pub(crate) use tool_fields::{disabled, prompt, title};
pub(crate) use wire_add::{EDIT_CURVE_ARGS, add_edited_curve};

pub(crate) const COMMAND: &str = "Surface.EditCurve";
pub(crate) const KIND_EDIT_CURVE: &str = "editCurve";

/// The operation with a panel of its own.
const REBUILD: &str = "rebuild";

/// One operation: panel text, API name, and the arguments that it reads.
struct CurveTool {
    label: &'static str,
    name: &'static str,
    args: &'static [&'static str],
}

/// Panel text and API name of the part that a trim keeps.
const KEPT_PARTS: [(&str, &str); 2] = [("Start", "start"), ("End", "end")];

/// Panel text and API name of a direction along a principal axis.
const AXES: [(&str, &str); 3] = [("X", "x"), ("Y", "y"), ("Z", "z")];
/// Panel text and API name of an end of the curve.
const ENDS: [(&str, &str); 2] = [("End", "end"), ("Start", "start")];
/// The two curves whose crossing takes the place of a surface.
const TARGET_CURVES: &str = "targetCurves";
/// The arguments with a list of curves.
const CURVE_LISTS: [&str; 3] = ["moreCurves", "cutters", TARGET_CURVES];
/// The arguments that name more curves, in the order of the references of the feature.
const OTHER_CURVES: [&str; 7] = [
    "cutter",
    "second",
    "rail1",
    "rail2",
    CURVE_LISTS[0],
    CURVE_LISTS[1],
    CURVE_LISTS[2],
];

/// The operation that can also read a curve inside a surface.
const DUPLICATE: &str = "duplicate";

const TOOLS: [CurveTool; 18] = [
    tool("Reverse", "reverse", &["curve", "operation"]),
    tool(
        "Rebuild",
        REBUILD,
        &[
            "curve",
            "operation",
            "degree",
            "spans",
            KEEP_ORIGINALS,
            "rebuildType",
            "tolerance",
            "maxSpans",
            "maxSpansFactor",
            "cvs",
            "smooth",
            "second",
        ],
    ),
    tool(
        "Fair",
        "fair",
        &["curve", "operation", "smoothing", "iterations", "lockEnds"],
    ),
    tool(
        "Offset",
        "offset",
        &["curve", "operation", "plane", "distance", "cutLoops"],
    ),
    tool(
        "Project",
        "project",
        &["curve", "operation", "surface", "plane"],
    ),
    tool(
        "Offset on Surface",
        "offsetOnSurface",
        &["curve", "operation", "surface", "distance"],
    ),
    tool(
        "Trim",
        "trim",
        &[
            "curve",
            "operation",
            "cutter",
            "cutters",
            "plane",
            "keep",
            "keptPieces",
            KEEP_ORIGINALS,
        ],
    ),
    tool(
        "Combine",
        "combine",
        &[
            "curve",
            "operation",
            "second",
            "automaticDirection",
            "direction1",
            "direction2",
        ],
    ),
    tool(
        "Line Tangent",
        "tangentLine",
        &["curve", "operation", "second", "solution"],
    ),
    tool(
        "Add Points",
        "addPoints",
        &["curve", "operation", "points", "end", KEEP_ORIGINALS],
    ),
    tool(
        "Stretch",
        "stretch",
        &[
            "curve",
            "operation",
            "movedEnd",
            "position",
            "fixedEnd",
            KEEP_ORIGINALS,
        ],
    ),
    tool(
        "Section",
        "section",
        &[
            "curve",
            "operation",
            "sectionMode",
            "sliceOutput",
            "criterion",
            "cutters",
            "plane",
            "parameters",
            "count",
            "distance",
            "repeat",
            KEEP_ORIGINALS,
        ],
    ),
    tool("Duplicate", DUPLICATE, &["curve", "operation"]),
    tool(
        "Break at Inflections",
        "breakAtInflections",
        &["curve", "operation", KEEP_ORIGINALS],
    ),
    tool(
        "Break at Crossings",
        "breakAtCrossings",
        &["curve", "operation", "cutters", KEEP_ORIGINALS],
    ),
    tool(
        "Fit",
        "fit",
        &[
            "curve",
            "operation",
            "moreCurves",
            "degree",
            "spans",
            "tolerance",
            KEEP_ORIGINALS,
        ],
    ),
    tool(
        "Transform to Rails",
        "transformToRails",
        &[
            "curve",
            "operation",
            "rail1",
            "rail2",
            "param1",
            "param2",
            "transform",
            KEEP_ORIGINALS,
        ],
    ),
    tool(
        "Project Tangent",
        "projectTangent",
        &[
            "curve",
            "operation",
            "surface",
            TARGET_CURVES,
            "targetUv",
            "end",
            "matchPosition",
            "matchTangent",
            "matchCurvature",
            "tangentAlign",
            "parameter",
            "tangentScale",
            "keepTangentLength",
            "rotation",
            "reverse",
            "region",
            "contactTolerance",
            KEEP_ORIGINALS,
        ],
    ),
];

const fn tool(label: &'static str, name: &'static str, args: &'static [&'static str]) -> CurveTool {
    CurveTool { label, name, args }
}

const SCALARS: [ScalarArg; 1] = [ScalarArg {
    key: "distance",
    label: "Distance",
    unit: "cm",
}];

pub(crate) const EDIT_CURVE_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: COMMAND,
    label: "Edit Curve",
    tab: "Surface",
    category: "Modify",
    alias: "SEC",
    primary_word: "SURFEDITCURVE",
    aliases: &[],
    syntax: "SURFEDITCURVE (curve) [Reverse|Fair|Offset|Project|Trim|Combine|Line Tangent]",
    prompt: "Select a curve and an operation",
    options: &[],
    button_style: SMALL_ICON_BUTTON,
    min_picks: 1,
    sections: panel::SECTIONS,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit: shown::show,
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
    let distance = match recipe {
        Some(CurveEditRecipe::Offset { distance, .. }) => Some(*distance),
        _ => None,
    };
    scalar_list(&SCALARS, [distance])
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
#[cfg(test)]
mod wire_tests;
