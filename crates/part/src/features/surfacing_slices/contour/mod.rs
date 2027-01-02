// SPDX-License-Identifier: GPL-2.0-only
//! Contour: the section curves of surfaces at parallel planes, as one feature (#4405).
//! The curves follow the surfaces, the plane, and the sizes in each recompute.
mod panel;
pub(crate) mod report;
mod wire_add;

use super::{SurfacingSliceConfig, surfacing_slice_spec};
use crate::{
    feature::surfacing_feature::{SectionPlanes, SurfacingOperation},
    features::{
        arg_edit::{ScalarArg, edit_with_args, scalar_list},
        spec::prelude::*,
    },
};
pub(crate) use panel::{is_shown, refusal};
pub(crate) use wire_add::{CONTOUR_ARGS, add_contour};
pub(super) use wire_add::{plane_source, planes_of_request};

pub(crate) const COMMAND: &str = "Surface.Contour";

const STEP: &str = "stepSize";
const RANGE: [&str; 2] = ["rangeStart", "rangeEnd"];

const SCALARS: [ScalarArg; 3] = [
    ScalarArg {
        key: STEP,
        label: "Step Size",
        unit: "cm",
    },
    ScalarArg {
        key: RANGE[0],
        label: "Range Start",
        unit: "cm",
    },
    ScalarArg {
        key: RANGE[1],
        label: "Range End",
        unit: "cm",
    },
];

pub(crate) const CONTOUR_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: COMMAND,
    label: "Contour",
    tab: "Surface",
    category: "Curves",
    alias: "SCON",
    primary_word: "CONTOUR",
    aliases: &["CONTOURSECTIONS"],
    syntax: "CONTOUR (surfaces) [X|Y|Z|Vector|Plane] [Step Size]",
    prompt: "Select surfaces to cut with parallel planes",
    options: &["X", "Y", "Z", "Vector", "Plane"],
    button_style: SMALL_ICON_BUTTON,
    min_picks: 1,
    sections: panel::SECTIONS,
    primary_quantity_id: Some(STEP),
    require_positive_primary: true,
    hydrate_edit: panel::show,
    scalars,
    apply_edit: |doc, eval, _, request| edit_with_args(doc, eval, request, &SCALARS),
    panel_request: panel::request,
});

fn scalars(def: &PartFeatureDefinition, _: &ParameterSheet) -> Vec<FeatureScalar> {
    let Some(planes) = section_planes(def) else {
        return Vec::new();
    };
    let [start, end] = [0, 1].map(|end| planes.range.map(|range| range[end]));
    scalar_list(&SCALARS, [Some(planes.step), start, end])
}

fn section_planes(def: &PartFeatureDefinition) -> Option<&SectionPlanes> {
    match super::panel_parts::operation(def)? {
        SurfacingOperation::ContourSections { planes, .. } => Some(planes),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
