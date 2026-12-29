// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Part.Simplify`: fewer bodies, or envelopes for them (#4424).
mod panel;
mod wire_add;
pub(crate) use panel::is_shown;

use crate::features::{arg_edit::edit_with_args, spec::prelude::*};
pub(crate) use wire_add::{ARGS, wire_add};

pub(crate) const SPEC: PartSliceSpec = modify_slice_spec(ModifySliceConfig {
    command_id: "Part.Simplify",
    label: "Simplify",
    alias: "SMPL",
    primary_word: "SIMPLIFY",
    aliases: &[],
    syntax: "SIMPLIFY (body)...",
    prompt: "Select bodies to remove, or an envelope",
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
    let PartFeatureDefinition::Simplify(simplify) = def else {
        return InitialPanelValues::new();
    };
    let shown = simplify.recipe();
    panel_map([
        ("mode", choice_value(shown.body_mode.label())),
        ("bodies", body_values(&shown.selected_bodies)),
        ("by_size", PanelValue::Toggle(shown.exclude_by_size)),
        ("diagonal", expr_val(shown.max_diagonal_cm, "cm")),
        ("fill", PanelValue::Toggle(shown.fill_internal_voids)),
        ("internal", PanelValue::Toggle(shown.remove_internal_bodies)),
        ("envelope", choice_value(shown.envelope_mode.label())),
        ("envelope_type", choice_value(shown.envelope_type.label())),
        ("envelope_bodies", body_values(&shown.envelope_bodies)),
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
