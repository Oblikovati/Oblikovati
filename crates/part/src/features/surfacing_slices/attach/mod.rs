// SPDX-License-Identifier: GPL-2.0-only
//! Attach: join two curves at their ends or two surfaces along their edges (#4405).
//! The result follows both sources in each recompute.
mod panel;
mod wire_add;

use super::{SurfacingSliceConfig, surfacing_slice_spec};
use crate::features::{
    arg_edit::{ScalarArg, edit_with_args, scalar_list},
    spec::prelude::*,
};
pub(crate) use panel::{disabled, refusal, smoothness_note};
pub(crate) use wire_add::{ATTACH_ARGS, add_attach};

pub(crate) const KIND_ATTACH: &str = "attach";
pub(crate) const COMMAND: &str = "Surface.Attach";

/// Panel text and API name of the shape of the joint.
const TYPES: [(&str, &str); 2] = [("Blend", "blend"), ("Connect", "connect")];

const SCALARS: [ScalarArg; 1] = [ScalarArg {
    key: "position",
    label: "Position",
    unit: "cm",
}];

pub(crate) const ATTACH_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: COMMAND,
    label: "Attach",
    tab: "Surface",
    category: "Modify",
    alias: "SATT",
    primary_word: "ATTACH",
    aliases: &[],
    syntax: "ATTACH (curve or surface) (curve or surface) [Blend|Connect] [Position]",
    prompt: "Join (attach) two curves or surfaces together",
    options: &["Blend", "Connect"],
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
    let PartFeatureDefinition::Surfacing(made) = def else {
        return Vec::new();
    };
    scalar_list(&SCALARS, [made.attach().map(|attach| attach.position)])
}

#[cfg(test)]
mod tests;
