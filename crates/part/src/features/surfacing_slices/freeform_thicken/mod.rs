// SPDX-License-Identifier: GPL-2.0-only
//! Freeform Thicken: a subdivision sheet gets a thickness and stays a subdivision body (#4405).
//!
//! Thicken/Offset makes a solid of offset faces, which has no control cage. The result here has a
//! cage, thus the freeform tools can change it, and it follows the sheet that it replaces.
mod panel;
mod wire_add;

use super::{SurfacingSliceConfig, surfacing_slice_spec};
use crate::{
    feature::surfacing_feature::{CageThicken, CurveEditRecipe},
    features::{
        arg_edit::{ScalarArg, edit_with_args, scalar_list},
        spec::prelude::*,
    },
    surfacing::subd::ThickenBorder,
};
pub(crate) use panel::is_shown;
pub(crate) use wire_add::{FREEFORM_THICKEN_ARGS, add_thick_cage};

pub(crate) const KIND_FREEFORM_THICKEN: &str = "freeformThicken";
pub(crate) const COMMAND: &str = "Freeform.Thicken";

/// Panel text and argument value of the types, in the order of [`TYPES`].
const TYPE_NAMES: [(&str, &str); 3] = [("Sharp", "sharp"), ("Soft", "soft"), ("No Edge", "noEdge")];
const TYPES: [ThickenBorder; 3] = [
    ThickenBorder::Sharp,
    ThickenBorder::Soft,
    ThickenBorder::NoEdge,
];

const THICKNESS: [ScalarArg; 1] = [ScalarArg {
    key: "thickness",
    label: "Thickness",
    unit: "cm",
}];

pub(crate) const FREEFORM_THICKEN_SPEC: PartSliceSpec =
    surfacing_slice_spec(SurfacingSliceConfig {
        command_id: COMMAND,
        label: "Freeform Thicken",
        tab: "Freeform",
        category: "Modify",
        alias: "FFTH",
        primary_word: "FREEFORMTHICKEN",
        aliases: &[],
        syntax: "FREEFORMTHICKEN (body) [thickness]",
        prompt: "Select a freeform body",
        options: &[TYPE_NAMES[0].0, TYPE_NAMES[1].0, TYPE_NAMES[2].0],
        button_style: SMALL_ICON_BUTTON,
        min_picks: 1,
        sections: panel::SECTIONS,
        primary_quantity_id: None,
        require_positive_primary: false,
        hydrate_edit: panel::show,
        scalars,
        apply_edit: |doc, eval, _, request| edit_with_args(doc, eval, request, &THICKNESS),
        panel_request: panel::request,
    });

fn thicken_of(def: &PartFeatureDefinition) -> Option<&CageThicken> {
    let PartFeatureDefinition::Surfacing(cage) = def else {
        return None;
    };
    match cage.curve_edit_recipe()? {
        CurveEditRecipe::CageThicken { thicken } => Some(thicken),
        _ => None,
    }
}

fn scalars(def: &PartFeatureDefinition, _: &ParameterSheet) -> Vec<FeatureScalar> {
    scalar_list(
        &THICKNESS,
        [thicken_of(def).map(|thicken| thicken.thickness_cm)],
    )
}

#[cfg(test)]
mod tests;
