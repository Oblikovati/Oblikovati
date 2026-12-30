// SPDX-License-Identifier: GPL-2.0-only
//! Subdiv Revolve: a subdivision body that a profile curve makes when it turns about a principal
//! axis (#4405). The body follows its profile in each recompute.
mod panel;
mod wire_add;

use super::{SurfacingSliceConfig, surfacing_slice_spec};
use crate::{
    feature::surfacing_feature::{CageRevolve, CurveEditRecipe},
    features::{
        arg_edit::{ScalarArg, edit_with_args, scalar_list},
        spec::prelude::*,
    },
};
pub(crate) use wire_add::{SUBDIV_REVOLVE_ARGS, add_revolved_cage};

pub(crate) const KIND_SUBDIV_REVOLVE: &str = "subdivRevolve";

/// Panel text and API name of the axes, in the order of [`DIRECTIONS`].
const AXES: [(&str, &str); 3] = [("X", "x"), ("Y", "y"), ("Z", "z")];
const DIRECTIONS: [[f64; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
const RADIAL_SEGMENTS: usize = 8;
const PROFILE_SEGMENTS: usize = 6;

const ANGLES: [ScalarArg; 2] = [
    ScalarArg {
        key: "sweepStart",
        label: "Sweep Start",
        unit: "deg",
    },
    ScalarArg {
        key: "sweepEnd",
        label: "Sweep End",
        unit: "deg",
    },
];

pub(crate) const SUBDIV_REVOLVE_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Freeform.Revolve",
    label: "Subdiv Revolve",
    tab: "Freeform",
    category: "Create",
    alias: "SDRV",
    primary_word: "SUBDIVREVOLVE",
    aliases: &[],
    syntax: "SUBDIVREVOLVE (curve) [X|Y|Z]",
    prompt: "Select a profile curve to turn about an axis",
    options: &["X", "Y", "Z"],
    button_style: SMALL_ICON_BUTTON,
    min_picks: 1,
    sections: panel::SECTIONS,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit: panel::show,
    scalars,
    apply_edit: |doc, eval, _, request| edit_with_args(doc, eval, request, &ANGLES),
    panel_request: panel::request,
});

fn revolve_of(def: &PartFeatureDefinition) -> Option<&CageRevolve> {
    let PartFeatureDefinition::Surfacing(cage) = def else {
        return None;
    };
    match cage.curve_edit_recipe()? {
        CurveEditRecipe::CageRevolve { revolve } => Some(revolve),
        _ => None,
    }
}

fn scalars(def: &PartFeatureDefinition, _: &ParameterSheet) -> Vec<FeatureScalar> {
    let sweep = revolve_of(def).map(|revolve| revolve.sweep_rad.map(f64::to_degrees));
    scalar_list(&ANGLES, [0, 1].map(|end| sweep.map(|sweep| sweep[end])))
}

#[cfg(test)]
mod tests;
