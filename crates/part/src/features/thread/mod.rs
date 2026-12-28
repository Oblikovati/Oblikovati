// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Modify.Thread`: a cosmetic thread on a cylinder or a cone (#4424).
mod panel;
mod wire_add;
#[cfg(test)]
mod wire_add_tests;

use crate::{
    feature::thread::ThreadHandedness,
    features::{
        arg_edit::{ScalarArg, edit_with_args, scalar_list},
        spec::prelude::*,
    },
};
#[cfg(test)]
pub(crate) use panel::DESIGNATIONS;
pub(crate) use wire_add::{ARGS, wire_add};

const SCALARS: [ScalarArg; 2] = [
    ScalarArg {
        key: "length",
        label: "Length",
        unit: "cm",
    },
    ScalarArg {
        key: "offset",
        label: "Offset",
        unit: "cm",
    },
];

pub(crate) const SPEC: PartSliceSpec = modify_slice_spec(ModifySliceConfig {
    command_id: "Modify.Thread",
    label: "Thread",
    alias: "THD",
    primary_word: "THREAD",
    aliases: &[],
    syntax: "THREAD (face) <length>",
    prompt: "Select cylindrical or conical face to thread",
    options: &[],
    button_style: LARGE_ICON_BUTTON,
    sections: panel::SECTIONS,
    primary_quantity_id: Some("length"),
    require_positive_primary: true,
    hydrate_edit,
    scalars,
    apply_edit,
    panel_request: panel::panel_request,
});

fn hydrate_edit(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::Thread(thread) = def else {
        return InitialPanelValues::new();
    };
    let recipe = thread.recipe();
    let left_handed = recipe.spec.handedness == ThreadHandedness::LeftHand;
    let mut values = panel_map([
        ("face", face_values(std::slice::from_ref(&recipe.face))),
        ("designation", choice_value(&recipe.spec.designation)),
        ("class", choice_value(&recipe.spec.class)),
        ("left_handed", PanelValue::Toggle(left_handed)),
        ("full_length", PanelValue::Toggle(recipe.full_depth)),
    ]);
    let lengths = [("length", recipe.depth), ("offset", recipe.offset)];
    let lengths = lengths.into_iter();
    values.extend(
        lengths.filter_map(|(id, length)| Some((id.to_owned(), length_value(&length?, doc)))),
    );
    values
}

fn scalars(def: &PartFeatureDefinition, params: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Thread(thread) = def else {
        return Vec::new();
    };
    let recipe = thread.recipe();
    let lengths = [recipe.depth, recipe.offset];
    scalar_list(
        &SCALARS,
        lengths.map(|length| length.and_then(|length| length.resolve(params).ok())),
    )
}

fn apply_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    _def: &PartFeatureDefinition,
    request: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    edit_with_args(doc, eval, request, &SCALARS)
}
