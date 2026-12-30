// SPDX-License-Identifier: GPL-2.0-only
//! Freeform Bridge: new faces between two sides of a subdivision body (#4405).
//!
//! The kind bridgeSurface makes a surface between two edges. The result here is a control cage,
//! thus the freeform tools can change it, and it follows the body that it replaces.
mod panel;
mod wire_add;

use super::{SurfacingSliceConfig, surfacing_slice_spec};
use crate::{
    feature::surfacing_feature::{CageBridge, CurveEditRecipe},
    features::{arg_edit::edit_with_args, spec::prelude::*},
};
pub(crate) use wire_add::{FREEFORM_BRIDGE_ARGS, add_bridged_cage};

pub(crate) const KIND_FREEFORM_BRIDGE: &str = "freeformBridge";
/// The arguments and the panel fields of the two sides.
const SIDES: [&str; 2] = ["side1", "side2"];
const FACES: &str = "faces";
const TWISTS: &str = "twists";

pub(crate) const FREEFORM_BRIDGE_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Freeform.Bridge",
    label: "Freeform Bridge",
    tab: "Freeform",
    category: "Modify",
    alias: "FFBR",
    primary_word: "FREEFORMBRIDGE",
    aliases: &[],
    syntax: "FREEFORMBRIDGE (faces) (faces) [faces] [twists]",
    prompt: "Select connected faces for Side 1",
    options: &[],
    button_style: SMALL_ICON_BUTTON,
    min_picks: 2,
    sections: panel::SECTIONS,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit: panel::show,
    scalars: |_, _| Vec::new(),
    apply_edit: |doc, eval, _, request| edit_with_args(doc, eval, request, &[]),
    panel_request: panel::request,
});

fn bridge_of(def: &PartFeatureDefinition) -> Option<&CageBridge> {
    let PartFeatureDefinition::Surfacing(cage) = def else {
        return None;
    };
    match cage.curve_edit_recipe()? {
        CurveEditRecipe::CageBridge { bridge } => Some(bridge),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
