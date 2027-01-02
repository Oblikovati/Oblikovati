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

fn hydrate_edit(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::Finish(finish) = def else {
        return InitialPanelValues::new();
    };
    let mut recipe = finish.recipe();
    let available = |face: &Vec<u8>| {
        oblikovati_foundation::ReferenceEnvelope::decode(face)
            .ok()
            .is_none_or(|env| {
                !doc.feature_suppressed(crate::feature::FeatureId(env.context))
                    .unwrap_or(false)
            })
    };
    recipe.included_faces.retain(available);
    recipe.excluded_faces.retain(available);
    finish_panel_values(recipe)
}

fn finish_panel_values(r: crate::feature::finish::FinishRecipe) -> InitialPanelValues {
    let t = PanelValue::Text;
    let export = PanelValue::Toggle(r.export_all_parameters);
    panel_map([
        ("faces", face_values(&r.included_faces)),
        ("excluded", face_values(&r.excluded_faces)),
        ("type", choice_value(r.finish_type.label())),
        ("appearance", choice_value(&r.appearance)),
        ("process", t(r.process)),
        ("thickness", t(r.thickness)),
        ("hardness", t(r.hardness)),
        ("depth", t(r.depth)),
        ("description", t(r.description)),
        ("short_description", t(r.short_description)),
        ("comment", t(r.comment)),
        ("export_all_parameters", export),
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
