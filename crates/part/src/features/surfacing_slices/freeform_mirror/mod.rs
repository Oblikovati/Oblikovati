// SPDX-License-Identifier: GPL-2.0-only
//! Freeform Mirror: the image of a subdivision body about a plane (#4405).
//!
//! The kind mirror copies the faces of features. The result here has a control cage. With a weld
//! the body and its image become one body, which replaces the source.
mod panel;
mod wire_add;

use super::{SurfacingSliceConfig, surfacing_slice_spec};
use crate::{
    feature::surfacing_feature::{CageMirror, CurveEditRecipe},
    features::{
        arg_edit::{ScalarArg, edit_with_args, scalar_list},
        spec::prelude::*,
    },
};
pub(crate) use panel::is_shown;
pub(crate) use wire_add::{FREEFORM_MIRROR_ARGS, add_mirrored_cage};

pub(crate) const KIND_FREEFORM_MIRROR: &str = "freeformMirror";
pub(crate) const COMMAND: &str = "Freeform.Mirror";
const PLANE: &str = "plane";
const WELD: &str = "weld";
const TOLERANCE: &str = "weldTolerance";

const SCALARS: [ScalarArg; 1] = [ScalarArg {
    key: TOLERANCE,
    label: "Weld Tolerance",
    unit: "cm",
}];

pub(crate) const FREEFORM_MIRROR_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: COMMAND,
    label: "Freeform Mirror",
    tab: "Freeform",
    category: "Symmetry",
    alias: "FFMI",
    primary_word: "FREEFORMMIRROR",
    aliases: &[],
    syntax: "FREEFORMMIRROR (body) (plane) [weld tolerance]",
    prompt: "Select a freeform body",
    options: &[],
    button_style: SMALL_ICON_BUTTON,
    min_picks: 2,
    sections: panel::SECTIONS,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit: panel::show,
    scalars,
    apply_edit: |doc, eval, _, request| edit_with_args(doc, eval, request, &SCALARS),
    panel_request: panel::request,
});

fn mirror_of(def: &PartFeatureDefinition) -> Option<&CageMirror> {
    let PartFeatureDefinition::Surfacing(cage) = def else {
        return None;
    };
    match cage.curve_edit_recipe()? {
        CurveEditRecipe::CageMirror { mirror } => Some(mirror),
        _ => None,
    }
}

fn scalars(def: &PartFeatureDefinition, _: &ParameterSheet) -> Vec<FeatureScalar> {
    scalar_list(&SCALARS, [mirror_of(def).and_then(|mirror| mirror.weld_cm)])
}

#[cfg(test)]
mod tests;
