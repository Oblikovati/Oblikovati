// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Modify.Finish`: a coating, a treatment, or a texture of faces (#4424).
mod panel;
mod wire_add;

use crate::features::{arg_edit::edit_with_args, spec::prelude::*};
#[cfg(test)]
pub(crate) use panel::APPEARANCES;
pub(crate) use wire_add::{ARGS, wire_add};

/// The name that the previous host had for this kind; the contract has no name for it.
pub(crate) const KIND_FINISH: &str = "finish";

pub(crate) const SPEC: PartSliceSpec = modify_slice_spec(ModifySliceConfig {
    command_id: "Modify.Finish",
    label: "Finish",
    alias: "FIN",
    primary_word: "SURFACEFINISH",
    aliases: &[],
    syntax: "SURFACEFINISH (face)...",
    prompt: "Select faces for the surface finish",
    options: &[],
    button_style: LARGE_ICON_BUTTON,
    sections: panel::SECTIONS,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit,
    scalars: |_, _| Vec::new(),
    apply_edit,
    panel_request: panel::panel_request,
});

fn hydrate_edit(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::Finish(finish) = def else {
        return InitialPanelValues::new();
    };
    let recipe = finish.recipe();
    let text = |value: String| PanelValue::Text(value);
    panel_map([
        ("faces", face_values(&recipe.included_faces)),
        ("excluded", face_values(&recipe.excluded_faces)),
        ("type", choice_value(recipe.finish_type.label())),
        ("appearance", choice_value(&recipe.appearance)),
        ("process", text(recipe.process)),
        ("thickness", text(recipe.thickness)),
        ("hardness", text(recipe.hardness)),
        ("depth", text(recipe.depth)),
        ("description", text(recipe.description)),
        ("short_description", text(recipe.short_description)),
        ("comment", text(recipe.comment)),
    ])
}

fn apply_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    _def: &PartFeatureDefinition,
    request: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    edit_with_args(doc, eval, request, &[])
}
