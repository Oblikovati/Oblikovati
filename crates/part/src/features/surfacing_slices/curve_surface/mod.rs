// SPDX-License-Identifier: GPL-2.0-only
//! Rail, Square, and Revolve: surfaces from selected curves (#4395).
//!
//! The API has no kinds for them; the names are those of the previous host.
mod panel;
mod rail_add;
mod rail_options;
mod revolve;
mod revolve_axis;
mod square_options;
mod wire_add;

use super::{SurfacingSliceConfig, panel_parts::operation, surfacing_slice_spec};
use crate::{
    feature::surfacing_feature::SurfacingOperation,
    features::{
        arg_edit::{ScalarArg, edit_with_args, scalar_list},
        spec::prelude::*,
    },
};
pub(crate) use panel::rail_shows;
pub(crate) use rail_add::add_rail;
pub(crate) use revolve::{
    REVOLVE_ARGS, REVOLVE_COMMAND, add_revolve, follow_turn, is_shown as revolve_shows,
};
pub(crate) use square_options::square_shows;
pub(crate) use wire_add::{RAIL_ARGS, SQUARE_ARGS, add_square};

pub(crate) const RAIL_COMMAND: &str = "Surface.Rail";
pub(crate) const SQUARE_COMMAND: &str = "Surface.Square";
pub(crate) const KIND_RAIL: &str = "rail";
pub(crate) const KIND_SQUARE: &str = "square";
pub(crate) const KIND_REVOLVE: &str = "surfaceRevolve";

const CROWN: [ScalarArg; 1] = [ScalarArg {
    key: "crown",
    label: "Crown",
    unit: "cm",
}];
const ANGLE: [ScalarArg; 1] = [ScalarArg {
    key: "angle",
    label: "Angle",
    unit: "deg",
}];

pub(crate) const RAIL_SPEC: PartSliceSpec = surfacing_slice_spec(RAIL_CONFIG);

const RAIL_CONFIG: SurfacingSliceConfig = SurfacingSliceConfig {
    command_id: RAIL_COMMAND,
    label: "Rail Surface",
    tab: "Surface",
    category: "Create",
    alias: "SRL",
    primary_word: "SURFRAIL",
    aliases: &[],
    syntax: "SURFRAIL (generation curves) (rail1) [rail2]",
    prompt: "Select the generation curves, and one or two rails",
    options: &[],
    button_style: SMALL_ICON_BUTTON,
    min_picks: 2,
    sections: panel::RAIL,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit: panel::show_rail,
    scalars,
    apply_edit,
    panel_request: panel::rail_request,
};

pub(crate) const SQUARE_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: SQUARE_COMMAND,
    label: "Square Surface",
    alias: "SSQ",
    primary_word: "SURFSQUARE",
    syntax: "SURFSQUARE (curve) (next) (opposite) (last)",
    prompt: "Select four boundary curves in sequence around the surface",
    min_picks: 4,
    sections: panel::SQUARE,
    hydrate_edit: panel::show_square,
    panel_request: panel::square_request,
    ..RAIL_CONFIG
});

pub(crate) const REVOLVE_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: REVOLVE_COMMAND,
    label: "Revolved Surface",
    alias: "SRV",
    primary_word: "SURFREVOLVE",
    syntax: "SURFREVOLVE (profile) (axis)",
    prompt: "Select a profile curve and an axis",
    sections: revolve::SECTIONS,
    hydrate_edit: revolve::show,
    panel_request: revolve::request,
    ..RAIL_CONFIG
});

fn scalars(def: &PartFeatureDefinition, _: &ParameterSheet) -> Vec<FeatureScalar> {
    match operation(def) {
        Some(SurfacingOperation::Rail { crown, .. } | SurfacingOperation::Square { crown, .. }) => {
            scalar_list(&CROWN, [Some(*crown)])
        }
        Some(SurfacingOperation::Revolve { angle_rad, .. }) => {
            scalar_list(&ANGLE, [Some(angle_rad.to_degrees())])
        }
        _ => Vec::new(),
    }
}

fn apply_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    request: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let numbers = match operation(def) {
        Some(SurfacingOperation::Revolve { .. }) => &ANGLE,
        _ => &CROWN,
    };
    edit_with_args(doc, eval, request, numbers)
}
