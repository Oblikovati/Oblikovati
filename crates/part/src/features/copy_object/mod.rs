// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Modify.CopyObject`: the faces of bodies as a surface (#4395).
mod panel;
mod wire_add;

use crate::{
    feature::copy_object::{CopyObjectMethod, CopyObjectOutput},
    features::{arg_edit::edit_with_args, spec::prelude::*},
};
pub(crate) use wire_add::{ARGS, wire_add};

/// The name that the previous host had for this kind; the contract has no name for it.
pub(crate) const KIND_COPY_OBJECT: &str = "copyObject";

pub(crate) const SPEC: PartSliceSpec = modify_slice_spec(ModifySliceConfig {
    command_id: "Modify.CopyObject",
    label: "Copy Object",
    alias: "CPO",
    primary_word: "COPYOBJECT",
    aliases: &[],
    syntax: "COPYOBJECT (body)...",
    prompt: "Select bodies to copy",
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

fn copy_output_label(method: CopyObjectMethod, output: CopyObjectOutput) -> &'static str {
    match (method, output) {
        (CopyObjectMethod::JoinExisting, _) => panel::JOIN,
        (_, CopyObjectOutput::Composite) => panel::COMPOSITE,
        _ => panel::SURFACE,
    }
}

fn hydrate_edit(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::CopyObject(copy) = def else {
        return InitialPanelValues::new();
    };
    let composite = copy.output() == CopyObjectOutput::Composite;
    let sources: &[Vec<u8>] = if composite { &[] } else { copy.source_bodies() };
    let output = copy_output_label(copy.method(), copy.output());
    let delete = composite || copy.delete_original();
    panel_map([
        ("bodies", body_values(sources)),
        ("output", choice_value(output)),
        ("target", body_values(copy.existing_target())),
        ("delete", PanelValue::Toggle(delete)),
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
